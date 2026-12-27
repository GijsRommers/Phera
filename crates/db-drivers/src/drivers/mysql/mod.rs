//! MySQL uses binary prepared statements, or text queries for `ATTR_EMULATE_PREPARES`.

use std::sync::{Arc, Mutex};

mod charsets;
pub use charsets::Charset;
pub mod columns;
mod connect;
mod escape;
pub use escape::{Encoding, Quoting};
mod information;
mod native;
pub use native::{Outcome, Reply, identifier};
mod statements;
pub use statements::Statement;
mod stream;
mod text;
mod tls;
pub use text::TextFacts;
pub mod values;
mod wire;

#[cfg(test)]
mod auth_tests;

use smallvec::SmallVec;

use super::{Execution, Prepared, RowBuffer, Rows};
use crate::connect_options::MysqlOptions;
use crate::errors::DbError;
use crate::parameters::{BoundValue, literal, push_literal};
use crate::placeholders::{Sql, Syntax};
use values::{Decoder, Parameter, parameter};
use wire::{Format, Head};

/// What a command runs.
enum Query<'a, B> {
    Text(&'a [u8]),
    Prepared(&'a Statement, &'a [Parameter<B>]),
}

/// SQL text has no values.
type Text<'a> = Query<'a, &'a [u8]>;

pub struct Mysql {
    client: Box<wire::Client>,
    active: Option<stream::Active>,
    statements: Arc<Mutex<statements::Shelf>>,
    pub version: String,
    last_insert_id: u64,
    pending_exec_rows: bool,
    /// Set whenever the request ran `select_db` or SQL containing `USE`, so
    /// clean queries skip the redundant `USE` statement after `COM_RESET_CONNECTION`.
    db_changed: bool,
    /// Set whenever the connection may have modified MySQL session state
    /// (transactions, SET, USE, user vars, temp tables, locks, AUTO_INCREMENT
    /// LAST_INSERT_ID, errors, or non-allowlisted SQL). Clean DML-only requests
    /// skip `COM_RESET_CONNECTION` + `SET NAMES` and keep their statements.
    session_dirty: bool,
    /// What gives a session that was reset its options again.
    after_reset: Vec<String>,
    charset: Option<Charset>,
    encoding: Encoding,
    database: String,
    options: MysqlOptions,
    host: String,
    reusable: bool,
    unix_socket: bool,
}

impl Mysql {
    pub async fn close(self) {
        self.client.close().await;
    }

    /// Whether returning this connection to the pool requires a network
    /// `COM_RESET_CONNECTION` round-trip to restore session isolation.
    pub fn needs_reset(&self) -> bool {
        self.session_dirty
            || self.db_changed
            || self.pending_exec_rows
            || self.active.is_some()
            || self.transaction_state() == Some(true)
            || self.options.init.is_some()
            || !self.options.autocommit
            || (self.options.restore_empty_database && self.database.is_empty())
    }

    /// Resets per-request local driver state for a verified-clean connection
    /// without issuing any network round-trip.
    pub fn reset_clean_local(&mut self) {
        self.last_insert_id = 0;
        self.pending_exec_rows = false;
    }

    pub async fn reset(&mut self) -> Result<(), DbError> {
        if !self.needs_reset() {
            // Clean DML-only session: a 5-byte COM_PING verifies the socket was
            // not killed while borrowed, without running COM_RESET_CONNECTION,
            // re-sending SET NAMES, or losing the prepared statements.
            self.client.ping().await?;
            self.reset_clean_local();
            return Ok(());
        }
        self.finish_stream().await;
        self.shelf().clear();
        // COM_CHANGE_USER also restores a connection opened without a database.
        let empty_database = self.options.restore_empty_database && self.database.is_empty();
        if empty_database || !self.client.reset().await? {
            self.client.log_in_again().await?;
        }
        let database = (self.db_changed && !self.database.is_empty())
            .then(|| format!("USE {}", identifier(&self.database)));
        let statements = database.iter().chain(&self.after_reset);
        if self.options.multiple {
            // They take one round trip together.
            let statements: Vec<_> = statements.map(String::as_str).collect();
            if !statements.is_empty() {
                self.client.run(statements.join("; ").as_bytes()).await?;
            }
        } else {
            for statement in statements {
                self.client.run(statement.as_bytes()).await?;
            }
        }
        self.last_insert_id = 0;
        self.pending_exec_rows = false;
        self.db_changed = false;
        self.session_dirty = false;
        Ok(())
    }

