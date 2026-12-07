//! Strings and keys: the PHP signatures, built in `crate::commands::strings`.

use phera_extension_api::{MethodEntry, Param, ParamType};

use crate::arguments;

/// `$redis->append(string $key, mixed $value)`
pub const APPEND: MethodEntry = MethodEntry::public_async(
    "append",
    &[
        Param::new("key", ParamType::String),
        Param::new("value", ParamType::Mixed),
    ],
    command!(Strings, "append", "APPEND"),
);

/// `$redis->bitcount(string $key, int $start = 0, int $end = -1, bool $bybit = false)`
pub const BITCOUNT: MethodEntry = MethodEntry::public_async(
    "bitcount",
    &[
        Param::new("key", ParamType::String),
        Param::new("start", ParamType::Int).optional(),
        Param::new("end", ParamType::Int).optional(),
        Param::new("bybit", ParamType::Bool).optional(),
    ],
    command!(Strings, "bitcount", "BITCOUNT"),
);

/// `$redis->bitop(string $operation, string $deskey, string $srckey, string ...$other_keys)`
pub const BITOP: MethodEntry = MethodEntry::public_async(
    "bitop",
    &[
        Param::new("operation", ParamType::String),
        Param::new("deskey", ParamType::String),
        Param::new("srckey", ParamType::String),
        Param::new("other_keys", ParamType::String)
            .optional()
            .variadic(),
    ],
    command!(Strings, "bitop", "BITOP"),
)
.with_preparation(|_, _, a| arguments::bitop(a));

/// `$redis->bitpos(string $key, bool $bit, int $start = 0, int $end = -1, bool $bybit = false)`
pub const BITPOS: MethodEntry = MethodEntry::public_async(
    "bitpos",
    &[
        Param::new("key", ParamType::String),
        Param::new("bit", ParamType::Bool),
        Param::new("start", ParamType::Int).optional(),
        Param::new("end", ParamType::Int).optional(),
        Param::new("bybit", ParamType::Bool).optional(),
    ],
    command!(Strings, "bitpos", "BITPOS"),
);

/// `$redis->copy(string $src, string $dst, ?array $options = null)`
pub const COPY: MethodEntry = MethodEntry::public_async(
    "copy",
    &[
        Param::new("src", ParamType::String),
        Param::new("dst", ParamType::String),
        Param::new("options", ParamType::Array)
            .nullable()
            .optional(),
    ],
    command!(Strings, "copy", "COPY"),
);

/// `$redis->decr(string $key, int $by = 1)`
pub const DECR: MethodEntry = MethodEntry::public_async(
    "decr",
    &[
        Param::new("key", ParamType::String),
        Param::new("by", ParamType::Int).optional(),
    ],
    command!(Increment, "decr", "DECRBY"),
)
.with_ready(ready_command!(Increment, "decr", "DECRBY"));

/// `$redis->decrBy(string $key, int $value)`
pub const DECR_BY: MethodEntry = MethodEntry::public_async(
    "decrBy",
    &[
        Param::new("key", ParamType::String),
        Param::new("value", ParamType::Int),
    ],
    command!(Strings, "decrby", "DECRBY"),
);

/// `$redis->del(array|string $key, string ...$other_keys)`
pub const DEL: MethodEntry = MethodEntry::public_async(
    "del",
    &[
        Param::new("key", ParamType::ArrayOrString),
        Param::new("other_keys", ParamType::String)
            .optional()
            .variadic(),
    ],
    command!(Strings, "del", "DEL"),
)
.with_preparation(|c, _, a| arguments::key_list("Redis::del", DEL_KEYS, c, a));
/// How phpredis parses `del()`: any value is a key.
const DEL_KEYS: &[Param] = &[
    Param::new("key", ParamType::Mixed),
    Param::new("other_keys", ParamType::Mixed).variadic(),
];

/// `$redis->delifeq(string $key, mixed $value)`
pub const DELIFEQ: MethodEntry = MethodEntry::public_async(
    "delifeq",
    &[
        Param::new("key", ParamType::String),
        Param::new("value", ParamType::Mixed),
    ],
    command!(Strings, "delifeq", "DELIFEQ"),
);

/// `$redis->delete(array|string $key, string ...$other_keys)`
pub const DELETE: MethodEntry = MethodEntry::public_async(
    "delete",
    &[
        Param::new("key", ParamType::ArrayOrString),
        Param::new("other_keys", ParamType::String)
            .optional()
            .variadic(),
    ],
    command!(Strings, "delete", "DEL"),
)
.with_preparation(|c, _, a| {
    arguments::deprecated("Redis::delete", c);
    arguments::key_list("Redis::delete", DELETE_KEYS, c, a)
});
/// How phpredis parses `delete()`: any value is a key.
const DELETE_KEYS: &[Param] = &[
    Param::new("key", ParamType::Mixed),
    Param::new("other_keys", ParamType::Mixed).variadic(),
];

