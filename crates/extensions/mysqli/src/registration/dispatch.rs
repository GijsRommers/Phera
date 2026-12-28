//! Procedural calls such as `mysqli_query($db, $sql)` share the method implementation.

use phera_extension_api::value::Shared;
use phera_extension_api::{
    Context, LocalFuture, MethodEnv, NativeError, NativeResult, Object, SyncFn, Value, args,
};

use crate::connection::{self, commands, escape, properties, query};
use crate::{errors, options, result};

pub fn connect_method<'a, const REAL: bool>(
    context: &'a mut dyn Context,
    this: Option<Shared<Object>>,
    args: Vec<Value>,
) -> LocalFuture<'a, NativeResult> {
    Box::pin(async move {
        connection::connect(
            context,
            connection::handle(this.as_ref())?,
            &args,
            if REAL {
                "mysqli::real_connect"
            } else {
                "mysqli::connect"
            },
        )
        .await
    })
}

pub fn client_info(_: &mut dyn Context, _: Option<&Shared<Object>>, _: &[Value]) -> NativeResult {
    Ok(Value::from(properties::CLIENT_INFO))
}

pub fn thread_safe(_: &mut dyn Context, _: Option<&Shared<Object>>, _: &[Value]) -> NativeResult {
    Ok(Value::Bool(true))
}

pub fn thread_safe_function(context: &mut dyn Context, args: &[Value]) -> NativeResult {
    thread_safe(context, None, args)
}

pub fn connect_function(
    context: &mut dyn Context,
    args: Vec<Value>,
) -> LocalFuture<'_, NativeResult> {
    Box::pin(async move {
        connection::connect(
            context,
            connection::handle(args::object(&args, 0))?,
            args.get(1..).unwrap_or_default(),
            "mysqli_real_connect",
        )
        .await
    })
}

pub fn initialize(
    _: &mut dyn Context,
    object: Option<&Shared<Object>>,
    _: &[Value],
) -> NativeResult {
    connection::handle(object)?;
    Ok(Value::Null)
}

pub const OPTION: usize = 0;
pub const SSL_SET: usize = 1;
pub const CLOSE: usize = 2;
pub const CHARSET: usize = 3;
pub const ESCAPE: usize = 4;

pub fn local_method<const OP: usize>(
    c: &mut dyn Context,
    o: Option<&Shared<Object>>,
    a: &[Value],
) -> NativeResult {
    let handle = connection::handle(o)?;
    match OP {
        OPTION => commands::set_option(c, handle, a),
        SSL_SET => {
            options::ssl_set(&mut handle.borrow_mut().options.mysql, a);
            Ok(Value::Bool(true))
        }
        CLOSE => {
            handle.borrow_mut().close()?;
            Ok(Value::Bool(true))
        }
        CHARSET => {
            let state = handle.borrow();
            state.ensure_open()?;
            Ok(Value::from(state.charset.clone().unwrap_or_default()))
        }
        _ => escape::escape(handle, args::bytes(a, 0)),
    }
}

pub fn local_function<const OP: usize>(c: &mut dyn Context, a: &[Value]) -> NativeResult {
    local_method::<OP>(c, args::object(a, 0), a.get(1..).unwrap_or_default())
}

pub fn pending_method<const OP: usize>(
    _c: &mut dyn Context,
    o: Option<&Shared<Object>>,
    _: &[Value],
) -> NativeResult {
    query::more_results(connection::handle(o)?)
}

pub fn pending_function<const OP: usize>(c: &mut dyn Context, a: &[Value]) -> NativeResult {
    pending_method::<OP>(c, args::object(a, 0), a.get(1..).unwrap_or_default())
}

pub fn pending_async<'a, const OP: usize>(
    c: &'a mut dyn Context,
    o: Option<Shared<Object>>,
    a: Vec<Value>,
) -> LocalFuture<'a, NativeResult> {
    Box::pin(async move {
        let (o, _) = target(o.as_ref(), &a);
        query::result_operation::<OP>(c, connection::handle(o)?).await
    })
}

pub fn pending_async_proc<const OP: usize>(
    c: &mut dyn Context,
    a: Vec<Value>,
) -> LocalFuture<'_, NativeResult> {
    pending_async::<OP>(c, None, a)
}

pub fn query_call<const OP: usize, const METHOD: bool>(
    c: &mut dyn Context,
    o: Option<Shared<Object>>,
    a: Vec<Value>,
) -> LocalFuture<'_, NativeResult> {
    Box::pin(async move {
        let (o, a) = target(o.as_ref(), &a);
        let name = match (OP, METHOD) {
            (query::QUERY, true) => "mysqli::query",
            (query::QUERY, false) => "mysqli_query",
            (query::REAL_QUERY, true) => "mysqli::real_query",
            (query::REAL_QUERY, false) => "mysqli_real_query",
            (query::MULTI_QUERY, true) => "mysqli::multi_query",
            (query::MULTI_QUERY, false) => "mysqli_multi_query",
            (query::NEXT, true) => "mysqli::next_result",
            _ => "mysqli_next_result",
        };
        query::execute::<OP>(c, connection::handle(o)?, a, name).await
    })
}

