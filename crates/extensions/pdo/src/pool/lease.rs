//! A PDO borrows its worker's connection for each operation, including `$pdo->query($sql)`.

use std::cell::{Cell, OnceCell, RefCell};
use std::rc::Rc;
use std::sync::Arc;

use phera_db_drivers::parameters::literal;
use phera_db_drivers::pool::Lease as DriverLease;
use phera_db_drivers::session_log::SessionLog;
use phera_extension_api::PhpArray;

use crate::constants::ATTR_SERVER_INFO;
use crate::drivers::{Column, Driver, Execution, Prepared, Rows, connection_error};
use crate::dsn::DriverName;
use crate::errors::DbError;
use crate::metadata::Metadata;
use crate::parameters::BoundValue;
use crate::placeholders::{Sql, Syntax};

pub struct Lease {
    connection: OnceCell<DriverLease>,
    boot: Option<Boot>,
    replay: Option<Rc<Replay>>,
    version: String,
    observed_transaction: Cell<Option<bool>>,
}

pub struct Origin {
    pub dsn: crate::dsn::Dsn,
    pub username: String,
    pub password: String,
    pub policy: super::Policy,
}

struct Boot {
    origin: Rc<Origin>,
    /// Not for SQLite, which is asked for its state at the snapshot.
    log: Option<RefCell<SessionLog>>,
}

struct Replay {
    origin: Rc<Origin>,
    statements: Vec<Vec<u8>>,
}

impl Lease {
    pub(super) fn new(connection: DriverLease, origin: Option<Origin>) -> Result<Self, DbError> {
        let (version, observed_transaction) = connection
            .try_inspect(|driver| {
                (
                    driver.version().to_owned(),
                    driver.observed_transaction_state(),
                )
            })
            .ok_or_else(|| connection_error("Missing server connection"))?;
        Ok(Self {
            connection: OnceCell::from(connection),
            boot: origin.map(|origin| Boot {
                log: match origin.dsn.driver {
                    DriverName::Mysql => Some(Syntax::MYSQL),
                    DriverName::Postgres => Some(Syntax::POSTGRES),
                    DriverName::Sqlite => None,
                }
                .map(|syntax| RefCell::new(SessionLog::new(true, syntax))),
                origin: Rc::new(origin),
            }),
            replay: None,
            version,
            observed_transaction: Cell::new(observed_transaction),
        })
    }

    /// The snapshot stores the connection settings and what the boot changed
    /// about its session. Each fork borrows a worker-local socket on its
    /// first operation.
    pub fn forked(&self) -> Result<Self, String> {
        const ADVICE: &str = "; finish it before Phera\\snapshot(), or connect after the call";
        let replay = if let Some(boot) = &self.boot {
            let statements = match &boot.log {
                Some(log) => {
                    let log = log.borrow();
                    if let Some(reason) = log.unreplayable() {
                        return Err(format!(
                            "{reason}, which a new session would not have{ADVICE}"
                        ));
                    }
                    log.statements().to_vec()
                }
                None => self.sqlite_session(&boot.origin.dsn, ADVICE)?,
            };
            Rc::new(Replay {
                origin: boot.origin.clone(),
                statements,
            })
        } else {
            self.replay
                .clone()
                .ok_or("it was opened in a way a fork cannot repeat")?
        };
        if self.observed_transaction.get() == Some(true) {
            return Err(format!("a transaction is open on it{ADVICE}"));
        }
        if let Some(connection) = self.connection.get() {
            connection
                .try_inspect(|_| ())
                .ok_or_else(|| format!("it is busy with an operation{ADVICE}"))?;
        }
        Ok(Self {
            connection: OnceCell::new(),
            boot: None,
            replay: Some(replay),
            version: self.version.clone(),
            observed_transaction: Cell::new(None),
        })
    }

    /// The statement that repeats a SQLite connection's settings and
    /// attached databases, if there are any.
    fn sqlite_session(&self, dsn: &crate::dsn::Dsn, advice: &str) -> Result<Vec<Vec<u8>>, String> {
        if sqlite_in_memory(dsn) {
            return Err(format!(
                "an in-memory SQLite database lives only in its connection{advice}"
            ));
        }
        let statements = self
            .connection
            .get()
            .and_then(|connection| {
                connection.try_inspect(|driver| match driver {
                    Driver::Sqlite(sqlite) => sqlite.session(dsn),
                    _ => Err("it is not a SQLite connection".into()),
                })
            })
            .ok_or_else(|| format!("it is busy with an operation{advice}"))?
            .map_err(|reason| format!("{reason}{advice}"))?;
        // One text, for one turn of the database's thread in each fork.
        Ok(if statements.is_empty() {
            Vec::new()
        } else {
            vec![statements.join("; ").into_bytes()]
        })
    }

