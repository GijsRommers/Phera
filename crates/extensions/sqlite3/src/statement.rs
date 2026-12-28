//! `bindParam(':id', $id, SQLITE3_INTEGER)` reads the reference each time execute runs.

use crate::diagnostics::{Session, session};
use phera_extension_api::value::Shared;
use phera_extension_api::value::{to_float, to_int, to_php_string};
use phera_extension_api::{
    Context, LocalFuture, NativeError, NativeResult, Object, PhpArray, Value, WorkingDirectory,
    args,
};
use phera_sqlite::{Cell as SqlCell, kind};
use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;
use std::rc::Rc;

pub struct State {
    pub session: Rc<Session>,
    /// `None` once closed, and for a text without a statement.
    pub handle: Option<phera_sqlite::Statement>,
    /// Whether the text had no statement.
    pub empty: bool,
    pub bindings: BTreeMap<usize, (Value, i64)>,
    pub started: Cell<bool>,
    /// Whether it ran since its last reset: SQLite then takes no values.
    pub stepped: Cell<bool>,
    /// The error of its last step, which SQLite reports again when the
    /// statement is reset.
    pub failed: RefCell<Option<phera_sqlite::Error>>,
    pub current: RefCell<Option<Vec<SqlCell>>>,
}

/// Resets the statement, with the error that SQLite gives for it. A statement
/// that did not run since its last reset leaves the connection's error alone.
pub(crate) async fn rewind(
    state: &RefCell<State>,
) -> Result<Result<(), phera_sqlite::Error>, NativeError> {
    let handle = state.borrow().handle.clone().ok_or_else(closed)?;
    handle
        .reset()
        .await
        .map_err(|e| NativeError::error(e.message))?;
    let state = state.borrow();
    state.started.set(false);
    state.current.replace(None);
    let stepped = state.stepped.replace(false);
    if let Some(error) = state.failed.take() {
        *state.session.error.borrow_mut() = error.clone();
        return Ok(Err(error));
    }
    if stepped {
        state.session.success();
    }
    Ok(Ok(()))
}

/// The state of a statement that `SQLite3::prepare()` made, also if there is
/// nothing to run or if it is closed.
fn initialized(this: Option<&Shared<Object>>) -> Result<Rc<RefCell<State>>, NativeError> {
    this.and_then(|object| {
        object
            .native
            .borrow()
            .as_ref()
            .and_then(|native| native.downcast_ref::<Rc<RefCell<State>>>())
            .cloned()
    })
    .ok_or_else(database_closed)
}

/// The state of an open statement. PHP reports a closed one as a closed
/// database, and one with nothing to run as a closed statement.
pub fn state(this: Option<&Shared<Object>>) -> Result<Rc<RefCell<State>>, NativeError> {
    let state = initialized(this)?;
    if state.borrow().empty {
        return Err(closed());
    }
    if state.borrow().handle.is_none() {
        return Err(database_closed());
    }
    Ok(state)
}

fn database_closed() -> NativeError {
    NativeError::error("The SQLite3 object has not been correctly initialised or is already closed")
}

pub(crate) fn closed() -> NativeError {
    NativeError::error(
        "The SQLite3Stmt object has not been correctly initialised or is already closed",
    )
}

pub fn prepare<'a>(
    context: &'a mut dyn Context,
    this: Option<Shared<Object>>,
    arguments: Vec<Value>,
) -> LocalFuture<'a, NativeResult> {
    Box::pin(async move {
        let session = session(this.as_ref())?;
        let sql = args::string(&arguments, 0)
            .map(|s| s.to_string_lossy())
            .unwrap_or_default();
        session.database()?;
        if sql.is_empty() {
            return Ok(Value::Bool(false));
        }
        let handle = match session.database_for(context, &sql)?.prepare(sql).await {
            Ok(handle) => handle,
            Err(error) => {
                return session.fail(
                    context,
                    error,
                    "SQLite3::prepare",
                    "Unable to prepare statement: ",
                );
            }
        };
        session.success();
        let object = context.create_object("SQLite3Stmt", PhpArray::new())?;
        let Value::Object(instance) = &object else {
            return Err(NativeError::error("SQLite3Stmt could not be created"));
        };
        let state = Rc::new(RefCell::new(State {
            session: session.clone(),
            empty: handle.is_empty(),
            handle: Some(handle).filter(|handle| !handle.is_empty()),
            bindings: BTreeMap::new(),
            started: Cell::new(false),
            stepped: Cell::new(false),
            failed: RefCell::new(None),
            current: RefCell::new(None),
        }));
        session.statements.borrow_mut().push(Rc::downgrade(&state));
        *instance.native.borrow_mut() = Some(Box::new(state));
        Ok(object)
    })
}