pub fn query_proc<const OP: usize>(
    c: &mut dyn Context,
    a: Vec<Value>,
) -> LocalFuture<'_, NativeResult> {
    query_call::<OP, false>(c, None, a)
}

pub fn command_call<const OP: usize, const METHOD: bool>(
    c: &mut dyn Context,
    o: Option<Shared<Object>>,
    a: Vec<Value>,
) -> LocalFuture<'_, NativeResult> {
    Box::pin(async move {
        let (o, a) = target(o.as_ref(), &a);
        let suffix = [
            "select_db",
            "set_charset",
            "autocommit",
            "ping",
            "stat",
            "kill",
            "change_user",
            "begin_transaction",
            "commit",
            "rollback",
            "savepoint",
            "release_savepoint",
            "get_warnings",
            "get_charset",
        ]
        .get(OP)
        .copied()
        .unwrap_or_default();
        let name = format!("{}{suffix}", if METHOD { "mysqli::" } else { "mysqli_" });
        commands::execute::<OP>(c, connection::handle(o)?, a, &name).await
    })
}

pub fn command_proc<const OP: usize>(
    c: &mut dyn Context,
    a: Vec<Value>,
) -> LocalFuture<'_, NativeResult> {
    command_call::<OP, false>(c, None, a)
}

pub(super) fn target<'a>(
    object: Option<&'a Shared<Object>>,
    arguments: &'a [Value],
) -> (Option<&'a Shared<Object>>, &'a [Value]) {
    if object.is_some() {
        (object, arguments)
    } else {
        (
            args::object(arguments, 0),
            arguments.get(1..).unwrap_or_default(),
        )
    }
}

pub fn property<const OP: usize>(c: &mut dyn Context, a: &[Value]) -> NativeResult {
    let name = [
        "affected_rows",
        "insert_id",
        "errno",
        "error",
        "error_list",
        "sqlstate",
        "field_count",
        "info",
        "server_info",
        "server_version",
        "client_info",
        "client_version",
        "host_info",
        "protocol_version",
        "warning_count",
        "connect_errno",
        "connect_error",
        "thread_id",
    ]
    .get(OP)
    .copied()
    .unwrap_or_default();
    match name {
        "client_info" => Ok(Value::from(properties::CLIENT_INFO)),
        "client_version" => Ok(Value::Int(properties::CLIENT_VERSION)),
        "connect_errno" => errors::connect_errno(c, a),
        "connect_error" => errors::connect_error(c, a),
        _ => {
            let object =
                args::object(a, 0).ok_or_else(|| NativeError::error("mysqli object is missing"))?;
            properties::get(c, object, name)
        }
    }
}

pub fn server_info(c: &mut dyn Context, o: Option<&Shared<Object>>, _: &[Value]) -> NativeResult {
    properties::get(
        c,
        o.ok_or_else(|| NativeError::error("mysqli object is missing"))?,
        "server_info",
    )
}

pub fn result_method<const OP: usize>(
    c: &mut dyn Context,
    o: Option<&Shared<Object>>,
    a: &[Value],
) -> NativeResult {
    result_dispatch::<OP>(c, o, a, true)
}

pub fn result_proc<const OP: usize>(c: &mut dyn Context, a: &[Value]) -> NativeResult {
    result_dispatch::<OP>(c, args::object(a, 0), a.get(1..).unwrap_or_default(), false)
}

fn result_dispatch<const OP: usize>(
    c: &mut dyn Context,
    o: Option<&Shared<Object>>,
    a: &[Value],
    method: bool,
) -> NativeResult {
    let object = o.ok_or_else(|| NativeError::error("mysqli_result object is missing"))?;
    let call = result_name::<OP>(method);
    result::execute::<OP>(c, object, a, call)
}

pub fn result_async<'a, const OP: usize>(
    c: &'a mut dyn Context,
    o: Option<Shared<Object>>,
    a: Vec<Value>,
) -> LocalFuture<'a, NativeResult> {
    Box::pin(async move {
        let call = result_name::<OP>(o.is_some());
        let (o, a) = target(o.as_ref(), &a);
        let object = o.ok_or_else(|| NativeError::error("mysqli_result object is missing"))?;
        result::stream::execute::<OP>(c, object, a, call).await
    })
}

/// The same for a result whose rows are all in memory.
pub fn result_now<const OP: usize>(
    c: &mut dyn Context,
    object: &Shared<Object>,
    a: &[Value],
) -> Option<NativeResult> {
    result::is_received(object).then(|| result::execute::<OP>(c, object, a, METHODS[OP]))
}

