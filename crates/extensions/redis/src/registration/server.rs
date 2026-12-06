//! Server, scripting and functions: the PHP signatures, built in `crate::commands::server`.

use phera_extension_api::{MethodEntry, Param, ParamType};

use crate::arguments;
use crate::dispatch::dispatch_control;

/// `$redis->acl(string $subcmd, string ...$args)`
pub const ACL: MethodEntry = MethodEntry::public_async(
    "acl",
    &[
        Param::new("subcmd", ParamType::String),
        Param::new("args", ParamType::String).optional().variadic(),
    ],
    command!(Server, "acl", "ACL"),
);

/// `$redis->bgSave()`
pub const BG_SAVE: MethodEntry =
    MethodEntry::public_async("bgSave", &[], command!(Server, "bgsave", "BGSAVE"));

/// `$redis->bgrewriteaof()`
pub const BGREWRITEAOF: MethodEntry = MethodEntry::public_async(
    "bgrewriteaof",
    &[],
    command!(Server, "bgrewriteaof", "BGREWRITEAOF"),
);

/// `$redis->waitaof(int $numlocal, int $numreplicas, int $timeout)`
pub const WAITAOF: MethodEntry = MethodEntry::public_async(
    "waitaof",
    &[
        Param::new("numlocal", ParamType::Int),
        Param::new("numreplicas", ParamType::Int),
        Param::new("timeout", ParamType::Int),
    ],
    command!(Server, "waitaof", "WAITAOF"),
);

/// `$redis->client(string $opt, mixed ...$args)`
pub const CLIENT: MethodEntry = MethodEntry::public_async(
    "client",
    &[
        Param::new("opt", ParamType::String),
        Param::new("args", ParamType::Mixed).optional().variadic(),
    ],
    command!(Server, "client", "CLIENT"),
);

/// `$redis->command(?string $opt = null, mixed ...$args)`
pub const COMMAND: MethodEntry = MethodEntry::public_async(
    "command",
    &[
        Param::new("opt", ParamType::String).nullable().optional(),
        Param::new("args", ParamType::Mixed).optional().variadic(),
    ],
    command!(Server, "command", "COMMAND"),
)
.with_preparation(|c, _, a| arguments::object_not_null("Redis::command", COMMAND_PARSED, c, a));
/// How phpredis parses `command()` when it is given an object.
const COMMAND_PARSED: &[Param] = &[
    Param::new("opt", ParamType::String).optional(),
    Param::new("args", ParamType::Mixed).variadic(),
];

/// `$redis->config(string $operation, array|string|null $key_or_settings = null, ?string $value = null)`
pub const CONFIG: MethodEntry = MethodEntry::public_async(
    "config",
    &[
        Param::new("operation", ParamType::String),
        Param::new("key_or_settings", ParamType::ArrayOrString)
            .nullable()
            .optional(),
        Param::new("value", ParamType::String).nullable().optional(),
    ],
    command!(Server, "config", "CONFIG"),
);

/// `$redis->dbSize()`
pub const DB_SIZE: MethodEntry =
    MethodEntry::public_async("dbSize", &[], command!(Server, "dbsize", "DBSIZE"));

/// `$redis->debug(string $key)`
pub const DEBUG: MethodEntry = MethodEntry::public_async(
    "debug",
    &[Param::new("key", ParamType::String)],
    command!(Server, "debug", "DEBUG"),
);

/// `$redis->echo(string $str)`
pub const ECHO: MethodEntry = MethodEntry::public_async(
    "echo",
    &[Param::new("str", ParamType::String)],
    command!(Server, "echo", "ECHO"),
);

/// `$redis->eval(string $script, array $args = [], int $num_keys = 0)`
pub const EVAL: MethodEntry = MethodEntry::public_async(
    "eval",
    &[
        Param::new("script", ParamType::String),
        Param::new("args", ParamType::Array).optional(),
        Param::new("num_keys", ParamType::Int).optional(),
    ],
    command!(Server, "eval", "EVAL"),
);

/// `$redis->eval_ro(string $script_sha, array $args = [], int $num_keys = 0)`
pub const EVAL_RO: MethodEntry = MethodEntry::public_async(
    "eval_ro",
    &[
        Param::new("script_sha", ParamType::String),
        Param::new("args", ParamType::Array).optional(),
        Param::new("num_keys", ParamType::Int).optional(),
    ],
    command!(Server, "eval_ro", "EVAL_RO"),
);

/// `$redis->evalsha(string $sha1, array $args = [], int $num_keys = 0)`
pub const EVALSHA: MethodEntry = MethodEntry::public_async(
    "evalsha",
    &[
        Param::new("sha1", ParamType::String),
        Param::new("args", ParamType::Array).optional(),
        Param::new("num_keys", ParamType::Int).optional(),
    ],
    command!(Server, "evalsha", "EVALSHA"),
);

/// `$redis->evalsha_ro(string $sha1, array $args = [], int $num_keys = 0)`
pub const EVALSHA_RO: MethodEntry = MethodEntry::public_async(
    "evalsha_ro",
    &[
        Param::new("sha1", ParamType::String),
        Param::new("args", ParamType::Array).optional(),
        Param::new("num_keys", ParamType::Int).optional(),
    ],
    command!(Server, "evalsha_ro", "EVALSHA_RO"),
);

/// `$redis->fcall(string $fn, array $keys = [], array $args = [])`
pub const FCALL: MethodEntry = MethodEntry::public_async(
    "fcall",
    &[
        Param::new("fn", ParamType::String),
        Param::new("keys", ParamType::Array).optional(),
        Param::new("args", ParamType::Array).optional(),
    ],
    command!(Server, "fcall", "FCALL"),
);

