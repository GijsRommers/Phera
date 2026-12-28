//! Executing bound parameters releases all statement borrows before awaiting I/O.

use crate::errors::PdoError;
use phera_extension_api::value::Shared;

use crate::drivers::{Execution, Prepared, Rows};
use crate::dsn::DriverName;
use crate::errors::{DbError, ErrorState};
use crate::parameters::{self, Binding, Bindings};
use crate::placeholders::Parameter;
use crate::statement::{Statement, state};
use phera_extension_api::{Context, LocalFuture, NativeResult, Object, Value};
use std::cell::RefCell;

pub fn execute<'a>(
    context: &'a mut dyn Context,
    this: Option<Shared<Object>>,
    arguments: Vec<Value>,
) -> LocalFuture<'a, NativeResult> {
    execute_named(context, this, arguments, "PDOStatement::execute")
}

pub fn execute_named<'a>(
    context: &'a mut dyn Context,
    this: Option<Shared<Object>>,
    arguments: Vec<Value>,
    method: &'static str,
) -> LocalFuture<'a, NativeResult> {
    Box::pin(async move {
        let state = state(this.as_ref())?;
        if matches!(state.borrow().prepared, Prepared::Sqlite(_)) {
            return crate::drivers::sqlite::statement::execute(context, &state, &arguments, method)
                .await;
        }
        if let Some(params) = arguments.first().filter(|value| !value.is_null())
            && !crate::registering::register_all(context, &state, params).await?
        {
            let mut statement = state.borrow_mut();
            let bindings = match (&statement.prepared, statement.sql.parameters.first()) {
                (
                    Prepared::Emulated
                    | Prepared::Mysql(_)
                    | Prepared::Postgres { .. }
                    | Prepared::PostgresDeferred { .. }
                    | Prepared::PostgresUnnamed,
                    Some(Parameter::Position(_)),
                ) if !(matches!(statement.prepared, Prepared::Emulated)
                    && statement.connection.name == DriverName::Mysql
                    && statement.sql.has_only_unterminated_markers())
                    && statement
                        .sql
                        .parameters
                        .iter()
                        .all(|parameter| matches!(parameter, Parameter::Position(_))) =>
                {
                    Bindings::packed(params)
                }
                _ => None,
            };
            statement.bindings = match bindings {
                Some(bindings) => bindings,
                None => Bindings::from_execute_as_text(context, params)?,
            };
        }
        let keeps_text = matches!(
            state.borrow().prepared,
            Prepared::Postgres { .. }
                | Prepared::PostgresDeferred { .. }
                | Prepared::PostgresUnnamed
        );
        if keeps_text {
            // PostgreSQL gets the text of an object for an integer as well.
            crate::registering::keep_converted(context, &state, Binding::holds_object).await?;
        }
        if refuses_objects(&state.borrow()) {
            let mut statement = state.borrow_mut();
            statement.close_cursor();
            statement.error = ErrorState::Success;
            return Ok(Value::Bool(false));
        }
        let mut objects = None;
        let (connection, sql, prepared, values) = {
            let statement = state.borrow();
            let values = match &statement.bindings {
                Bindings::Packed(array) => {
                    let expected = statement.sql.parameters.len();
                    let mismatch = match statement.prepared {
                        Prepared::Emulated => !array.is_empty() && array.len() != expected,
                        Prepared::Mysql(_) => array.len() != expected,
                        _ => array.len() > expected,
                    };
                    if mismatch {
                        let detail = match (&statement.prepared, statement.connection.name) {
                            (Prepared::Mysql(_), DriverName::Mysql) => "",
                            (
                                Prepared::Postgres { .. }
                                | Prepared::PostgresDeferred { .. }
                                | Prepared::PostgresUnnamed,
                                DriverName::Postgres,
                            ) => "parameter was not defined",
                            _ => "number of bound variables does not match number of tokens",
                        };
                        Err(DbError::parameter(detail))
                    } else {
                        Ok(parameters::read_packed(context, array)?)
                    }
                }
                Bindings::Keyed(bindings) => {
                    let ordered = match statement.prepared {
                        Prepared::Emulated
                            if bindings.is_empty()
                                || (statement.connection.name == DriverName::Mysql
                                    && statement.sql.has_only_unterminated_markers()) =>
                        {
                            Ok(Vec::new())
                        }
                        Prepared::Emulated => parameters::ordered(&statement.sql, bindings),
                        _ => crate::native_parameters::ordered(
                            &statement.sql,
                            bindings,
                            statement.connection.name,
                        ),
                    };
                    let omit = statement.connection.name == DriverName::Postgres
                        && !matches!(statement.prepared, Prepared::Emulated)
                        && statement.sql.parameters.is_empty();
                    match ordered {
                        Ok(bindings)
                            if !omit
                                && bindings.iter().any(|binding| binding.value.is_object()) =>
                        {
                            objects = Some(bindings.into_iter().cloned().collect::<Vec<_>>());
                            Ok(Vec::new())
                        }
                        Ok(bindings) => Ok(bindings
                            .into_iter()
                            .map(|binding| {
                                if omit {
                                    Ok(parameters::BoundValue::Null)
                                } else {
                                    binding.read_for(context, &statement.prepared)
                                }
                            })
                            .collect::<Result<Vec<_>, _>>()?),
                        Err(error) => Err(error),
                    }
                }
            };
            (
                statement.connection.clone(),
                statement.sql.clone(),
                statement.prepared.clone(),
                values,
            )
        };
        let mut values = match values {
            Ok(values) => values,
            Err(error) => return fail(&state, context, error, method),
        };
        for binding in objects.iter().flatten() {
            values.push(binding.resolve(context, &prepared).await?);
        }
        let stream_owner = state.borrow_mut().stream_owner.take();
        let execution = {
            let attrs = connection.attributes.borrow();
            let mysql_stream = (connection.name == DriverName::Mysql && !attrs.mysql_buffered)
                .then(|| stream_owner.clone().unwrap_or_default());
            let postgres_stream = state
                .borrow()
                .postgres_lazy
                .then(|| stream_owner.clone().unwrap_or_default());
            Execution {
                national_strings: attrs.national_strings,
                stringify: attrs.stringify,
                mysql_stream,
                postgres_stream,
            }
        };
        let new_owner = execution
            .mysql_stream
            .clone()
            .or_else(|| execution.postgres_stream.clone());
        let driver = &connection.driver;
        if let Some(owner) = stream_owner
            && let Err(error) = driver.close_stream(owner).await
        {
            return fail(&state, context, error, method);
        }
        let prepared = if let Prepared::PostgresDeferred { number } = prepared {
            match driver.prepare(&sql, number).await {
                Ok(prepared) => {
                    state.borrow_mut().prepared = prepared.clone();
                    prepared
                }
                Err(error) => return fail(&state, context, error, method),
            }
        } else {
            prepared
        };
        let result = driver.execute(&sql, &prepared, &values, execution).await;
        if let Some(active) = driver.observed_transaction_state() {
            connection.transaction.set(active);
        }
        match result {
            Ok(rows) => {
                let mut statement = state.borrow_mut();
                statement.stream_owner =
                    new_owner.filter(|_| rows.has_pending_rows || !rows.columns.is_empty());
                statement.set_rows(rows);
                statement.error = ErrorState::Success;
                Ok(Value::Bool(true))
            }
            Err(error) => fail(&state, context, error, method),
        }
    })
}