    pub fn is_broken(&self) -> bool {
        self.client.is_closed()
    }

    pub async fn health(&mut self) -> Result<(), DbError> {
        self.client.ping().await
    }

    pub async fn set_autocommit(&mut self, enabled: bool) -> Result<(), DbError> {
        self.check_pending().await?;
        self.session_dirty = true;
        let value = if enabled { b'1' } else { b'0' };
        self.client
            .run(&[b"SET autocommit=", &[value][..]].concat())
            .await
    }

    pub async fn prepare(&mut self, sql: &Sql) -> Result<Statement, DbError> {
        self.check_pending().await?;
        self.session_dirty |= !sql.facts().clean;
        if sql.has_names() {
            let positional = sql.render(|_, output| output.push(b'?'));
            return self.prepare_statement(&positional).await;
        }
        self.prepare_statement(&sql.source).await
    }

    pub async fn execute(
        &mut self,
        sql: &Sql,
        prepared: &Prepared,
        values: &[BoundValue],
        options: &Execution,
    ) -> Result<Rows, DbError> {
        self.check_pending().await?;
        match prepared {
            Prepared::Mysql(statement) => {
                self.session_dirty |= !sql.facts().clean;
                let values: SmallVec<[_; 8]> = values.iter().map(parameter).collect();
                let query = Query::Prepared(statement, &values);
                self.run(query, true, options.mysql_stream.as_ref())
                    .await
                    .map(|outcome| outcome.rows)
            }
            Prepared::Emulated => {
                let owner = options.mysql_stream.as_ref();
                // PDO then takes the text of numbers as the server wrote it: `1.50`.
                let native = !options.stringify;
                if values.is_empty() {
                    return self.text(&sql.source, sql.facts(), native, owner).await;
                }
                sql.check_emulation()?;
                let backslashes = if sql.has_sensitive_quotes() {
                    let syntax = self.placeholder_syntax().await?;
                    sql.check_string_mode(syntax)?;
                    syntax.backslash_strings()
                } else {
                    self.backslash_escapes().await?
                };
                let quoting = self.quoting(backslashes);
                let query = sql.render(|i, output| {
                    if options.national_strings && matches!(values[i], BoundValue::String(_)) {
                        output.push(b'N');
                    }
                    push_literal(output, &values[i], Some(quoting));
                });
                // The values are literals: they add no statement or variable.
                self.text(&query, sql.facts(), native, owner).await
            }
            _ => Err(DbError {
                state: "HY000".into(),
                code: None,
                detail: "Mismatched database driver".into(),
            }),
        }
    }

    pub async fn run_unprepared(&mut self, sql: &[u8]) -> Result<Rows, DbError> {
        self.text(sql, TextFacts::of(sql), true, None).await
    }

    async fn text(
        &mut self,
        sql: &[u8],
        facts: TextFacts,
        native: bool,
        owner: Option<&Arc<()>>,
    ) -> Result<Rows, DbError> {
        self.check_pending().await?;
        self.note_text(facts).await;
        self.session_dirty |= !facts.clean;
        self.run(Text::Text(sql), native, owner)
            .await
            .map(|outcome| outcome.rows)
    }

    /// Runs a command and reads all of its answer, unless the statement of
    /// `owner` fetches the rows itself.
    async fn run<B: AsRef<[u8]>>(
        &mut self,
        query: Query<'_, B>,
        native: bool,
        owner: Option<&Arc<()>>,
    ) -> Result<Outcome, DbError> {
        let outcome = self.answer(query, native, owner).await;
        match &outcome {
            Ok(outcome) => {
                self.last_insert_id = outcome.reply.insert_id;
                // `LAST_INSERT_ID()` tells the next request about it.
                self.session_dirty |= owner.is_some() || outcome.reply.insert_id != 0;
            }
            Err(_) => self.session_dirty = true,
        }
        outcome
    }

    async fn answer<B: AsRef<[u8]>>(
        &mut self,
        query: Query<'_, B>,
        native: bool,
        owner: Option<&Arc<()>>,
    ) -> Result<Outcome, DbError> {
        let (head, format) = match query {
            Query::Text(sql) => (self.client.query(sql).await?, Format::Text),
            Query::Prepared(statement, values) => {
                let (id, known) = self.statement_for(statement, values).await?;
                let head = self.client.execute(id, values, &known).await?;
                if let Head::Rows(columns) = &head
                    && !Arc::ptr_eq(columns, &known)
                {
                    statement.saw(columns);
                }
                (head, Format::Binary)
            }
        };
        if let (Head::Rows(columns), Some(owner)) = (&head, owner) {
            self.active = Some(stream::Active {
                owner: Arc::downgrade(owner),
                columns: columns.clone(),
                decoder: Decoder::new(columns, format, native),
            });
            return Ok(Outcome {
                rows: Rows {
                    columns: columns.clone(),
                    ..Rows::default()
                },
                reply: Reply::default(),
            });
        }
        let outcome = self.outcome(head, format, native).await?;
        self.client.finish().await?;
        Ok(outcome)
    }