/// `$redis->dump(string $key)`
pub const DUMP: MethodEntry = MethodEntry::public_async(
    "dump",
    &[Param::new("key", ParamType::String)],
    command!(Strings, "dump", "DUMP"),
);

/// `$redis->exists(mixed $key, mixed ...$other_keys)`
pub const EXISTS: MethodEntry = MethodEntry::public_async(
    "exists",
    &[
        Param::new("key", ParamType::Mixed),
        Param::new("other_keys", ParamType::Mixed)
            .optional()
            .variadic(),
    ],
    command!(Strings, "exists", "EXISTS"),
)
.with_preparation(|c, _, a| arguments::key_list("Redis::exists", EXISTS_KEYS, c, a));
/// How phpredis parses `exists()`: any value is a key.
const EXISTS_KEYS: &[Param] = &[
    Param::new("key", ParamType::Mixed),
    Param::new("other_keys", ParamType::Mixed).variadic(),
];

/// `$redis->expire(string $key, int $timeout, ?string $mode = null)`
pub const EXPIRE: MethodEntry = MethodEntry::public_async(
    "expire",
    &[
        Param::new("key", ParamType::String),
        Param::new("timeout", ParamType::Int),
        Param::new("mode", ParamType::String).nullable().optional(),
    ],
    command!(Strings, "expire", "EXPIRE"),
);

/// `$redis->expireAt(string $key, int $timestamp, ?string $mode = null)`
pub const EXPIRE_AT: MethodEntry = MethodEntry::public_async(
    "expireAt",
    &[
        Param::new("key", ParamType::String),
        Param::new("timestamp", ParamType::Int),
        Param::new("mode", ParamType::String).nullable().optional(),
    ],
    command!(Strings, "expireat", "EXPIREAT"),
);

/// `$redis->expiretime(string $key)`
pub const EXPIRETIME: MethodEntry = MethodEntry::public_async(
    "expiretime",
    &[Param::new("key", ParamType::String)],
    command!(Strings, "expiretime", "EXPIRETIME"),
);

/// `$redis->pexpiretime(string $key)`
pub const PEXPIRETIME: MethodEntry = MethodEntry::public_async(
    "pexpiretime",
    &[Param::new("key", ParamType::String)],
    command!(Strings, "pexpiretime", "PEXPIRETIME"),
);

/// `$redis->get(string $key)`
pub const GET: MethodEntry = MethodEntry::public_async(
    "get",
    &[Param::new("key", ParamType::String)],
    command!(Get, "get", "GET"),
)
.with_ready(ready_command!(Get, "get", "GET"));

/// `$redis->getWithMeta(string $key)`
pub const GET_WITH_META: MethodEntry = MethodEntry::public_async(
    "getWithMeta",
    &[Param::new("key", ParamType::String)],
    command!(Strings, "getwithmeta", "GET"),
);

/// `$redis->getBit(string $key, int $idx)`
pub const GET_BIT: MethodEntry = MethodEntry::public_async(
    "getBit",
    &[
        Param::new("key", ParamType::String),
        Param::new("idx", ParamType::Int),
    ],
    command!(Strings, "getbit", "GETBIT"),
);

/// `$redis->getEx(string $key, array $options = [])`
pub const GET_EX: MethodEntry = MethodEntry::public_async(
    "getEx",
    &[
        Param::new("key", ParamType::String),
        Param::new("options", ParamType::Array).optional(),
    ],
    command!(Strings, "getex", "GETEX"),
);

/// `$redis->getDel(string $key)`
pub const GET_DEL: MethodEntry = MethodEntry::public_async(
    "getDel",
    &[Param::new("key", ParamType::String)],
    command!(Strings, "getdel", "GETDEL"),
);

/// `$redis->getRange(string $key, int $start, int $end)`
pub const GET_RANGE: MethodEntry = MethodEntry::public_async(
    "getRange",
    &[
        Param::new("key", ParamType::String),
        Param::new("start", ParamType::Int),
        Param::new("end", ParamType::Int),
    ],
    command!(Strings, "getrange", "GETRANGE"),
);

/// `$redis->lcs(string $key1, string $key2, ?array $options = null)`
pub const LCS: MethodEntry = MethodEntry::public_async(
    "lcs",
    &[
        Param::new("key1", ParamType::String),
        Param::new("key2", ParamType::String),
        Param::new("options", ParamType::Array)
            .nullable()
            .optional(),
    ],
    command!(Strings, "lcs", "LCS"),
);