/// PHP's MySQL client does not run a statement with an object that was
/// assigned to a bound variable later, and reports no error.
fn refuses_objects(statement: &Statement) -> bool {
    matches!(statement.prepared, Prepared::Mysql(_))
        && matches!(&statement.bindings, Bindings::Keyed(bindings)
            if bindings.values().any(Binding::holds_object))
}

pub fn fail(
    state: &RefCell<Statement>,
    context: &mut dyn Context,
    error: DbError,
    method: &str,
) -> NativeResult {
    let error = keep_error(state, error);
    let mode = {
        let statement = state.borrow();
        statement.connection.attributes.borrow().errors
    };
    error.report(context, mode, method)
}

/// Makes `error` the one that `errorInfo()` tells, and returns it as PHP
/// reports it.
pub fn keep_error(state: &RefCell<Statement>, mut error: DbError) -> DbError {
    let mut statement = state.borrow_mut();
    if statement.connection.name == crate::dsn::DriverName::Sqlite {
        crate::drivers::sqlite::normalize(
            &mut error,
            statement.connection.attributes.borrow().extended,
        );
    }
    let mut diagnostic = error.clone();
    if error.state == "HY093" {
        if statement.connection.name == crate::dsn::DriverName::Postgres {
            if let Some(previous) = statement.connection.last_error.borrow().as_ref() {
                diagnostic.code = previous.code;
                diagnostic.detail = previous.detail.clone();
            }
        } else if let ErrorState::Failed(previous) = &statement.error {
            diagnostic.code = previous.code;
            diagnostic.detail = previous.detail.clone();
        } else {
            diagnostic.code = None;
            diagnostic.detail.clear();
        }
    }
    statement.error = ErrorState::Failed(diagnostic);
    if error.state != "HY093" {
        *statement.connection.last_error.borrow_mut() = Some(error.clone());
    }
    statement.set_rows(Rows::default());
    error
}