/// [`result::execute_quietly`] for a function, `mysqli_fetch_assoc($result)`.
pub fn result_quietly<const OP: usize>(
    _: &mut dyn MethodEnv,
    arguments: &[Option<Value>],
) -> Option<Value> {
    let (Some(Value::Object(object)), arguments) = arguments.split_first()? else {
        return None;
    };
    result::execute_quietly::<OP>(object, arguments)
}

/// [`result_now`] for a function, `mysqli_fetch_assoc($result)`.
pub fn select_result_proc<const OP: usize>(arguments: &[Option<Value>]) -> Option<SyncFn> {
    match arguments {
        [Some(Value::Object(object)), ..] if result::is_received(object) => Some(result_proc::<OP>),
        _ => None,
    }
}

pub fn result_async_proc<const OP: usize>(
    c: &mut dyn Context,
    a: Vec<Value>,
) -> LocalFuture<'_, NativeResult> {
    result_async::<OP>(c, None, a)
}

const METHODS: [&str; 15] = [
    "mysqli_result::free_result",
    "mysqli_result::fetch_row",
    "mysqli_result::fetch_assoc",
    "mysqli_result::fetch_array",
    "mysqli_result::fetch_all",
    "mysqli_result::fetch_column",
    "mysqli_result::data_seek",
    "mysqli_result::field_seek",
    "mysqli_result::field_tell",
    "mysqli_result::fetch_field",
    "mysqli_result::fetch_field_direct",
    "mysqli_result::fetch_fields",
    "mysqli_result::num_fields",
    "mysqli_result::num_rows",
    "mysqli_result::fetch_lengths",
];

const FUNCTIONS: [&str; 15] = [
    "mysqli_free_result",
    "mysqli_fetch_row",
    "mysqli_fetch_assoc",
    "mysqli_fetch_array",
    "mysqli_fetch_all",
    "mysqli_fetch_column",
    "mysqli_data_seek",
    "mysqli_field_seek",
    "mysqli_field_tell",
    "mysqli_fetch_field",
    "mysqli_fetch_field_direct",
    "mysqli_fetch_fields",
    "mysqli_num_fields",
    "mysqli_num_rows",
    "mysqli_fetch_lengths",
];

const fn result_name<const OP: usize>(method: bool) -> &'static str {
    if method { METHODS[OP] } else { FUNCTIONS[OP] }
}

pub fn fetch_object<'a>(
    c: &'a mut dyn Context,
    o: Option<Shared<Object>>,
    a: Vec<Value>,
) -> LocalFuture<'a, NativeResult> {
    Box::pin(async move {
        let call = if o.is_some() {
            "mysqli_result::fetch_object"
        } else {
            "mysqli_fetch_object"
        };
        let (o, a) = target(o.as_ref(), &a);
        let object = o.ok_or_else(|| NativeError::error("mysqli_result object is missing"))?;
        result::fetch_object(c, object, a, call).await
    })
}

/// `$result->fetch_object()`: no class to load and no constructor to call.
pub fn fetch_object_now(
    c: &mut dyn Context,
    object: &Shared<Object>,
    a: &[Value],
) -> Option<NativeResult> {
    (a.is_empty() && result::is_received(object))
        .then(|| result::fetch_plain_object(c, object, "mysqli_result::fetch_object"))
}

/// The same inside the interpreter loop.
pub fn fetch_object_quietly(
    env: &mut dyn MethodEnv,
    object: Option<&Shared<Object>>,
    _: &str,
    arguments: &[Option<Value>],
) -> Option<Value> {
    match arguments {
        [] => result::fetch_plain_object_quietly(env, object?),
        _ => None,
    }
}

/// `mysqli_fetch_object($result)` inside the interpreter loop.
pub fn fetch_object_proc_quietly(
    env: &mut dyn MethodEnv,
    arguments: &[Option<Value>],
) -> Option<Value> {
    match arguments {
        [Some(Value::Object(object))] => result::fetch_plain_object_quietly(env, object),
        _ => None,
    }
}

/// `mysqli_fetch_object($result)`, the same.
pub fn select_fetch_object(arguments: &[Option<Value>]) -> Option<SyncFn> {
    match arguments {
        [Some(Value::Object(object))] if result::is_received(object) => Some(|c, a| {
            let object = args::object(a, 0)
                .ok_or_else(|| NativeError::error("mysqli_result object is missing"))?;
            result::fetch_plain_object(c, object, "mysqli_fetch_object")
        }),
        _ => None,
    }
}

pub fn fetch_object_proc(c: &mut dyn Context, a: Vec<Value>) -> LocalFuture<'_, NativeResult> {
    fetch_object(c, None, a)
}
