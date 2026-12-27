//! MySQL program status and result sets used by `$db->query($sql)`.

use std::sync::Arc;

use super::values::Parameter;
use super::wire::{Account, Format};
use super::{Mysql, Query, Statement, Text, TextFacts, charsets};
use crate::drivers::Rows;
use crate::errors::DbError;

/// What the server says of a statement that it ran.
#[derive(Clone, Default)]
pub struct Reply {
    pub affected: u64,
    pub insert_id: u64,
    pub info: String,
    pub warnings: u16,
}

pub struct Outcome {
    pub rows: Rows,
    pub reply: Reply,
}

impl Mysql {
    pub fn reusable(&self) -> bool {
        self.reusable
    }

    pub fn thread_id(&self) -> u32 {
        self.client.id()
    }

    pub fn default_charset(&self) -> &str {
        let greeted = || charsets::name(self.client.charset()).unwrap_or("utf8mb4");
        self.charset.as_deref().unwrap_or_else(greeted)
    }

    pub async fn select_db(&mut self, name: &str) -> Result<(), DbError> {
        self.check_pending().await?;
        self.db_changed = true;
        self.session_dirty = true;
        self.change_reading().await;
        let name = identifier(name);
        self.client.run(format!("USE {name}").as_bytes()).await
    }

    pub async fn set_charset(&mut self, name: &str) -> Result<(), DbError> {
        self.check_pending().await?;
        self.session_dirty = true;
        if name.is_empty() || !name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_') {
            return Err(DbError {
                state: "HY000".into(),
                code: Some(2019),
                detail: format!("Invalid character set was provided ({name})"),
            });
        }
        self.change_reading().await;
        self.client
            .run(format!("SET NAMES {name}").as_bytes())
            .await
    }

    pub async fn change_user(
        &mut self,
        user: String,
        password: String,
        database: Option<String>,
    ) -> Result<(), DbError> {
        self.check_pending().await?;
        // The pool key identifies the original user. COM_CHANGE_USER changes
        // the credentials the client would use even on its next reset.
        self.reusable = false;
        self.session_dirty = true;
        self.shelf().clear();
        let account = Account {
            user,
            password,
            database: database.unwrap_or_default(),
        };
        self.client.change_user(account).await
    }

    pub async fn prepare_native(&mut self, sql: &[u8]) -> Result<Statement, DbError> {
        self.check_pending().await?;
        self.session_dirty |= !TextFacts::of(sql).clean;
        self.prepare_statement(sql).await
    }

    pub async fn execute_native(
        &mut self,
        statement: &Statement,
        values: &[Parameter],
    ) -> Result<Outcome, DbError> {
        self.check_pending().await?;
        self.run(Query::Prepared(statement, values), true, None)
            .await
    }

    /// `MYSQLI_USE_RESULT`: the rows stay on the server until PHP fetches them.
    pub async fn start_native_stream(
        &mut self,
        sql: &[u8],
        native: bool,
        owner: &Arc<()>,
    ) -> Result<Outcome, DbError> {
        self.check_pending().await?;
        self.session_dirty = true;
        self.note_text(TextFacts::of(sql)).await;
        self.allow_multiple(sql, false).await?;
        self.run(Text::Text(sql), native, Some(owner)).await
    }

    /// Without a separator there is only one statement to run.
    async fn allow_multiple(&mut self, sql: &[u8], multiple: bool) -> Result<(), DbError> {
        if sql.contains(&b';') {
            self.client.allow_multiple(multiple).await?;
        }
        Ok(())
    }

    pub async fn query_native(&mut self, sql: &[u8], native: bool) -> Result<Outcome, DbError> {
        self.check_pending().await?;
        let facts = TextFacts::of(sql);
        self.note_text(facts).await;
        self.session_dirty |= !facts.clean;
        self.allow_multiple(sql, false).await?;
        self.run(Text::Text(sql), native, None).await
    }

    /// `$mysqli->multi_query('SELECT 1; SELECT 2')`: an error of the first
    /// statement is the error of the call. The cells stay text, see
    /// [`super::values::make_native`].
    pub async fn query_multiple(
        &mut self,
        sql: &[u8],
    ) -> Result<Vec<Result<Outcome, DbError>>, DbError> {
        self.check_pending().await?;
        self.note_text(TextFacts::of(sql)).await;
        self.session_dirty = true;
        self.allow_multiple(sql, true).await?;
        let mut outcomes = Vec::new();
        let mut head = self.client.query(sql).await.map(Some);
        loop {
            let outcome = match head {
                Ok(Some(head)) => self.outcome(head, Format::Text, false).await,
                Ok(None) => return Ok(outcomes),
                Err(cause) => Err(cause),
            };
            match outcome {
                Err(cause) if outcomes.is_empty() => return Err(cause),
                Err(cause) => {
                    outcomes.push(Err(cause));
                    return Ok(outcomes);
                }
                outcome => outcomes.push(outcome),
            }
            head = self.client.next().await;
        }
    }

    pub fn backslashes_enabled(&self) -> bool {
        self.observed_backslashes().unwrap_or(true)
    }

    pub(super) fn observed_backslashes(&self) -> Option<bool> {
        self.client.backslash_escapes()
    }
}

pub fn identifier(name: &str) -> String {
    format!("`{}`", name.replace('`', "``"))
}
