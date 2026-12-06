//! Connecting, options and local state: the PHP signatures, implemented in `crate::dispatch` and `crate::connection`.

use phera_extension_api::{MethodEntry, MethodPreparation, Param, ParamType};

use crate::arguments;
use crate::dispatch::{dispatch_control, dispatch_local};

/// `$redis->__construct(?array $options = null)`
pub const CONSTRUCT: MethodEntry = MethodEntry::public(
    "__construct",
    &[Param::new("options", ParamType::Array)
        .nullable()
        .optional()],
    |c, o, a| dispatch_local("__construct", c, o, a),
);

/// `$redis->__destruct()`
pub const DESTRUCT: MethodEntry = MethodEntry::public_async("__destruct", &[], |c, o, a| {
    dispatch_control("__destruct", c, o, a)
});

/// `$redis->_compress(string $value)`
pub const COMPRESS: MethodEntry = MethodEntry::public(
    "_compress",
    &[Param::new("value", ParamType::String)],
    |c, o, a| dispatch_local("_compress", c, o, a),
);

/// `$redis->_uncompress(string $value)`
pub const UNCOMPRESS: MethodEntry = MethodEntry::public(
    "_uncompress",
    &[Param::new("value", ParamType::String)],
    |c, o, a| dispatch_local("_uncompress", c, o, a),
);

/// `$redis->_prefix(string $key)`
pub const PREFIX: MethodEntry = MethodEntry::public(
    "_prefix",
    &[Param::new("key", ParamType::String)],
    |c, o, a| dispatch_local("_prefix", c, o, a),
);

/// `$redis->_serialize(mixed $value)`
pub const SERIALIZE: MethodEntry = MethodEntry::public_async(
    "_serialize",
    &[Param::new("value", ParamType::Mixed)],
    |c, o, a| dispatch_control("_serialize", c, o, a),
);

/// `$redis->_unserialize(string $value)`
pub const UNSERIALIZE: MethodEntry = MethodEntry::public_async(
    "_unserialize",
    &[Param::new("value", ParamType::String)],
    |c, o, a| dispatch_control("_unserialize", c, o, a),
);

/// `$redis->_pack(mixed $value)`
pub const PACK: MethodEntry = MethodEntry::public_async(
    "_pack",
    &[Param::new("value", ParamType::Mixed)],
    |c, o, a| dispatch_control("_pack", c, o, a),
);

/// `$redis->_unpack(string $value)`
pub const UNPACK: MethodEntry = MethodEntry::public_async(
    "_unpack",
    &[Param::new("value", ParamType::String)],
    |c, o, a| dispatch_control("_unpack", c, o, a),
);

/// `$redis->auth(mixed $credentials)`
pub const AUTH: MethodEntry = MethodEntry::public_async(
    "auth",
    &[Param::new("credentials", ParamType::Mixed)],
    |c, o, a| dispatch_control("auth", c, o, a),
);

/// `$redis->clearLastError()`
pub const CLEAR_LAST_ERROR: MethodEntry = MethodEntry::public("clearLastError", &[], |c, o, a| {
    dispatch_local("clearlasterror", c, o, a)
});

/// `$redis->close()`
pub const CLOSE: MethodEntry =
    MethodEntry::public("close", &[], |c, o, a| dispatch_local("close", c, o, a));

/// `$redis->connect(string $host, int $port = 6379, float $timeout = 0, ?string $persistent_id = null, int $retry_interval = 0, float $read_timeout = 0, ?array $context = null)`
pub const CONNECT: MethodEntry = MethodEntry::public_async(
    "connect",
    &[
        Param::new("host", ParamType::String),
        Param::new("port", ParamType::Int).optional(),
        Param::new("timeout", ParamType::Float).optional(),
        Param::new("persistent_id", ParamType::String)
            .nullable()
            .optional(),
        Param::new("retry_interval", ParamType::Int).optional(),
        Param::new("read_timeout", ParamType::Float).optional(),
        Param::new("context", ParamType::Array)
            .nullable()
            .optional(),
    ],
    |c, o, a| dispatch_control("connect", c, o, a),
);

/// `$redis->getAuth()`
pub const GET_AUTH: MethodEntry =
    MethodEntry::public("getAuth", &[], |c, o, a| dispatch_local("getauth", c, o, a));

/// `$redis->getDBNum()`
pub const GET_DBNUM: MethodEntry = MethodEntry::public_async("getDBNum", &[], |c, o, a| {
    dispatch_control("getdbnum", c, o, a)
});

/// `$redis->getHost()`
pub const GET_HOST: MethodEntry = MethodEntry::public_async("getHost", &[], |c, o, a| {
    dispatch_control("gethost", c, o, a)
});

/// `$redis->getLastError()`
pub const GET_LAST_ERROR: MethodEntry = MethodEntry::public("getLastError", &[], |c, o, a| {
    dispatch_local("getlasterror", c, o, a)
});

/// `$redis->getMode()`
pub const GET_MODE: MethodEntry =
    MethodEntry::public("getMode", &[], |c, o, a| dispatch_local("getmode", c, o, a));