/// `$redis->getset(string $key, mixed $value)`
pub const GETSET: MethodEntry = MethodEntry::public_async(
    "getset",
    &[
        Param::new("key", ParamType::String),
        Param::new("value", ParamType::Mixed),
    ],
    command!(Strings, "getset", "GETSET"),
);

/// `$redis->incr(string $key, int $by = 1)`
pub const INCR: MethodEntry = MethodEntry::public_async(
    "incr",
    &[
        Param::new("key", ParamType::String),
        Param::new("by", ParamType::Int).optional(),
    ],
    command!(Increment, "incr", "INCRBY"),
)
.with_ready(ready_command!(Increment, "incr", "INCRBY"));

/// `$redis->incrBy(string $key, int $value)`
pub const INCR_BY: MethodEntry = MethodEntry::public_async(
    "incrBy",
    &[
        Param::new("key", ParamType::String),
        Param::new("value", ParamType::Int),
    ],
    command!(Strings, "incrby", "INCRBY"),
);

/// `$redis->incrByFloat(string $key, float $value)`
pub const INCR_BY_FLOAT: MethodEntry = MethodEntry::public_async(
    "incrByFloat",
    &[
        Param::new("key", ParamType::String),
        Param::new("value", ParamType::Float),
    ],
    command!(Strings, "incrbyfloat", "INCRBYFLOAT"),
);

/// `$redis->keys(string $pattern)`
pub const KEYS: MethodEntry = MethodEntry::public_async(
    "keys",
    &[Param::new("pattern", ParamType::String)],
    command!(Strings, "keys", "KEYS"),
);

/// `$redis->mget(array $keys)`
pub const MGET: MethodEntry = MethodEntry::public_async(
    "mget",
    &[Param::new("keys", ParamType::Array)],
    command!(Mget, "mget", "MGET"),
)
.with_ready(ready_command!(Mget, "mget", "MGET"));

/// `$redis->mset(array $key_values)`
pub const MSET: MethodEntry = MethodEntry::public_async(
    "mset",
    &[Param::new("key_values", ParamType::Array)],
    command!(Strings, "mset", "MSET"),
);

/// `$redis->msetnx(array $key_values)`
pub const MSETNX: MethodEntry = MethodEntry::public_async(
    "msetnx",
    &[Param::new("key_values", ParamType::Array)],
    command!(Strings, "msetnx", "MSETNX"),
);

/// `$redis->persist(string $key)`
pub const PERSIST: MethodEntry = MethodEntry::public_async(
    "persist",
    &[Param::new("key", ParamType::String)],
    command!(Strings, "persist", "PERSIST"),
);

/// `$redis->pexpire(string $key, int $timeout, ?string $mode = null)`
pub const PEXPIRE: MethodEntry = MethodEntry::public_async(
    "pexpire",
    &[
        Param::new("key", ParamType::String),
        Param::new("timeout", ParamType::Int),
        Param::new("mode", ParamType::String).nullable().optional(),
    ],
    command!(Strings, "pexpire", "PEXPIRE"),
);

/// `$redis->pexpireAt(string $key, int $timestamp, ?string $mode = null)`
pub const PEXPIRE_AT: MethodEntry = MethodEntry::public_async(
    "pexpireAt",
    &[
        Param::new("key", ParamType::String),
        Param::new("timestamp", ParamType::Int),
        Param::new("mode", ParamType::String).nullable().optional(),
    ],
    command!(Strings, "pexpireat", "PEXPIREAT"),
);

/// `$redis->psetex(string $key, int $expire, mixed $value)`
pub const PSETEX: MethodEntry = MethodEntry::public_async(
    "psetex",
    &[
        Param::new("key", ParamType::String),
        Param::new("expire", ParamType::Int),
        Param::new("value", ParamType::Mixed),
    ],
    command!(Strings, "psetex", "PSETEX"),
);

/// `$redis->pttl(string $key)`
pub const PTTL: MethodEntry = MethodEntry::public_async(
    "pttl",
    &[Param::new("key", ParamType::String)],
    command!(Strings, "pttl", "PTTL"),
);

/// `$redis->randomKey()`
pub const RANDOM_KEY: MethodEntry = MethodEntry::public_async(
    "randomKey",
    &[],
    command!(Strings, "randomkey", "RANDOMKEY"),
);

/// `$redis->rename(string $old_name, string $new_name)`
pub const RENAME: MethodEntry = MethodEntry::public_async(
    "rename",
    &[
        Param::new("old_name", ParamType::String),
        Param::new("new_name", ParamType::String),
    ],
    command!(Strings, "rename", "RENAME"),
);