    async fn reconnect(&self) -> Result<&DriverLease, DbError> {
        let replay = self
            .replay
            .as_ref()
            .ok_or_else(|| connection_error("Missing server connection"))?;
        let origin = &replay.origin;
        let lease = phera_db_drivers::pool::acquire(
            &origin.dsn,
            &origin.username,
            &origin.password,
            origin.policy,
        )
        .await?;
        lease
            .run(async |driver| {
                for statement in &replay.statements {
                    driver
                        .run_unprepared(&String::from_utf8_lossy(statement))
                        .await?;
                }
                Ok(())
            })
            .await?;
        Ok(self.connection.get_or_init(|| lease))
    }

    fn log(&self) -> Option<&RefCell<SessionLog>> {
        self.boot.as_ref()?.log.as_ref()
    }

    /// Notes for the forks what `sql` did to the session.
    fn note<T>(&self, sql: &str, result: &Result<T, DbError>) {
        if let Some(log) = self.log() {
            match result {
                Ok(_) => log.borrow_mut().ran(sql.as_bytes()),
                Err(_) => log.borrow_mut().failed(sql.as_bytes()),
            }
        }
    }

    pub fn version(&self) -> &str {
        &self.version
    }

    async fn run<T>(
        &self,
        operation: impl AsyncFnOnce(&mut Driver) -> Result<T, DbError>,
    ) -> Result<T, DbError> {
        let connection = match self.connection.get() {
            Some(connection) => connection,
            None => self.reconnect().await?,
        };
        connection
            .run(async move |driver| {
                let result = operation(driver).await;
                self.observed_transaction
                    .set(driver.observed_transaction_state());
                result
            })
            .await
    }

    pub async fn parse_sql(&self, source: String, driver: DriverName) -> Result<Sql, DbError> {
        let default = match driver {
            DriverName::Sqlite => return Ok(Sql::sqlite(source)),
            DriverName::Postgres => Syntax::POSTGRES,
            DriverName::Mysql => Syntax::MYSQL,
        };
        let syntax = if Sql::needs_string_mode(&source) {
            self.run(async |driver| match driver {
                Driver::Postgres(postgres) => Ok(Syntax::Postgres {
                    backslash_strings: postgres.backslash_strings(),
                }),
                Driver::Mysql(mysql) => mysql.placeholder_syntax().await,
                Driver::Sqlite(_) => Err(connection_error("Mismatched database driver")),
            })
            .await?
        } else {
            default
        };
        Sql::parse(source, syntax)
    }

    pub async fn prepare(&self, sql: &Sql, number: u64) -> Result<Prepared, DbError> {
        self.run(async |driver| driver.prepare(sql, number).await)
            .await
    }

    /// Tells SQLite the request's directory if `sql` may name a file.
    pub async fn locate_sqlite_files(
        &self,
        context: &mut dyn phera_extension_api::Context,
        sql: &str,
    ) -> Result<(), DbError> {
        if !phera_sqlite::names_files(sql) {
            return Ok(());
        }
        let directory = context
            .state()
            .get_or_default::<phera_extension_api::WorkingDirectory>()
            .clone();
        self.run(async |driver| {
            if let Driver::Sqlite(driver) = driver {
                driver.database.set_directory(directory.path());
            }
            Ok(())
        })
        .await
    }

    pub async fn prepare_sqlite_query(&self, sql: &Sql) -> Result<phera_sqlite::Query, DbError> {
        self.run(async |driver| {
            let Driver::Sqlite(driver) = driver else {
                return Err(connection_error("Mismatched database driver"));
            };
            driver
                .database
                .prepare_query(sql.source.clone())
                .await
                .map_err(crate::drivers::sqlite::error)
        })
        .await
    }

    pub async fn execute(
        &self,
        sql: &Sql,
        prepared: &Prepared,
        values: &[BoundValue],
        options: Execution,
    ) -> Result<Rows, DbError> {
        let rows = self
            .run(async |driver| driver.execute(sql, prepared, values, &options).await)
            .await;
        if self
            .log()
            .is_some_and(|log| log.borrow().concerns(sql.source.as_bytes()))
        {
            match self.with_values(sql, values).await {
                Ok(sql) => self.note(&sql, &rows),
                Err(_) => {
                    if let Some(log) = self.log() {
                        log.borrow_mut()
                            .lose("it ran a SET with a value that cannot be repeated");
                    }
                }
            }
        }
        rows
    }

    /// `SET NAMES ?` with its value in the text, to run again without one.
    async fn with_values(&self, sql: &Sql, values: &[BoundValue]) -> Result<String, DbError> {
        let mysql = self
            .boot
            .as_ref()
            .is_some_and(|boot| boot.origin.dsn.driver == DriverName::Mysql);
        let mut literals = Vec::with_capacity(values.len());
        for value in values {
            literals.push(match value {
                BoundValue::String(bytes) => self.quote(bytes).await?,
                value => literal(value, mysql),
            });
        }
        Ok(sql.render(|index| literals.get(index).cloned().unwrap_or_default()))
    }