/// `$redis->getOption(int $option)`
pub const GET_OPTION: MethodEntry = MethodEntry::public(
    "getOption",
    &[Param::new("option", ParamType::Int)],
    |c, o, a| dispatch_local("getoption", c, o, a),
);

/// `$redis->getPersistentID()`
pub const GET_PERSISTENT_ID: MethodEntry =
    MethodEntry::public_async("getPersistentID", &[], |c, o, a| {
        dispatch_control("getpersistentid", c, o, a)
    });

/// `$redis->getPort()`
pub const GET_PORT: MethodEntry = MethodEntry::public_async("getPort", &[], |c, o, a| {
    dispatch_control("getport", c, o, a)
});

/// `$redis->serverName()`
pub const SERVER_NAME: MethodEntry = MethodEntry::public_async("serverName", &[], |c, o, a| {
    dispatch_control("servername", c, o, a)
});

/// `$redis->serverVersion()`
pub const SERVER_VERSION: MethodEntry =
    MethodEntry::public_async("serverVersion", &[], |c, o, a| {
        dispatch_control("serverversion", c, o, a)
    });

/// `$redis->getReadTimeout()`
pub const GET_READ_TIMEOUT: MethodEntry = MethodEntry::public("getReadTimeout", &[], |c, o, a| {
    dispatch_local("getreadtimeout", c, o, a)
});

/// `$redis->getTimeout()`
pub const GET_TIMEOUT: MethodEntry = MethodEntry::public_async("getTimeout", &[], |c, o, a| {
    dispatch_control("gettimeout", c, o, a)
});

/// `$redis->isConnected()`
pub const IS_CONNECTED: MethodEntry = MethodEntry::public("isConnected", &[], |c, o, a| {
    dispatch_local("isconnected", c, o, a)
});

/// `$redis->open(string $host, int $port = 6379, float $timeout = 0, ?string $persistent_id = null, int $retry_interval = 0, float $read_timeout = 0, ?array $context = null)`
pub const OPEN: MethodEntry = MethodEntry::public_async(
    "open",
    &[
        Param::new("host", ParamType::String),
        Param::new("port", ParamType::Int).optional(),
        Param::new("timeout", ParamType::Float).optional(),
        Param::new("persistent_id", ParamType::String)
            .nullable()
            .optional(),
        Param::new("retry_interval", ParamType::Int).optional(),
        Param::new("read_timeout", ParamType::Float).optional(),
        Param::new("context", ParamType::Array)
            .nullable()
            .optional(),
    ],
    |c, o, a| dispatch_control("open", c, o, a),
)
.with_preparation(|c, _, _| {
    arguments::deprecated("Redis::open", c);
    Ok(MethodPreparation::Default)
});

/// `$redis->pconnect(string $host, int $port = 6379, float $timeout = 0, ?string $persistent_id = null, int $retry_interval = 0, float $read_timeout = 0, ?array $context = null)`
pub const PCONNECT: MethodEntry = MethodEntry::public_async(
    "pconnect",
    &[
        Param::new("host", ParamType::String),
        Param::new("port", ParamType::Int).optional(),
        Param::new("timeout", ParamType::Float).optional(),
        Param::new("persistent_id", ParamType::String)
            .nullable()
            .optional(),
        Param::new("retry_interval", ParamType::Int).optional(),
        Param::new("read_timeout", ParamType::Float).optional(),
        Param::new("context", ParamType::Array)
            .nullable()
            .optional(),
    ],
    |c, o, a| dispatch_control("pconnect", c, o, a),
);

/// `$redis->popen(string $host, int $port = 6379, float $timeout = 0, ?string $persistent_id = null, int $retry_interval = 0, float $read_timeout = 0, ?array $context = null)`
pub const POPEN: MethodEntry = MethodEntry::public_async(
    "popen",
    &[
        Param::new("host", ParamType::String),
        Param::new("port", ParamType::Int).optional(),
        Param::new("timeout", ParamType::Float).optional(),
        Param::new("persistent_id", ParamType::String)
            .nullable()
            .optional(),
        Param::new("retry_interval", ParamType::Int).optional(),
        Param::new("read_timeout", ParamType::Float).optional(),
        Param::new("context", ParamType::Array)
            .nullable()
            .optional(),
    ],
    |c, o, a| dispatch_control("popen", c, o, a),
)
.with_preparation(|c, _, _| {
    arguments::deprecated("Redis::popen", c);
    Ok(MethodPreparation::Default)
});

/// `$redis->select(int $db)`
pub const SELECT: MethodEntry =
    MethodEntry::public_async("select", &[Param::new("db", ParamType::Int)], |c, o, a| {
        dispatch_control("select", c, o, a)
    });

/// `$redis->setOption(int $option, mixed $value)`
pub const SET_OPTION: MethodEntry = MethodEntry::public(
    "setOption",
    &[
        Param::new("option", ParamType::Int),
        Param::new("value", ParamType::Mixed),
    ],
    |c, o, a| dispatch_local("setoption", c, o, a),
);
