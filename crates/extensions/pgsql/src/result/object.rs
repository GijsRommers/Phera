//! `pg_fetch_object($result)` hydrates columns into properties before construction.

use phera_extension_api::{Context, LocalFuture, NativeError, NativeResult, SyncFn, Value, args};

use super::{Mode, closed, of};

/// `pg_fetch_object($result)`: no class to load and no constructor to call.
pub fn select_fetch_object(arguments: &[Option<Value>]) -> Option<SyncFn> {
    (arguments.len() <= 2).then_some(fetch_plain_object)
}

fn fetch_plain_object(c: &mut dyn Context, a: &[Value]) -> NativeResult {
    let handle = of(a)?;
    let mut result = handle.borrow_mut();
    let state = result.as_mut().ok_or_else(closed)?;
    let index = state.row(c, args::int(a, 1), "pg_fetch_object")?;
    let Some(row) = index.and_then(|index| state.rows.values.get(index)) else {
        return Ok(Value::Bool(false));
    };
    // The object takes the row as `pg_fetch_assoc` makes it, so a column "1"
    // has a number as its key, which `$row->{'1'}` does not find in PHP either.
    c.create_object("stdClass", state.array(row, Mode::Assoc))
}

pub fn fetch_object(c: &mut dyn Context, a: Vec<Value>) -> LocalFuture<'_, NativeResult> {
    Box::pin(async move {
        let name = args::string(&a, 2).map_or_else(|| "stdClass".into(), |s| s.to_string_lossy());
        let Some(class) = c.lookup_class(&name).await? else {
            return Err(NativeError::type_error(format!(
                "pg_fetch_object(): Argument #3 ($class) must be a valid class name, {name} given"
            )));
        };
        let handle = of(&a)?;
        let (value, rest) = {
            let mut result = handle.borrow_mut();
            let state = result.as_mut().ok_or_else(closed)?;
            let index = state.row(c, args::int(&a, 1), "pg_fetch_object")?;
            let Some(row) = index.and_then(|index| state.rows.values.get(index)) else {
                return Ok(Value::Bool(false));
            };
            let mut row = state.entries(row);
            let value = c.create_row_object(&name, &mut row, true)?;
            // `__set()` may fetch from this result, so it is free by then.
            (value, row.collect::<Vec<_>>())
        };
        let arguments = args::array(&a, 3);
        if let Value::Object(object) = &value {
            for (name, value) in rest {
                c.set_row_column(object, name, value).await?;
            }
            if c.has_method(object, "__construct") {
                let arguments = arguments.map_or_else(Vec::new, |arguments| {
                    arguments.iter().map(|(_, arg)| arg.clone()).collect()
                });
                c.call_method(object.clone(), "__construct", arguments)
                    .await?;
            } else if arguments.is_some_and(|a| !a.is_empty()) {
                // PHP names the argument before it.
                return Err(NativeError::value_error(format!(
                    "pg_fetch_object(): Argument #3 ($class) must be empty when the specified \
                     class ({}) does not have a constructor",
                    class.name()
                )));
            }
        }
        Ok(value)
    })
}