/// `$redis->renameNx(string $key_src, string $key_dst)`
pub const RENAME_NX: MethodEntry = MethodEntry::public_async(
    "renameNx",
    &[
        Param::new("key_src", ParamType::String),
        Param::new("key_dst", ParamType::String),
    ],
    command!(Strings, "renamenx", "RENAMENX"),
);

/// `$redis->restore(string $key, int $ttl, string $value, ?array $options = null)`
pub const RESTORE: MethodEntry = MethodEntry::public_async(
    "restore",
    &[
        Param::new("key", ParamType::String),
        Param::new("ttl", ParamType::Int),
        Param::new("value", ParamType::String),
        Param::new("options", ParamType::Array)
            .nullable()
            .optional(),
    ],
    command!(Strings, "restore", "RESTORE"),
);

/// `$redis->set(string $key, mixed $value, mixed $options = null)`
pub const SET: MethodEntry = MethodEntry::public_async(
    "set",
    &[
        Param::new("key", ParamType::String),
        Param::new("value", ParamType::Mixed),
        Param::new("options", ParamType::Mixed).optional(),
    ],
    command!(Set, "set", "SET"),
)
.with_ready(ready_command!(Set, "set", "SET"));

/// `$redis->setBit(string $key, int $idx, bool $value)`
pub const SET_BIT: MethodEntry = MethodEntry::public_async(
    "setBit",
    &[
        Param::new("key", ParamType::String),
        Param::new("idx", ParamType::Int),
        Param::new("value", ParamType::Bool),
    ],
    command!(Strings, "setbit", "SETBIT"),
);

/// `$redis->setRange(string $key, int $index, string $value)`
pub const SET_RANGE: MethodEntry = MethodEntry::public_async(
    "setRange",
    &[
        Param::new("key", ParamType::String),
        Param::new("index", ParamType::Int),
        Param::new("value", ParamType::String),
    ],
    command!(Strings, "setrange", "SETRANGE"),
);

/// `$redis->setex(string $key, int $expire, mixed $value)`
pub const SETEX: MethodEntry = MethodEntry::public_async(
    "setex",
    &[
        Param::new("key", ParamType::String),
        Param::new("expire", ParamType::Int),
        Param::new("value", ParamType::Mixed),
    ],
    command!(Strings, "setex", "SETEX"),
);

/// `$redis->setnx(string $key, mixed $value)`
pub const SETNX: MethodEntry = MethodEntry::public_async(
    "setnx",
    &[
        Param::new("key", ParamType::String),
        Param::new("value", ParamType::Mixed),
    ],
    command!(Strings, "setnx", "SETNX"),
);

/// `$redis->touch(array|string $key_or_array, string ...$more_keys)`
pub const TOUCH: MethodEntry = MethodEntry::public_async(
    "touch",
    &[
        Param::new("key_or_array", ParamType::ArrayOrString),
        Param::new("more_keys", ParamType::String)
            .optional()
            .variadic(),
    ],
    command!(Strings, "touch", "TOUCH"),
)
.with_preparation(|c, _, a| arguments::key_list("Redis::touch", TOUCH_KEYS, c, a));
/// How phpredis parses `touch()`: any value is a key.
const TOUCH_KEYS: &[Param] = &[
    Param::new("key_or_array", ParamType::Mixed),
    Param::new("more_keys", ParamType::Mixed).variadic(),
];

/// `$redis->strlen(string $key)`
pub const STRLEN: MethodEntry = MethodEntry::public_async(
    "strlen",
    &[Param::new("key", ParamType::String)],
    command!(Strings, "strlen", "STRLEN"),
);

/// `$redis->ttl(string $key)`
pub const TTL: MethodEntry = MethodEntry::public_async(
    "ttl",
    &[Param::new("key", ParamType::String)],
    command!(Strings, "ttl", "TTL"),
);

/// `$redis->type(string $key)`
pub const TYPE: MethodEntry = MethodEntry::public_async(
    "type",
    &[Param::new("key", ParamType::String)],
    command!(Strings, "type", "TYPE"),
);

/// `$redis->unlink(array|string $key, string ...$other_keys)`
pub const UNLINK: MethodEntry = MethodEntry::public_async(
    "unlink",
    &[
        Param::new("key", ParamType::ArrayOrString),
        Param::new("other_keys", ParamType::String)
            .optional()
            .variadic(),
    ],
    command!(Strings, "unlink", "UNLINK"),
)
.with_preparation(|c, _, a| arguments::key_list("Redis::unlink", UNLINK_KEYS, c, a));
/// How phpredis parses `unlink()`: any value is a key.
const UNLINK_KEYS: &[Param] = &[
    Param::new("key", ParamType::Mixed),
    Param::new("other_keys", ParamType::Mixed).variadic(),
];
