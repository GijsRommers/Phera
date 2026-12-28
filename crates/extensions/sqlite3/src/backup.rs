//! `backup()` uses the shared engine's page snapshot; destination statements must be closed.

use crate::diagnostics::session;
use phera_extension_api::value::Shared;
use phera_extension_api::{Context, LocalFuture, NativeError, NativeResult, Object, Value, args};

pub fn backup<'a>(
    context: &'a mut dyn Context,
    this: Option<Shared<Object>>,
    arguments: Vec<Value>,
) -> LocalFuture<'a, NativeResult> {
    Box::pin(async move {
        let source = session(this.as_ref())?;
        // The signature lets only an object through.
        let Value::Object(object) = args::value(&arguments, 0) else {
            return Err(NativeError::type_error(
                "SQLite3::backup(): Argument #1 ($destination) must be of type SQLite3",
            ));
        };
        let target = session(Some(object)).map_err(|_| {
            NativeError::type_error(format!(
                "SQLite3::backup(): Argument #1 ($destination) must be of type SQLite3, {} given",
                object.class.display_name()
            ))
        })?;
        let source_name = args::string(&arguments, 1)
            .map(|s| s.to_string_lossy())
            .unwrap_or_else(|| "main".into());
        let target_name = args::string(&arguments, 2)
            .map(|s| s.to_string_lossy())
            .unwrap_or_else(|| "main".into());
        match source
            .database()?
            .backup(&target.database()?, source_name, target_name)
            .await
        {
            Ok(()) => Ok(Value::Bool(true)),
            Err(error) => source.fail(context, error, "SQLite3::backup", "Backup failed: "),
        }
    })
}
