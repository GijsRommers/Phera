//! Lists: the PHP signatures, built in `crate::commands::collections`.

use phera_extension_api::{MethodEntry, Param, ParamType};

use crate::arguments;

/// `$redis->blPop(array|string $key_or_keys, string|int|float $timeout_or_key, mixed ...$extra_args)`
pub const BL_POP: MethodEntry = MethodEntry::public_async(
    "blPop",
    &[
        Param::new("key_or_keys", ParamType::ArrayOrString),
        Param::new("timeout_or_key", ParamType::StringOrNumber),
        Param::new("extra_args", ParamType::Mixed)
            .optional()
            .variadic(),
    ],
    command!(Collections, "blpop", "BLPOP"),
)
.with_preparation(|c, _, a| arguments::key_list("Redis::blPop", BL_POP_KEYS, c, a));
/// How phpredis parses `blPop()`: any value is a key.
const BL_POP_KEYS: &[Param] = &[
    Param::new("key_or_keys", ParamType::Mixed),
    Param::new("timeout_or_key", ParamType::Mixed),
    Param::new("extra_args", ParamType::Mixed).variadic(),
];

/// `$redis->brPop(array|string $key_or_keys, string|int|float $timeout_or_key, mixed ...$extra_args)`
pub const BR_POP: MethodEntry = MethodEntry::public_async(
    "brPop",
    &[
        Param::new("key_or_keys", ParamType::ArrayOrString),
        Param::new("timeout_or_key", ParamType::StringOrNumber),
        Param::new("extra_args", ParamType::Mixed)
            .optional()
            .variadic(),
    ],
    command!(Collections, "brpop", "BRPOP"),
)
.with_preparation(|c, _, a| arguments::key_list("Redis::brPop", BR_POP_KEYS, c, a));
/// How phpredis parses `brPop()`: any value is a key.
const BR_POP_KEYS: &[Param] = &[
    Param::new("key_or_keys", ParamType::Mixed),
    Param::new("timeout_or_key", ParamType::Mixed),
    Param::new("extra_args", ParamType::Mixed).variadic(),
];

/// `$redis->brpoplpush(string $src, string $dst, int|float $timeout)`
pub const BRPOPLPUSH: MethodEntry = MethodEntry::public_async(
    "brpoplpush",
    &[
        Param::new("src", ParamType::String),
        Param::new("dst", ParamType::String),
        Param::new("timeout", ParamType::Number),
    ],
    command!(Collections, "brpoplpush", "BRPOPLPUSH"),
);

/// `$redis->blmpop(float $timeout, array $keys, string $from, int $count = 1)`
pub const BLMPOP: MethodEntry = MethodEntry::public_async(
    "blmpop",
    &[
        Param::new("timeout", ParamType::Float),
        Param::new("keys", ParamType::Array),
        Param::new("from", ParamType::String),
        Param::new("count", ParamType::Int).optional(),
    ],
    command!(Collections, "blmpop", "BLMPOP"),
);

/// `$redis->lmpop(array $keys, string $from, int $count = 1)`
pub const LMPOP: MethodEntry = MethodEntry::public_async(
    "lmpop",
    &[
        Param::new("keys", ParamType::Array),
        Param::new("from", ParamType::String),
        Param::new("count", ParamType::Int).optional(),
    ],
    command!(Collections, "lmpop", "LMPOP"),
);

/// `$redis->expiremember(string $key, string $field, int $ttl, ?string $unit = null)`
pub const EXPIREMEMBER: MethodEntry = MethodEntry::public_async(
    "expiremember",
    &[
        Param::new("key", ParamType::String),
        Param::new("field", ParamType::String),
        Param::new("ttl", ParamType::Int),
        Param::new("unit", ParamType::String).nullable().optional(),
    ],
    command!(Collections, "expiremember", "EXPIREMEMBER"),
);

/// `$redis->expirememberat(string $key, string $field, int $timestamp)`
pub const EXPIREMEMBERAT: MethodEntry = MethodEntry::public_async(
    "expirememberat",
    &[
        Param::new("key", ParamType::String),
        Param::new("field", ParamType::String),
        Param::new("timestamp", ParamType::Int),
    ],
    command!(Collections, "expirememberat", "EXPIREMEMBERAT"),
);

/// `$redis->lInsert(string $key, string $pos, mixed $pivot, mixed $value)`
pub const L_INSERT: MethodEntry = MethodEntry::public_async(
    "lInsert",
    &[
        Param::new("key", ParamType::String),
        Param::new("pos", ParamType::String),
        Param::new("pivot", ParamType::Mixed),
        Param::new("value", ParamType::Mixed),
    ],
    command!(Collections, "linsert", "LINSERT"),
);

/// `$redis->lLen(string $key)`
pub const L_LEN: MethodEntry = MethodEntry::public_async(
    "lLen",
    &[Param::new("key", ParamType::String)],
    command!(Collections, "llen", "LLEN"),
);

/// `$redis->lMove(string $src, string $dst, string $wherefrom, string $whereto)`
pub const L_MOVE: MethodEntry = MethodEntry::public_async(
    "lMove",
    &[
        Param::new("src", ParamType::String),
        Param::new("dst", ParamType::String),
        Param::new("wherefrom", ParamType::String),
        Param::new("whereto", ParamType::String),
    ],
    command!(Collections, "lmove", "LMOVE"),
);

