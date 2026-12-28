//! `$s->execute([1]); $s->fetch();` without a future: most statements of
//! SQLite finish on the PHP worker at once.
//!
//! Each function here does what its method does, or returns `None`. The
//! method then starts again, so nothing before that may show in PHP.

use phera_extension_api::value::Shared;
use std::cell::RefCell;
use std::rc::Rc;

use phera_extension_api::{Context, NativeResult, Object, Value};
use phera_sqlite::Batch;

use super::fetch::keep;
use super::statement::{finish, out_of_range, take_rows, value, values};
use crate::connection::session;
use crate::drivers::Prepared;
use crate::fetch::FetchMode;
use crate::fetch_class::RowClass;
use crate::parameters::Bindings;
use crate::statement::{Statement, state};
use crate::stream_fetch::Reader;

fn handle(statement: &RefCell<Statement>) -> Option<Rc<phera_sqlite::Statement>> {
    match &statement.borrow().prepared {
        Prepared::Sqlite(handle) => Some(handle.clone()),
        _ => None,
    }
}

pub fn execute(
    context: &mut dyn Context,
    this: &Shared<Object>,
    arguments: &[Value],
) -> Option<NativeResult> {
    let state = state(Some(this)).ok()?;
    run(context, &state, arguments.first(), "PDOStatement::execute")
}

/// Runs a statement up to its first row.
pub fn run(
    context: &mut dyn Context,
    state: &RefCell<Statement>,
    parameters: Option<&Value>,
    method: &str,
) -> Option<NativeResult> {
    let handle = handle(state)?;
    if handle.is_empty() || handle.names_files() {
        return None;
    }
    if let Some(parameters) = parameters.filter(|value| !value.is_null()) {
        let Value::Array(array) = &*parameters.deref() else {
            return None;
        };
        if !array.iter().all(|(_, value)| is_plain(value)) {
            return None;
        }
        let bindings = match Bindings::packed(parameters) {
            Some(packed) => packed,
            None => Bindings::from_execute(parameters).ok()?,
        };
        state.borrow_mut().bindings = bindings;
    }
    let values = {
        let statement = state.borrow();
        if let Bindings::Keyed(bindings) = &statement.bindings
            && !bindings
                .values()
                .all(|binding| is_plain(&binding.value.deref()))
        {
            return None;
        }
        match values(context, &statement, &handle) {
            Ok(values) => values,
            Err(error) => return Some(Err(error)),
        }
    };
    let Some(values) = values else {
        return Some(out_of_range(context, state, method));
    };
    let mut batch = std::mem::take(&mut state.borrow_mut().sqlite_batch);
    let started = match handle.try_start(values, &mut batch) {
        Ok(Some(progress)) => Ok(progress),
        Ok(None) => {
            state.borrow_mut().sqlite_batch = batch;
            return None;
        }
        Err(error) => Err(error),
    };
    Some(finish(context, state, &handle, started, batch, method))
}

/// Whether reading the value as text or a number runs no PHP and warns of
/// nothing.
fn is_plain(value: &Value) -> bool {
    match value {
        Value::Null
        | Value::Boolean(_)
        | Value::Int(_)
        | Value::String(_)
        | Value::InternedStr(_) => true,
        Value::Double(number) => number.get().is_finite(),
        _ => false,
    }
}

/// Reads the next row. `None` if that is not done at once.
fn fill(
    context: &mut dyn Context,
    state: &RefCell<Statement>,
    method: &'static str,
) -> Option<Result<(), NativeResult>> {
    let mut statement = state.borrow_mut();
    let has_row = statement.has_row();
    let Statement {
        prepared,
        sqlite_batch,
        sqlite_row,
        sqlite_failed,
        stream_owner,
        ..
    } = &mut *statement;
    let Prepared::Sqlite(handle) = prepared else {
        // The rows of a server are here, or still on their way.
        return stream_owner.is_none().then_some(Ok(()));
    };
    if has_row {
        return Some(Ok(()));
    }
    if handle.is_broken() || sqlite_failed.is_some() {
        return None;
    }
    sqlite_batch.clear();
    *sqlite_row = 0;
    match handle.try_next(Some(1), sqlite_batch) {
        Ok(progress) => progress.map(|_| Ok(())),
        Err(error) => {
            drop(statement);
            Some(
                keep(
                    context,
                    state,
                    Err(error),
                    Batch::default(),
                    false,
                    Reader::Method(method),
                )
                .map(drop),
            )
        }
    }
}

