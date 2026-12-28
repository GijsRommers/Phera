//! `querySingle()` executes once; `query()` returns a reset cursor, as PHP does.
//!
//! Both run the first statement of the text, or all of them if the caller
//! leaves the result alone: `$db->query('DELETE FROM a; DELETE FROM b');`

use crate::diagnostics::session;
use crate::statement::State;
use phera_extension_api::value::Shared;
use phera_extension_api::{Context, LocalFuture, NativeResult, Object, PhpArray, Value, args};
use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;
use std::rc::Rc;

async fn run(
    context: &mut dyn Context,
    this: Option<Shared<Object>>,
    arguments: Vec<Value>,
    single: bool,
    unused: bool,
) -> NativeResult {
    let session = session(this.as_ref())?;
    session.database()?;
    let sql = args::string(&arguments, 0)
        .map(|s| s.to_string_lossy())
        .unwrap_or_default();
    if sql.is_empty() {
        return Ok(Value::Bool(false));
    }
    let method = if single {
        "SQLite3::querySingle"
    } else {
        "SQLite3::query"
    };
    if unused {
        return crate::connection::run_all(context, &session, sql, method, false).await;
    }
    let database = session.database_for(context, &sql)?;
    let handle = match database.prepare(sql).await {
        Ok(handle) => handle,
        Err(error) => return session.fail(context, error, method, "Unable to prepare statement: "),
    };
    let execution = match handle.execute(Vec::new()).await {
        Ok(execution) => execution,
        Err(error) => return session.fail(context, error, method, "Unable to execute statement: "),
    };
    session.success();
    handle
        .reset()
        .await
        .map_err(|e| phera_extension_api::NativeError::error(e.message))?;
    if single {
        return match (execution.first, args::bool(&arguments, 1).unwrap_or(false)) {
            (Some(row), true) => crate::result::row(row, &execution.description.columns, 1),
            (Some(row), false) => Ok(row
                .into_iter()
                .next()
                .map_or(Value::Null, crate::result::value)),
            (None, true) => Ok(Value::from(PhpArray::new())),
            (None, false) => Ok(Value::Null),
        };
    }
    let state = Rc::new(RefCell::new(State {
        session: session.clone(),
        handle: Some(handle),
        empty: false,
        bindings: BTreeMap::new(),
        started: Cell::new(false),
        stepped: Cell::new(false),
        failed: RefCell::new(None),
        current: RefCell::new(None),
    }));
    session.statements.borrow_mut().push(Rc::downgrade(&state));
    crate::result::create(context, state, false)
}

pub fn query<'a>(
    context: &'a mut dyn Context,
    this: Option<Shared<Object>>,
    arguments: Vec<Value>,
) -> LocalFuture<'a, NativeResult> {
    let unused = context.result_is_unused();
    Box::pin(run(context, this, arguments, false, unused))
}
pub fn single<'a>(
    context: &'a mut dyn Context,
    this: Option<Shared<Object>>,
    arguments: Vec<Value>,
) -> LocalFuture<'a, NativeResult> {
    let unused = context.result_is_unused();
    Box::pin(run(context, this, arguments, true, unused))
}
