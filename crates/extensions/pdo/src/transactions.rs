//! `$pdo->beginTransaction(); ...; $pdo->rollBack();` waits without blocking the worker.

use phera_extension_api::value::Shared;

use phera_extension_api::{Context, LocalFuture, NativeResult, Object, Value};

use crate::connection::{Session, session};
use crate::constants::{SQLITE_TRANSACTION_MODE_EXCLUSIVE, SQLITE_TRANSACTION_MODE_IMMEDIATE};
use crate::drivers::sqlite::now::transaction;

#[derive(Clone, Copy)]
enum Operation {
    Begin,
    Commit,
    Rollback,
}

fn begin_sql(session: &Session) -> &'static str {
    match session.attributes.borrow().transaction_mode {
        // Pdo\Sqlite::ATTR_TRANSACTION_MODE; 0 for every other driver.
        SQLITE_TRANSACTION_MODE_IMMEDIATE => "BEGIN IMMEDIATE",
        SQLITE_TRANSACTION_MODE_EXCLUSIVE => "BEGIN EXCLUSIVE",
        _ => "BEGIN",
    }
}

pub fn begin_now(
    context: &mut dyn Context,
    this: &Shared<Object>,
    _: &[Value],
) -> Option<NativeResult> {
    let sql = begin_sql(&*session(Some(this)).ok()?);
    transaction(context, this, true, sql, "PDO::beginTransaction")
}

pub fn commit_now(
    context: &mut dyn Context,
    this: &Shared<Object>,
    _: &[Value],
) -> Option<NativeResult> {
    transaction(context, this, false, "COMMIT", "PDO::commit")
}

pub fn rollback_now(
    context: &mut dyn Context,
    this: &Shared<Object>,
    _: &[Value],
) -> Option<NativeResult> {
    transaction(context, this, false, "ROLLBACK", "PDO::rollBack")
}

fn run<'a>(
    context: &'a mut dyn Context,
    this: Option<Shared<Object>>,
    operation: Operation,
) -> LocalFuture<'a, NativeResult> {
    Box::pin(async move {
        let session = session(this.as_ref())?;
        let driver = &session.driver;
        let active = driver
            .transaction_state()
            .await
            .unwrap_or(session.transaction.get());
        let (sql, method, next) = match operation {
            Operation::Begin => {
                if active {
                    return Err(crate::errors::exception(
                        "There is already an active transaction",
                        None,
                        0,
                    ));
                }
                (begin_sql(&session), "PDO::beginTransaction", true)
            }
            Operation::Commit | Operation::Rollback => {
                if !active {
                    return Err(crate::errors::exception(
                        "There is no active transaction",
                        None,
                        0,
                    ));
                }
                match operation {
                    Operation::Commit => ("COMMIT", "PDO::commit", false),
                    _ => ("ROLLBACK", "PDO::rollBack", false),
                }
            }
        };
        let result = driver.run_unprepared(sql).await;
        match result {
            Ok(_) => {
                session.transaction.set(next);
                session.success();
                Ok(Value::Bool(true))
            }
            Err(error) => session.fail(context, error, method),
        }
    })
}

pub fn begin<'a>(
    context: &'a mut dyn Context,
    this: Option<Shared<Object>>,
    _: Vec<Value>,
) -> LocalFuture<'a, NativeResult> {
    run(context, this, Operation::Begin)
}

pub fn commit<'a>(
    context: &'a mut dyn Context,
    this: Option<Shared<Object>>,
    _: Vec<Value>,
) -> LocalFuture<'a, NativeResult> {
    run(context, this, Operation::Commit)
}

pub fn rollback<'a>(
    context: &'a mut dyn Context,
    this: Option<Shared<Object>>,
    _: Vec<Value>,
) -> LocalFuture<'a, NativeResult> {
    run(context, this, Operation::Rollback)
}

pub fn active<'a>(
    _: &'a mut dyn Context,
    this: Option<Shared<Object>>,
    _: Vec<Value>,
) -> LocalFuture<'a, NativeResult> {
    Box::pin(async move {
        let session = session(this.as_ref())?;
        let active = session
            .driver
            .transaction_state()
            .await
            .unwrap_or(session.transaction.get());
        session.transaction.set(active);
        Ok(Value::Bool(active))
    })
}