pub fn fetch(
    context: &mut dyn Context,
    this: &Shared<Object>,
    arguments: &[Value],
) -> Option<NativeResult> {
    let state = state(Some(this)).ok()?;
    if arguments.len() > 1 || !makes_plain_rows(&state, arguments) {
        return None;
    }
    state.borrow_mut().forget_error();
    if let Err(result) = fill(context, &state, "PDOStatement::fetch")? {
        return Some(result);
    }
    Some(crate::fetch::fetch(context, Some(this), arguments))
}

/// `fetchObject(Row::class)` for a class that runs no code of its own.
pub fn object(
    context: &mut dyn Context,
    this: &Shared<Object>,
    arguments: &[Value],
) -> Option<NativeResult> {
    let class = match arguments {
        [] | [Value::Null] => context.plain_row_class("stdClass"),
        [_] => {
            let name = phera_extension_api::args::string(arguments, 0)?;
            context.plain_row_class(std::str::from_utf8(name.as_bytes()).ok()?)
        }
        _ => None,
    }?;
    let state = state(Some(this)).ok()?;
    state.borrow_mut().forget_error();
    if let Err(result) = fill(context, &state, "PDOStatement::fetchObject")? {
        return Some(result);
    }
    Some(RowClass::plain(class.name()).next_at_once(context, this))
}

pub fn column(
    context: &mut dyn Context,
    this: &Shared<Object>,
    arguments: &[Value],
) -> Option<NativeResult> {
    let state = state(Some(this)).ok()?;
    state.borrow_mut().forget_error();
    if let Err(result) = fill(context, &state, "PDOStatement::fetchColumn")? {
        return Some(result);
    }
    Some(crate::fetch::column(context, Some(this), arguments))
}

/// `fetchAll()` makes its rows from the cells as SQLite gave them, and of
/// one column it reads no other cells.
pub fn all(
    context: &mut dyn Context,
    this: &Shared<Object>,
    arguments: &[Value],
) -> Option<NativeResult> {
    let state = state(Some(this)).ok()?;
    if !makes_plain_rows(&state, arguments) {
        return None;
    }
    state.borrow_mut().forget_error();
    let Some(handle) = handle(&state) else {
        return is_received(&state).then(|| crate::fetch_all::all(context, Some(this), arguments));
    };
    if handle.is_broken() || state.borrow().sqlite_failed.is_some() {
        return None;
    }
    let configuration = match crate::fetch_all::configuration(&state.borrow(), arguments) {
        Ok(configuration) => configuration,
        Err(error) => return Some(Err(error)),
    };
    let one = (configuration.flags == 0 && matches!(configuration.mode, FetchMode::Column))
        .then_some(configuration.column)
        .filter(|column| *column < state.borrow().rows.columns.len());
    let mut statement = state.borrow_mut();
    // What is left of the last batch, mostly the first row.
    take_rows(&mut statement);
    let mut batch = std::mem::take(&mut statement.sqlite_batch);
    let read = match one {
        Some(column) => handle.try_column(column, &mut batch),
        None => handle.try_next(None, &mut batch),
    };
    let paused = match read {
        Ok(progress) => progress.is_none_or(|progress| progress.paused),
        Err(error) => {
            drop(statement);
            return keep(context, &state, Err(error), batch, true, Reader::All).err();
        }
    };
    if paused {
        // The rows until now stay with the statement.
        match one {
            Some(column) => take_column(&mut statement, &mut batch, column),
            None => {
                std::mem::swap(&mut statement.sqlite_batch, &mut batch);
                take_rows(&mut statement);
            }
        }
        return None;
    }
    statement.sqlite_batch = batch;
    Some(crate::fetch_all::rows(
        context,
        &mut statement,
        &configuration,
        one,
    ))
}

