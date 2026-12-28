//! `getSQL(true)` binds current values without executing the statement.
use crate::statement::{bindings, closed, state};
use phera_extension_api::value::Shared;
use phera_extension_api::{Context, LocalFuture, NativeError, NativeResult, Object, Value, args};

pub fn count(_: &mut dyn Context, this: Option<&Shared<Object>>, _: &[Value]) -> NativeResult {
    let state = state(this)?;
    Ok(Value::Int(
        state
            .borrow()
            .handle
            .as_ref()
            .ok_or_else(closed)?
            .description
            .parameters
            .len() as i64,
    ))
}

pub fn readonly(_: &mut dyn Context, this: Option<&Shared<Object>>, _: &[Value]) -> NativeResult {
    let state = state(this)?;
    Ok(Value::Bool(
        state
            .borrow()
            .handle
            .as_ref()
            .ok_or_else(closed)?
            .description
            .readonly,
    ))
}

pub fn busy(_: &mut dyn Context, this: Option<&Shared<Object>>, _: &[Value]) -> NativeResult {
    let state = state(this)?;
    Ok(Value::Bool(state.borrow().current.borrow().is_some()))
}

pub fn explain(_: &mut dyn Context, this: Option<&Shared<Object>>, _: &[Value]) -> NativeResult {
    let state = state(this)?;
    Ok(Value::Int(i64::from(
        state
            .borrow()
            .handle
            .as_ref()
            .ok_or_else(closed)?
            .description
            .explain,
    )))
}

pub fn sql<'a>(
    context: &'a mut dyn Context,
    this: Option<Shared<Object>>,
    arguments: Vec<Value>,
) -> LocalFuture<'a, NativeResult> {
    Box::pin(async move {
        let state = state(this.as_ref())?;
        let handle = state.borrow().handle.clone().ok_or_else(closed)?;
        let bound = bindings(context, &state).await?;
        if state.borrow().stepped.get() {
            // SQLite refuses each value while the statement runs.
            let session = state.borrow().session.clone();
            let mut thrown = None;
            for (index, _) in bound {
                let failed = session.fail_with(
                    context,
                    phera_sqlite::Error::misuse(),
                    "SQLite3Stmt::getSQL",
                    format!("Unable to bind parameter number {index}"),
                );
                if let Err(error) = failed {
                    thrown = Some(match thrown {
                        Some(previous) => context.chain_exception(error, previous),
                        None => error,
                    });
                }
            }
            if let Some(error) = thrown {
                return Err(error);
            }
        } else {
            handle
                .bind(bound)
                .await
                .map_err(|e| NativeError::error(e.message))?;
        }
        if !args::bool(&arguments, 0).unwrap_or(false) {
            return Ok(Value::from(
                handle
                    .source()
                    .await
                    .map_err(|e| NativeError::error(e.message))?,
            ));
        }
        Ok(handle
            .expanded_sql()
            .await
            .map_err(|e| NativeError::error(e.message))?
            .map_or(Value::Bool(false), Value::from))
    })
}