/// `$redis->fcall_ro(string $fn, array $keys = [], array $args = [])`
pub const FCALL_RO: MethodEntry = MethodEntry::public_async(
    "fcall_ro",
    &[
        Param::new("fn", ParamType::String),
        Param::new("keys", ParamType::Array).optional(),
        Param::new("args", ParamType::Array).optional(),
    ],
    command!(Server, "fcall_ro", "FCALL_RO"),
);

/// `$redis->flushAll(?bool $sync = null)`
pub const FLUSH_ALL: MethodEntry = MethodEntry::public_async(
    "flushAll",
    &[Param::new("sync", ParamType::Bool).nullable().optional()],
    command!(Server, "flushall", "FLUSHALL"),
);

/// `$redis->flushDB(?bool $sync = null)`
pub const FLUSH_DB: MethodEntry = MethodEntry::public_async(
    "flushDB",
    &[Param::new("sync", ParamType::Bool).nullable().optional()],
    command!(Server, "flushdb", "FLUSHDB"),
);

/// `$redis->function(string $operation, mixed ...$args)`
pub const FUNCTION: MethodEntry = MethodEntry::public_async(
    "function",
    &[
        Param::new("operation", ParamType::String),
        Param::new("args", ParamType::Mixed).optional().variadic(),
    ],
    command!(Server, "function", "FUNCTION"),
);

/// `$redis->info(string ...$sections)`
pub const INFO: MethodEntry = MethodEntry::public_async(
    "info",
    &[Param::new("sections", ParamType::String)
        .optional()
        .variadic()],
    command!(Server, "info", "INFO"),
);

/// `$redis->lastSave()`
pub const LAST_SAVE: MethodEntry =
    MethodEntry::public_async("lastSave", &[], command!(Server, "lastsave", "LASTSAVE"));

/// `$redis->move(string $key, int $index)`
pub const MOVE: MethodEntry = MethodEntry::public_async(
    "move",
    &[
        Param::new("key", ParamType::String),
        Param::new("index", ParamType::Int),
    ],
    command!(Server, "move", "MOVE"),
);

/// `$redis->object(string $subcommand, string $key)`
pub const OBJECT: MethodEntry = MethodEntry::public_async(
    "object",
    &[
        Param::new("subcommand", ParamType::String),
        Param::new("key", ParamType::String),
    ],
    command!(Server, "object", "OBJECT"),
);

/// `$redis->ping(?string $message = null)`
pub const PING: MethodEntry = MethodEntry::public_async(
    "ping",
    &[Param::new("message", ParamType::String)
        .nullable()
        .optional()],
    command!(Server, "ping", "PING"),
);

/// `$redis->rawcommand(string $command, mixed ...$args)`
pub const RAWCOMMAND: MethodEntry = MethodEntry::public_async(
    "rawcommand",
    &[
        Param::new("command", ParamType::String),
        Param::new("args", ParamType::Mixed).optional().variadic(),
    ],
    command!(Server, "rawcommand", ""),
)
.with_preparation(|c, _, a| arguments::raw_command("Redis::rawcommand", c, a));

/// `$redis->reset()`
pub const RESET: MethodEntry =
    MethodEntry::public_async("reset", &[], |c, o, a| dispatch_control("reset", c, o, a));

/// `$redis->role()`
pub const ROLE: MethodEntry =
    MethodEntry::public_async("role", &[], command!(Server, "role", "ROLE"));

/// `$redis->save()`
pub const SAVE: MethodEntry =
    MethodEntry::public_async("save", &[], command!(Server, "save", "SAVE"));

/// `$redis->script(string $command, mixed ...$args)`
pub const SCRIPT: MethodEntry = MethodEntry::public_async(
    "script",
    &[
        Param::new("command", ParamType::String),
        Param::new("args", ParamType::Mixed).optional().variadic(),
    ],
    command!(Server, "script", "SCRIPT"),
)
.with_preparation(|_, _, a| arguments::script(a));

/// `$redis->replicaof(?string $host = null, int $port = 6379)`
pub const REPLICAOF: MethodEntry = MethodEntry::public_async(
    "replicaof",
    &[
        Param::new("host", ParamType::String).nullable().optional(),
        Param::new("port", ParamType::Int).optional(),
    ],
    command!(Server, "replicaof", "REPLICAOF"),
)
.with_preparation(|c, _, a| arguments::object_not_null("Redis::replicaof", REPLICAOF_PARSED, c, a));
/// How phpredis parses `replicaof()` when it is given an object.
const REPLICAOF_PARSED: &[Param] = &[
    Param::new("host", ParamType::String).optional(),
    Param::new("port", ParamType::Int).optional(),
];

/// `$redis->slowlog(string $operation, int $length = 0)`
pub const SLOWLOG: MethodEntry = MethodEntry::public_async(
    "slowlog",
    &[
        Param::new("operation", ParamType::String),
        Param::new("length", ParamType::Int).optional(),
    ],
    command!(Server, "slowlog", "SLOWLOG"),
);

/// `$redis->swapdb(int $src, int $dst)`
pub const SWAPDB: MethodEntry = MethodEntry::public_async(
    "swapdb",
    &[
        Param::new("src", ParamType::Int),
        Param::new("dst", ParamType::Int),
    ],
    command!(Server, "swapdb", "SWAPDB"),
);

/// `$redis->time()`
pub const TIME: MethodEntry =
    MethodEntry::public_async("time", &[], command!(Server, "time", "TIME"));

/// `$redis->wait(int $numreplicas, int $timeout)`
pub const WAIT: MethodEntry = MethodEntry::public_async(
    "wait",
    &[
        Param::new("numreplicas", ParamType::Int),
        Param::new("timeout", ParamType::Int),
    ],
    command!(Server, "wait", "WAIT"),
);