/// Adds rows of which only one column was read.
fn take_column(statement: &mut Statement, batch: &mut Batch, column: usize) {
    for row in 0..batch.len() {
        let before = std::iter::repeat_n(Value::Null, column);
        let row = before.chain(batch.take_row(row).map(value));
        statement.rows.values.push(row);
    }
}

/// Whether a server has nothing more to send for this statement.
fn is_received(state: &RefCell<Statement>) -> bool {
    state.borrow().stream_owner.is_none()
}

/// Whether the fetch mode makes no objects of a PHP class, whose constructor
/// would run.
fn makes_plain_rows(state: &RefCell<Statement>, arguments: &[Value]) -> bool {
    let mode = phera_extension_api::args::int(arguments, 0).unwrap_or(0);
    FetchMode::parse(
        mode & crate::constants::FETCH_MODE_BITS,
        state.borrow().fetch,
    )
    .is_ok_and(|mode| !matches!(mode, FetchMode::Class))
}

pub fn close(
    context: &mut dyn Context,
    this: &Shared<Object>,
    arguments: &[Value],
) -> Option<NativeResult> {
    let state = state(Some(this)).ok()?;
    match handle(&state) {
        Some(handle) if handle.try_stop() => {}
        Some(_) => return None,
        None if is_received(&state) => {}
        None => return None,
    }
    Some(crate::statement::close(context, Some(this), arguments))
}

pub fn exec(
    context: &mut dyn Context,
    this: &Shared<Object>,
    arguments: &[Value],
) -> Option<NativeResult> {
    let session = session(Some(this)).ok()?;
    let database = session.driver.sqlite()?;
    let sql = phera_extension_api::args::string(arguments, 0)?;
    let sql = std::str::from_utf8(sql.as_bytes()).ok()?;
    if sql.is_empty() {
        return None;
    }
    Some(match database.try_exec(sql)? {
        Ok(changes) => {
            session.success();
            Ok(Value::Int(changes as i64))
        }
        Err(error) => session.fail(context, super::error(error), "PDO::exec"),
    })
}

pub fn last_id(_: &mut dyn Context, this: &Shared<Object>, _: &[Value]) -> Option<NativeResult> {
    let session = session(Some(this)).ok()?;
    let id = session.driver.sqlite()?.try_last_id()?;
    session.success();
    Some(Ok(Value::from(id.to_string())))
}

pub fn in_transaction(
    _: &mut dyn Context,
    this: &Shared<Object>,
    _: &[Value],
) -> Option<NativeResult> {
    let session = session(Some(this)).ok()?;
    let active = session.driver.sqlite()?.try_transaction()?;
    session.transaction.set(active);
    Some(Ok(Value::Bool(active)))
}

/// `beginTransaction()`, `commit()` and `rollBack()` with their SQL.
pub fn transaction(
    context: &mut dyn Context,
    this: &Shared<Object>,
    starts: bool,
    sql: &str,
    method: &str,
) -> Option<NativeResult> {
    let session = session(Some(this)).ok()?;
    let database = session.driver.sqlite()?;
    if database.try_transaction()? == starts {
        return None;
    }
    Some(match database.try_exec(sql)? {
        Ok(_) => {
            session.transaction.set(starts);
            session.success();
            Ok(Value::Bool(true))
        }
        Err(error) => session.fail(context, super::error(error), method),
    })
}

/// Whether the next row of `foreach` is there, or could be read at once.
pub fn has_next(state: &RefCell<Statement>) -> bool {
    let mut statement = state.borrow_mut();
    if statement.has_row() {
        return true;
    }
    let Statement {
        prepared,
        sqlite_batch,
        sqlite_row,
        sqlite_failed,
        ..
    } = &mut *statement;
    let Prepared::Sqlite(handle) = prepared else {
        return false;
    };
    if !handle.busy() {
        return false;
    }
    sqlite_batch.clear();
    *sqlite_row = 0;
    if let Err(error) = handle.try_next(Some(1), sqlite_batch) {
        *sqlite_failed = Some(error);
    }
    !sqlite_batch.is_empty()
}