/// `bindValue(':id', 5)` binds an integer: without a type, the value's own
/// counts.
pub fn bind_value(
    _: &mut dyn Context,
    this: Option<&Shared<Object>>,
    arguments: &[Value],
) -> NativeResult {
    let type_code = match &*args::value(arguments, 1).deref() {
        Value::Int(_) | Value::Boolean(_) => kind::INTEGER,
        Value::Double(_) => kind::FLOAT,
        Value::Null => kind::NULL,
        _ => kind::TEXT,
    };
    bind(this, arguments, type_code)
}

/// `bindParam(':id', $id)` binds a text: the variable is read later.
pub fn bind_param(
    _: &mut dyn Context,
    this: Option<&Shared<Object>>,
    arguments: &[Value],
) -> NativeResult {
    bind(this, arguments, kind::TEXT)
}

fn bind(this: Option<&Shared<Object>>, arguments: &[Value], default: i64) -> NativeResult {
    let state = state(this)?;
    let mut state = state.borrow_mut();
    let handle = state.handle.as_ref().ok_or_else(closed)?;
    let index = match args::value(arguments, 0) {
        Value::Int(index) => usize::try_from(*index).ok(),
        Value::InternedStr(name) => {
            let name = name.to_string_lossy();
            let name = if name.starts_with(':') || name.starts_with('@') {
                name
            } else {
                format!(":{name}")
            };
            handle
                .description
                .parameters
                .iter()
                .position(|p| p.as_ref() == Some(&name))
                .map(|i| i + 1)
        }
        Value::String(name) => {
            let name = name.to_string_lossy();
            let name = if name.starts_with(':') || name.starts_with('@') {
                name
            } else {
                format!(":{name}")
            };
            handle
                .description
                .parameters
                .iter()
                .position(|p| p.as_ref() == Some(&name))
                .map(|i| i + 1)
        }
        _ => None,
    };
    let Some(index) = index.filter(|i| *i > 0) else {
        return Ok(Value::Bool(false));
    };
    state.bindings.insert(
        index,
        (
            args::value(arguments, 1).clone(),
            args::int(arguments, 2).unwrap_or(default),
        ),
    );
    Ok(Value::Bool(true))
}

pub async fn bindings(
    context: &mut dyn Context,
    state: &RefCell<State>,
) -> Result<Vec<(usize, SqlCell)>, NativeError> {
    // An object's `__toString()` may use the statement.
    let bindings = state.borrow().bindings.clone();
    let mut result = Vec::with_capacity(bindings.len());
    for (index, (value, type_code)) in &bindings {
        let source = value;
        let value = value.deref().clone();
        let value = if value.is_null() {
            SqlCell::Null
        } else {
            match *type_code {
                kind::INTEGER => SqlCell::Integer(to_int(&value, context.diagnostics())?),
                kind::FLOAT => SqlCell::Real(to_float(&value, context.diagnostics())?),
                kind::TEXT => SqlCell::Text(text(context, &value).await?),
                kind::BLOB => SqlCell::Blob(text(context, &value).await?),
                kind::NULL => SqlCell::Null,
                _ => return Err(NativeError::value_error("Unknown parameter type")),
            }
        };
        if let Value::Reference(reference) = source {
            let converted = match &value {
                SqlCell::Integer(value) => Some(Value::Int(*value)),
                SqlCell::Real(value) => Some(Value::Float(*value)),
                _ => None,
            };
            // Release the read borrow before applying PHP's numeric conversion in place.
            if let Some(converted) = converted {
                *reference.borrow_mut() = converted;
            }
        }
        result.push((*index, value));
    }
    Ok(result)
}

