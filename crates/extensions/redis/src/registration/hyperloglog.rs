//! HyperLogLog: the PHP signatures, built in `crate::commands::collections`.

use phera_extension_api::{MethodEntry, Param, ParamType};

use crate::arguments;

/// `$redis->pfadd(string $key, array $elements)`
pub const PFADD: MethodEntry = MethodEntry::public_async(
    "pfadd",
    &[
        Param::new("key", ParamType::String),
        Param::new("elements", ParamType::Array),
    ],
    command!(Collections, "pfadd", "PFADD"),
);

/// `$redis->pfcount(array|string $key_or_keys)`
pub const PFCOUNT: MethodEntry = MethodEntry::public_async(
    "pfcount",
    &[Param::new("key_or_keys", ParamType::ArrayOrString)],
    command!(Collections, "pfcount", "PFCOUNT"),
)
.with_preparation(|c, _, a| arguments::pfcount("Redis::pfcount", c, a));

/// `$redis->pfmerge(string $dst, array $srckeys)`
pub const PFMERGE: MethodEntry = MethodEntry::public_async(
    "pfmerge",
    &[
        Param::new("dst", ParamType::String),
        Param::new("srckeys", ParamType::Array),
    ],
    command!(Collections, "pfmerge", "PFMERGE"),
);