    pub async fn read_stream(
        &self,
        owner: Arc<()>,
        all: bool,
    ) -> Result<Option<(Rows, bool)>, DbError> {
        self.run(async |driver| match driver {
            Driver::Mysql(mysql) => mysql
                .read_stream(&owner, all)
                .await?
                .map(|(rows, done)| rows.into_php().map(|rows| (rows, done)))
                .transpose(),
            Driver::Postgres(postgres) => postgres.read_lazy(&owner, all).await,
            Driver::Sqlite(_) => Ok(None),
        })
        .await
    }

    pub async fn close_stream(&self, owner: Arc<()>) -> Result<(), DbError> {
        self.run(async |driver| {
            match driver {
                Driver::Mysql(mysql) => mysql.close_stream(&owner).await,
                Driver::Postgres(postgres) => postgres.close_lazy(&owner).await?,
                Driver::Sqlite(_) => {}
            }
            Ok(())
        })
        .await
    }

    pub async fn exec(&self, sql: &str) -> Result<Rows, DbError> {
        let rows = self.run(async |driver| driver.exec(sql).await).await;
        self.note(sql, &rows);
        rows
    }

    pub async fn run_unprepared(&self, sql: &str) -> Result<Rows, DbError> {
        let rows = self
            .run(async |driver| driver.run_unprepared(sql).await)
            .await;
        self.note(sql, &rows);
        rows
    }

    pub async fn last_id(&self, name: Option<&str>) -> Result<String, DbError> {
        self.run(async |driver| driver.last_id(name).await).await
    }

    pub async fn quote(&self, bytes: &[u8]) -> Result<String, DbError> {
        self.run(async |driver| driver.quote(bytes).await).await
    }

    /// `getColumnMeta()`. Only PostgreSQL needs to ask the server.
    pub async fn metadata(&self, column: &Column) -> Result<PhpArray, DbError> {
        let postgres = match &column.metadata {
            Metadata::Mysql(mysql) => return Ok(crate::metadata::mysql(mysql)),
            Metadata::Sqlite(sqlite, kind) => {
                return Ok(crate::drivers::sqlite::statement::metadata(sqlite, *kind));
            }
            Metadata::Postgres(postgres) => postgres,
        };
        let (length, table) = self
            .run(async |driver| driver.postgres_column(column).await)
            .await?;
        Ok(crate::metadata::postgres_values(
            &column.name,
            postgres,
            length,
            table,
        ))
    }

    /// `ATTR_TIMEOUT` on a SQLite connection.
    pub async fn sqlite_timeout(&self, milliseconds: u64) -> Result<(), DbError> {
        self.run(async |driver| match driver {
            Driver::Sqlite(sqlite) => sqlite.set_timeout(milliseconds).await,
            _ => Err(connection_error("ATTR_TIMEOUT is set on SQLite only")),
        })
        .await
    }

    pub async fn mysql_autocommit(&self, enabled: bool) -> Result<(), DbError> {
        self.run(async |driver| match driver {
            Driver::Mysql(mysql) => mysql.set_autocommit(enabled).await,
            _ => Err(connection_error("ATTR_AUTOCOMMIT is set on MySQL only")),
        })
        .await?;
        if let Some(log) = self.log() {
            log.borrow_mut()
                .record(format!("SET autocommit={}", u8::from(enabled)).into_bytes());
        }
        Ok(())
    }

    pub async fn server_attribute(&self, attribute: i64) -> Result<String, DbError> {
        self.run(async |driver| match (driver, attribute) {
            (Driver::Mysql(mysql), ATTR_SERVER_INFO) => mysql.server_info().await,
            (Driver::Postgres(postgres), ATTR_SERVER_INFO) => Ok(postgres.server_info()),
            (Driver::Mysql(mysql), _) => Ok(mysql.connection_status()),
            (Driver::Postgres(postgres), _) => Ok(postgres.connection_status().into()),
            (Driver::Sqlite(_), _) => Err(connection_error("Missing server connection")),
        })
        .await
    }

    pub fn observed_transaction_state(&self) -> Option<bool> {
        self.observed_transaction.get()
    }

    pub async fn transaction_state(&self) -> Option<bool> {
        self.run(async |driver| Ok(driver.transaction_state().await))
            .await
            .ok()
            .flatten()
    }

    #[cfg(test)]
    pub async fn reset(&self) -> Result<(), DbError> {
        self.run(async |driver| driver.reset().await).await
    }
}

/// An in-memory or temporary SQLite database lives only in its connection.
fn sqlite_in_memory(dsn: &crate::dsn::Dsn) -> bool {
    let path = dsn.get("filename", "");
    path.is_empty() || path == ":memory:" || path.contains("mode=memory")
}