async fn text(context: &mut dyn Context, value: &Value) -> Result<Vec<u8>, NativeError> {
    let text = match value {
        Value::Object(_) => context.stringify(value).await?,
        _ => to_php_string(value, context.diagnostics())?,
    };
    Ok(text.as_bytes().to_vec())
}

pub fn execute<'a>(
    context: &'a mut dyn Context,
    this: Option<Shared<Object>>,
    _: Vec<Value>,
) -> LocalFuture<'a, NativeResult> {
    Box::pin(async move {
        let state = initialized(this.as_ref())?;
        if state.borrow().empty {
            // PHP asks SQLite for the error of a statement that is not there.
            let session = state.borrow().session.clone();
            let error = session.error.borrow().clone();
            let result = session.fail(
                context,
                phera_sqlite::Error {
                    code: 7,
                    message: "out of memory".into(),
                },
                "SQLite3Stmt::execute",
                "Unable to execute statement: ",
            );
            *session.error.borrow_mut() = error;
            return result;
        }
        let (handle, session) = {
            let state = state.borrow();
            let handle = state.handle.clone().ok_or_else(database_closed)?;
            (handle, state.session.clone())
        };
        let values = bindings(context, &state).await?;
        if handle.names_files() {
            handle.set_directory(context.state().get_or_default::<WorkingDirectory>().path());
        }
        let result = handle.execute(values).await;
        state.borrow().failed.replace(None);
        match result {
            Ok(_) => {
                // A result without an error to report.
                let _ = rewind(&state).await?;
                session.success();
                crate::result::create(context, state, true)
            }
            Err(error) => {
                // PHP itself resets the statement after SQLITE_ERROR only.
                let waits = error.code & 255 != 1;
                state.borrow().stepped.set(waits);
                state.borrow().failed.replace(waits.then(|| error.clone()));
                session.fail(
                    context,
                    error,
                    "SQLite3Stmt::execute",
                    "Unable to execute statement: ",
                )
            }
        }
    })
}

pub fn reset<'a>(
    context: &'a mut dyn Context,
    this: Option<Shared<Object>>,
    _: Vec<Value>,
) -> LocalFuture<'a, NativeResult> {
    Box::pin(async move {
        let state = state(this.as_ref())?;
        let session = state.borrow().session.clone();
        match rewind(&state).await? {
            Ok(()) => Ok(Value::Bool(true)),
            Err(error) => session.fail(
                context,
                error,
                "SQLite3Stmt::reset",
                "Unable to reset statement: ",
            ),
        }
    })
}

pub fn clear<'a>(
    _: &'a mut dyn Context,
    this: Option<Shared<Object>>,
    _: Vec<Value>,
) -> LocalFuture<'a, NativeResult> {
    Box::pin(async move {
        let state = state(this.as_ref())?;
        let handle = state.borrow().handle.clone().ok_or_else(closed)?;
        handle
            .clear()
            .await
            .map_err(|e| NativeError::error(e.message))?;
        state.borrow_mut().bindings.clear();
        Ok(Value::Bool(true))
    })
}

pub fn close<'a>(
    _: &'a mut dyn Context,
    this: Option<Shared<Object>>,
    _: Vec<Value>,
) -> LocalFuture<'a, NativeResult> {
    Box::pin(async move {
        let state = initialized(this.as_ref())?;
        if std::mem::take(&mut state.borrow_mut().empty) {
            return Ok(Value::Bool(true));
        }
        let handle = state
            .borrow_mut()
            .handle
            .take()
            .ok_or_else(database_closed)?;
        handle
            .reset()
            .await
            .map_err(|e| NativeError::error(e.message))?;
        Ok(Value::Bool(true))
    })
}
