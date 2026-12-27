//! `mysqli_query($db, "SELECT 1")` returns a result, and DML returns true.

use std::sync::Arc;

use phera_db_drivers::drivers::mysql::{Outcome, StoredRows};
use phera_db_drivers::errors::DbError;
use phera_extension_api::{Context, NativeError, NativeResult, Value, args};

use crate::result::stream::Stream;

use super::{Connection, Handle, run};
use crate::{errors, result};

pub const QUERY: usize = 0;
pub const REAL_QUERY: usize = 1;
pub const MULTI_QUERY: usize = 2;
pub const NEXT: usize = 3;
pub const STORE: usize = 4;
pub const USE: usize = 5;
pub const MORE: usize = 6;

pub struct Pending {
    pub rows: StoredRows,
    pub stream: Option<Stream>,
}

pub async fn execute<const OP: usize>(
    context: &mut dyn Context,
    state: Handle,
    arguments: &[Value],
    call: &str,
) -> NativeResult {
    let lease = match super::lease(context, &state, call).await {
        Ok(lease) => lease,
        Err(answer) => return answer,
    };
    if OP == NEXT {
        let mut state = state.borrow_mut();
        state.pending = None;
        return match state.more.pop_front() {
            Some(Ok(outcome)) => {
                state.observe(&outcome);
                let has_columns = !outcome.rows.columns.is_empty();
                state.pending = has_columns.then_some(Pending {
                    rows: outcome.rows,
                    stream: None,
                });
                Ok(Value::Bool(true))
            }
            Some(Err(error)) => failure(context, &mut state, error, call),
            None => Ok(Value::Bool(false)),
        };
    }
    let sql = args::bytes(arguments, 0).to_vec();
    if sql.is_empty() {
        let index = if call.starts_with("mysqli::") { 1 } else { 2 };
        return Err(NativeError::value_error(format!(
            "{call}(): Argument #{index} ($query) must not be empty"
        )));
    }
    // A fork replays what the script changed about its session.
    let noted = state.borrow().session.concerns(&sql).then(|| sql.clone());
    let mode = args::int(arguments, 1).unwrap_or_default();
    if OP == QUERY {
        if mode & 8 != 0 {
            return Err(NativeError::error("MYSQLI_ASYNC is not supported"));
        }
        if !matches!(mode, 0 | 1 | 16) {
            let index = if call.starts_with("mysqli::") { 2 } else { 3 };
            return Err(NativeError::value_error(format!(
                "{call}(): Argument #{index} ($result_mode) must be either MYSQLI_USE_RESULT \
                 or MYSQLI_STORE_RESULT"
            )));
        }
    }
    if state.borrow().waiting_for_result() {
        return failure(
            context,
            &mut state.borrow_mut(),
            errors::out_of_sync(),
            call,
        );
    }
    if OP == REAL_QUERY || (OP == QUERY && mode == 1) {
        let native = state.borrow().native_numbers;
        let stream = Stream::new(&state, lease.clone());
        let owner = stream.owner.clone();
        let output = run(&lease, move |driver| {
            Box::pin(async move {
                let outcome = driver.start_native_stream(&sql, native, &owner).await?;
                let done = outcome.rows.columns.is_empty();
                let backslashes = done.then(|| driver.backslashes_enabled());
                Ok((outcome, backslashes))
            })
        })
        .await;
        let (outcome, backslashes) = match output {
            Ok(outcome) => outcome,
            Err(error) => return failure(context, &mut state.borrow_mut(), error, call),
        };
        {
            let mut state = state.borrow_mut();
            state.observe(&outcome);
            if let Some(sql) = &noted {
                state.session.ran(sql);
            }
            if let Some(backslashes) = backslashes {
                state.backslashes = backslashes;
            }
        }
        if !outcome.rows.columns.is_empty() {
            state.borrow_mut().pending_stream = Some(Arc::downgrade(&stream.owner));
            let pending = Pending {
                rows: outcome.rows,
                stream: Some(stream),
            };
            if OP == REAL_QUERY {
                state.borrow_mut().pending = Some(pending);
            } else {
                return result::create_pending(context, pending, native, true).await;
            }
        }
        return Ok(Value::Bool(true));
    }
    let native = state.borrow().native_numbers;
    let output = run(&lease, move |driver| {
        Box::pin(async move {
            let outcomes = if OP == MULTI_QUERY {
                driver.query_multiple(&sql).await?
            } else {
                vec![Ok(driver.query_native(&sql, native).await?)]
            };
            Ok((outcomes, driver.backslashes_enabled()))
        })
    })
    .await;
    let (outcomes, backslashes) = match output {
        Ok(output) => output,
        Err(error) => return failure(context, &mut state.borrow_mut(), error, call),
    };
    let mut outcomes = outcomes.into_iter();
    let Some(Ok(outcome)) = outcomes.next() else {
        return Ok(Value::Bool(false));
    };
    let mut state = state.borrow_mut();
    state.observe(&outcome);
    state.backslashes = backslashes;
    if OP == MULTI_QUERY {
        state.session.lose("it ran statements with multi_query()");
    } else if let Some(sql) = &noted {
        state.session.ran(sql);
    }
    if OP == QUERY {
        if !outcome.rows.columns.is_empty() {
            return result::create_rows(context, outcome.rows, false);
        }
    } else {
        state.more = outcomes.collect();
        if !outcome.rows.columns.is_empty() {
            state.pending = Some(Pending {
                rows: outcome.rows,
                stream: None,
            });
        }
    }
    Ok(Value::Bool(true))
}

pub fn more_results(state: Handle) -> NativeResult {
    let state = state.borrow();
    state.ensure_open()?;
    Ok(Value::Bool(!state.more.is_empty()))
}

pub async fn result_operation<const OP: usize>(
    context: &mut dyn Context,
    state: Handle,
) -> NativeResult {
    let (pending, native) = {
        let mut state = state.borrow_mut();
        state.ensure_open()?;
        (state.pending.take(), state.native_numbers)
    };
    match pending {
        Some(pending) => result::create_pending(context, pending, native, OP == USE).await,
        None => Ok(Value::Bool(false)),
    }
}

impl Connection {
    pub fn observe(&mut self, result: &Outcome) {
        self.error = None;
        self.pending_stream = None;
        self.field_count = result.rows.columns.len();
        self.reply.affected = result.reply.affected;
        self.reply.insert_id = result.reply.insert_id;
        self.reply.warnings = result.reply.warnings;
        self.reply.info.clone_from(&result.reply.info);
    }
}

pub fn failure(
    context: &mut dyn Context,
    state: &mut Connection,
    mut error: DbError,
    call: &str,
) -> NativeResult {
    if error.code == Some(2014) {
        error = errors::out_of_sync();
    }
    state.error = Some(error.clone());
    state.reply.affected = result::stream::UNKNOWN;
    errors::report(context, &error, call, false)
}