/// `$redis->blmove(string $src, string $dst, string $wherefrom, string $whereto, float $timeout)`
pub const BLMOVE: MethodEntry = MethodEntry::public_async(
    "blmove",
    &[
        Param::new("src", ParamType::String),
        Param::new("dst", ParamType::String),
        Param::new("wherefrom", ParamType::String),
        Param::new("whereto", ParamType::String),
        Param::new("timeout", ParamType::Float),
    ],
    command!(Collections, "blmove", "BLMOVE"),
);

/// `$redis->lPop(string $key, int $count = 0)`
pub const L_POP: MethodEntry = MethodEntry::public_async(
    "lPop",
    &[
        Param::new("key", ParamType::String),
        Param::new("count", ParamType::Int).optional(),
    ],
    command!(Collections, "lpop", "LPOP"),
)
.with_ready(ready_command!(Collections, "lpop", "LPOP"));

/// `$redis->lPos(string $key, mixed $value, ?array $options = null)`
pub const L_POS: MethodEntry = MethodEntry::public_async(
    "lPos",
    &[
        Param::new("key", ParamType::String),
        Param::new("value", ParamType::Mixed),
        Param::new("options", ParamType::Array)
            .nullable()
            .optional(),
    ],
    command!(Collections, "lpos", "LPOS"),
);

/// `$redis->lPush(string $key, mixed ...$elements)`
pub const L_PUSH: MethodEntry = MethodEntry::public_async(
    "lPush",
    &[
        Param::new("key", ParamType::String),
        Param::new("elements", ParamType::Mixed)
            .optional()
            .variadic(),
    ],
    command!(Collections, "lpush", "LPUSH"),
)
.with_preparation(|_, _, a| arguments::at_least("Redis::lPush", 2, a));

/// `$redis->rPush(string $key, mixed ...$elements)`
pub const R_PUSH: MethodEntry = MethodEntry::public_async(
    "rPush",
    &[
        Param::new("key", ParamType::String),
        Param::new("elements", ParamType::Mixed)
            .optional()
            .variadic(),
    ],
    command!(Collections, "rpush", "RPUSH"),
)
.with_preparation(|_, _, a| arguments::at_least("Redis::rPush", 2, a));

/// `$redis->lPushx(string $key, mixed $value)`
pub const L_PUSHX: MethodEntry = MethodEntry::public_async(
    "lPushx",
    &[
        Param::new("key", ParamType::String),
        Param::new("value", ParamType::Mixed),
    ],
    command!(Collections, "lpushx", "LPUSHX"),
);

/// `$redis->rPushx(string $key, mixed $value)`
pub const R_PUSHX: MethodEntry = MethodEntry::public_async(
    "rPushx",
    &[
        Param::new("key", ParamType::String),
        Param::new("value", ParamType::Mixed),
    ],
    command!(Collections, "rpushx", "RPUSHX"),
);

/// `$redis->lSet(string $key, int $index, mixed $value)`
pub const L_SET: MethodEntry = MethodEntry::public_async(
    "lSet",
    &[
        Param::new("key", ParamType::String),
        Param::new("index", ParamType::Int),
        Param::new("value", ParamType::Mixed),
    ],
    command!(Collections, "lset", "LSET"),
);

/// `$redis->lindex(string $key, int $index)`
pub const LINDEX: MethodEntry = MethodEntry::public_async(
    "lindex",
    &[
        Param::new("key", ParamType::String),
        Param::new("index", ParamType::Int),
    ],
    command!(Collections, "lindex", "LINDEX"),
);

/// `$redis->lrange(string $key, int $start, int $end)`
pub const LRANGE: MethodEntry = MethodEntry::public_async(
    "lrange",
    &[
        Param::new("key", ParamType::String),
        Param::new("start", ParamType::Int),
        Param::new("end", ParamType::Int),
    ],
    command!(Collections, "lrange", "LRANGE"),
);

/// `$redis->lrem(string $key, mixed $value, int $count = 0)`
pub const LREM: MethodEntry = MethodEntry::public_async(
    "lrem",
    &[
        Param::new("key", ParamType::String),
        Param::new("value", ParamType::Mixed),
        Param::new("count", ParamType::Int).optional(),
    ],
    command!(Collections, "lrem", "LREM"),
);

/// `$redis->ltrim(string $key, int $start, int $end)`
pub const LTRIM: MethodEntry = MethodEntry::public_async(
    "ltrim",
    &[
        Param::new("key", ParamType::String),
        Param::new("start", ParamType::Int),
        Param::new("end", ParamType::Int),
    ],
    command!(Collections, "ltrim", "LTRIM"),
);

/// `$redis->rPop(string $key, int $count = 0)`
pub const R_POP: MethodEntry = MethodEntry::public_async(
    "rPop",
    &[
        Param::new("key", ParamType::String),
        Param::new("count", ParamType::Int).optional(),
    ],
    command!(Collections, "rpop", "RPOP"),
)
.with_ready(ready_command!(Collections, "rpop", "RPOP"));

/// `$redis->rpoplpush(string $srckey, string $dstkey)`
pub const RPOPLPUSH: MethodEntry = MethodEntry::public_async(
    "rpoplpush",
    &[
        Param::new("srckey", ParamType::String),
        Param::new("dstkey", ParamType::String),
    ],
    command!(Collections, "rpoplpush", "RPOPLPUSH"),
);