    /// Reads the rest of one result.
    async fn outcome(
        &mut self,
        head: Head,
        format: Format,
        native: bool,
    ) -> Result<Outcome, DbError> {
        let columns = match head {
            Head::Done(reply) => {
                let rows = Rows {
                    affected: reply.affected,
                    ..Rows::default()
                };
                return Ok(Outcome { rows, reply });
            }
            Head::Rows(columns) => columns,
        };
        let decoder = Decoder::new(&columns, format, native);
        let mut values = RowBuffer::with_capacity(columns.len(), 4);
        let reply = self
            .client
            .rows(usize::MAX, |row| decoder.row(row, &mut values))
            .await?;
        let affected = values.len() as u64;
        Ok(Outcome {
            rows: Rows {
                columns,
                values,
                affected,
                has_pending_rows: false,
            },
            reply: Reply {
                affected,
                ..reply.unwrap_or_default()
            },
        })
    }

    pub async fn exec(&mut self, sql: &[u8]) -> Result<Rows, DbError> {
        let rows = self.run_unprepared(sql).await?;
        // PHP exec() has no statement on which to consume a SELECT's result.
        self.pending_exec_rows = !rows.columns.is_empty();
        Ok(rows)
    }

    async fn check_pending(&mut self) -> Result<(), DbError> {
        if self.active.as_ref().is_some_and(stream::Active::abandoned) {
            self.finish_stream().await;
        }
        if !self.pending_exec_rows && self.active.is_none() {
            return Ok(());
        }
        Err(DbError {
            state: "HY000".into(),
            code: Some(2014),
            detail: "Cannot execute queries while other unbuffered queries are active.  \
             Consider using PDOStatement::fetchAll().  Alternatively, if your code \
             is only ever going to run against mysql, you may enable query buffering \
             by setting the Pdo\\Mysql::ATTR_USE_BUFFERED_QUERY attribute."
                .into(),
        })
    }

    async fn backslash_escapes(&mut self) -> Result<bool, DbError> {
        self.check_pending().await?;
        if let Some(enabled) = self.observed_backslashes() {
            return Ok(enabled);
        }
        // An error packet has no status flags, and the client discards the
        // previous OK packet. Ask for the mode before quoting again.
        Ok(!self
            .sql_mode()
            .await?
            .split(',')
            .any(|value| value == "NO_BACKSLASH_ESCAPES"))
    }

    async fn sql_mode(&mut self) -> Result<String, DbError> {
        let mode = self.client.ask(b"SELECT @@SESSION.sql_mode").await?;
        Ok(String::from_utf8_lossy(&mode).into_owned())
    }

    pub async fn placeholder_syntax(&mut self) -> Result<Syntax, DbError> {
        self.check_pending().await?;
        let mode = self.sql_mode().await?;
        Ok(Syntax::Mysql {
            backslash_strings: !mode.split(',').any(|value| value == "NO_BACKSLASH_ESCAPES"),
            ansi_quotes: mode.split(',').any(|value| value == "ANSI_QUOTES"),
        })
    }

    pub async fn quote(&mut self, bytes: &[u8]) -> Result<Vec<u8>, DbError> {
        let backslashes = self.backslash_escapes().await?;
        Ok(self.quoting(backslashes).quote(bytes))
    }

    pub(super) async fn literal(&mut self, value: &BoundValue) -> Result<Vec<u8>, DbError> {
        let backslashes = self.backslash_escapes().await?;
        Ok(literal(value, Some(self.quoting(backslashes))))
    }

    /// Like PHP, this knows the `charset=` of the connection, not a `SET NAMES`.
    pub fn quoting(&self, backslashes: bool) -> Quoting {
        Quoting {
            encoding: self.encoding,
            backslashes,
        }
    }

    pub fn transaction_state(&self) -> Option<bool> {
        // Like mysqlnd, retain PDO's last observed status after an error packet.
        self.client.in_transaction()
    }

    pub fn last_id(&self) -> String {
        self.last_insert_id.to_string()
    }
}
