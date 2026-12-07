//! The `Redis` class, with the 287 methods of phpredis 6.3.0, and
//! `RedisException`. RedisCluster, RedisSentinel and RedisArray are not
//! registered.
//!
//! ```php
//! $redis = new Redis();
//! $redis->connect('127.0.0.1');
//! $redis->set('greeting', 'hello');
//! ```
//!
//! Each module here holds one family's signatures, as phpredis declares them,
//! with the code that implements them named in its first line.

macro_rules! command {
    ($family:ident, $name:literal, $verb:literal) => {
        |context, object, arguments| {
            crate::dispatch::dispatch_command(
                crate::commands::Command {
                    family: crate::commands::Family::$family,
                    name: $name,
                    verb: $verb,
                },
                context,
                object,
                arguments,
            )
        }
    };
}

macro_rules! ready_command {
    ($family:ident, $name:literal, $verb:literal) => {
        |context, receiver, arguments| {
            crate::dispatch::ready_pipeline_command(
                crate::commands::Command {
                    family: crate::commands::Family::$family,
                    name: $name,
                    verb: $verb,
                },
                context,
                receiver,
                arguments,
            )
        }
    };
}

mod connection;
mod constants;
mod geo;
mod hashes;
mod hyperloglog;
mod lists;
mod pubsub;
mod scan;
mod server;
mod sets;
mod sort;
mod sorted;
mod streams;
mod strings;
mod transactions;
mod unimplemented;

use phera_extension_api::{
    ClassEntry, ClassHooks, LocalFuture, MethodEntry, NativeResult, Registry,
};

use crate::connection::exception;

pub fn register(registry: &mut Registry) {
    registry.class(ClassEntry {
        parent: Some("RuntimeException"),
        ..ClassEntry::class("RedisException")
    });
    registry.class(ClassEntry {
        methods: METHODS,
        constants: constants::CONSTANTS,
        hooks: Some(&HOOKS),
        ..ClassEntry::class("Redis")
    });
}

const HOOKS: ClassHooks = ClassHooks {
    fork: Some(crate::connection::fork_session),
    ..ClassHooks::EMPTY
};

/// The body of a method that is declared, so that its signature errors match
/// phpredis, but not implemented.
fn unimplemented<'a>(name: &'static str) -> LocalFuture<'a, NativeResult> {
    Box::pin(async move {
        Err(exception(format!(
            "Redis::{} is not implemented yet",
            name.to_lowercase()
        )))
    })
}

/// In phpredis's order, which `get_class_methods()` shows.
const METHODS: &[MethodEntry] = &[
    connection::CONSTRUCT,
    connection::DESTRUCT,
    connection::COMPRESS,
    connection::UNCOMPRESS,
    connection::PREFIX,
    connection::SERIALIZE,
    connection::UNSERIALIZE,
    connection::PACK,
    connection::UNPACK,
    server::ACL,
    strings::APPEND,
    connection::AUTH,
    server::BG_SAVE,
    server::BGREWRITEAOF,
    server::WAITAOF,
    strings::BITCOUNT,
    strings::BITOP,
    strings::BITPOS,
    lists::BL_POP,
    lists::BR_POP,
    lists::BRPOPLPUSH,
    sorted::BZ_POP_MAX,
    sorted::BZ_POP_MIN,
    sorted::BZMPOP,
    sorted::ZMPOP,
    lists::BLMPOP,
    lists::LMPOP,
    connection::CLEAR_LAST_ERROR,
    server::CLIENT,
    connection::CLOSE,
    server::COMMAND,
    server::CONFIG,
    connection::CONNECT,
    strings::COPY,
    server::DB_SIZE,
    server::DEBUG,
    strings::DECR,
    strings::DECR_BY,
    strings::DEL,
    strings::DELIFEQ,
    strings::DELETE,
    transactions::DISCARD,
    strings::DUMP,
    server::ECHO,
    server::EVAL,
    server::EVAL_RO,
    server::EVALSHA,
    server::EVALSHA_RO,
    transactions::EXEC,
    strings::EXISTS,
    strings::EXPIRE,
    strings::EXPIRE_AT,
    unimplemented::FAILOVER,
    strings::EXPIRETIME,
    strings::PEXPIRETIME,
    server::FCALL,
    server::FCALL_RO,
    server::FLUSH_ALL,
    server::FLUSH_DB,
    server::FUNCTION,
    geo::GEOADD,
    geo::GEODIST,
    geo::GEOHASH,
    geo::GEOPOS,
    geo::GEORADIUS,
    geo::GEORADIUS_RO,
    geo::GEORADIUSBYMEMBER,
    geo::GEORADIUSBYMEMBER_RO,
    geo::GEOSEARCH,
    geo::GEOSEARCHSTORE,
    strings::GET,
    strings::GET_WITH_META,
    connection::GET_AUTH,
    strings::GET_BIT,
    strings::GET_EX,
    connection::GET_DBNUM,
    strings::GET_DEL,
    connection::GET_HOST,
    connection::GET_LAST_ERROR,
    connection::GET_MODE,
    connection::GET_OPTION,
    connection::GET_PERSISTENT_ID,
    connection::GET_PORT,
    connection::SERVER_NAME,
    connection::SERVER_VERSION,
    strings::GET_RANGE,
    strings::LCS,
    connection::GET_READ_TIMEOUT,
    strings::GETSET,
    connection::GET_TIMEOUT,
    unimplemented::GET_TRANSFERRED_BYTES,
    unimplemented::CLEAR_TRANSFERRED_BYTES,
    hashes::H_DEL,
    hashes::H_EXISTS,
    hashes::H_GET,
    hashes::H_GET_ALL,
    hashes::H_GET_WITH_META,
    hashes::H_INCR_BY,
    hashes::H_INCR_BY_FLOAT,
    hashes::H_KEYS,
    hashes::H_LEN,
    hashes::H_MGET,
    hashes::HGETEX,
    hashes::HSETEX,
    hashes::HGETDEL,
    hashes::H_MSET,
    hashes::H_RAND_FIELD,
    hashes::H_SET,
    hashes::H_SET_NX,
    hashes::H_STR_LEN,
    hashes::H_VALS,
    hashes::HEXPIRE,
    hashes::HPEXPIRE,
    hashes::HEXPIREAT,
    hashes::HPEXPIREAT,
    hashes::HTTL,
    hashes::HPTTL,
    hashes::HEXPIRETIME,
    hashes::HPEXPIRETIME,
    hashes::HPERSIST,
    scan::HSCAN,
    lists::EXPIREMEMBER,
    lists::EXPIREMEMBERAT,
    strings::INCR,
    strings::INCR_BY,
    strings::INCR_BY_FLOAT,
    server::INFO,
    connection::IS_CONNECTED,
    strings::KEYS,
    lists::L_INSERT,
    lists::L_LEN,
    lists::L_MOVE,
    lists::BLMOVE,
    lists::L_POP,
    lists::L_POS,
    lists::L_PUSH,
    lists::R_PUSH,
    lists::L_PUSHX,
    lists::R_PUSHX,
    lists::L_SET,
    server::LAST_SAVE,
    lists::LINDEX,
    lists::LRANGE,
    lists::LREM,
    lists::LTRIM,
    strings::MGET,
    unimplemented::MIGRATE,
    server::MOVE,
    strings::MSET,
    strings::MSETNX,
    transactions::MULTI,
    server::OBJECT,
    connection::OPEN,
    connection::PCONNECT,
    strings::PERSIST,
    strings::PEXPIRE,
    strings::PEXPIRE_AT,
    hyperloglog::PFADD,
    hyperloglog::PFCOUNT,
    hyperloglog::PFMERGE,
    server::PING,
    transactions::PIPELINE,
    connection::POPEN,
    strings::PSETEX,
    pubsub::PSUBSCRIBE,
    strings::PTTL,
    pubsub::PUBLISH,
    pubsub::PUBSUB,
    pubsub::PUNSUBSCRIBE,
    lists::R_POP,
    strings::RANDOM_KEY,
    server::RAWCOMMAND,
    strings::RENAME,
    strings::RENAME_NX,
    server::RESET,
    strings::RESTORE,
    server::ROLE,
    lists::RPOPLPUSH,
    sets::S_ADD,
    sets::S_ADD_ARRAY,
    sets::S_DIFF,
    sets::S_DIFF_STORE,
    sets::S_INTER,
    sets::SINTERCARD,
    sets::S_INTER_STORE,
    sets::S_MEMBERS,
    sets::S_MIS_MEMBER,
    sets::S_MOVE,
    sets::S_POP,
    sets::S_RAND_MEMBER,
    sets::S_UNION,
    sets::S_UNION_STORE,
    server::SAVE,
    scan::SCAN,
    sets::SCARD,
    server::SCRIPT,
    connection::SELECT,
    strings::SET,
    strings::SET_BIT,
    strings::SET_RANGE,
    connection::SET_OPTION,
    strings::SETEX,
    strings::SETNX,
    sets::SISMEMBER,
    server::REPLICAOF,
    strings::TOUCH,
    server::SLOWLOG,
    sort::SORT,
    sort::SORT_RO,
    sets::SREM,
    scan::SSCAN,
    pubsub::SSUBSCRIBE,
    strings::STRLEN,
    pubsub::SUBSCRIBE,
    pubsub::SUNSUBSCRIBE,
    server::SWAPDB,
    server::TIME,
    strings::TTL,
    strings::TYPE,
    strings::UNLINK,
    pubsub::UNSUBSCRIBE,
    transactions::UNWATCH,
    transactions::WATCH,
    server::WAIT,
    streams::XACK,
    streams::XADD,
    streams::XAUTOCLAIM,
    streams::XCLAIM,
    streams::XDEL,
    streams::XGROUP,
    streams::XINFO,
    streams::XLEN,
    streams::XPENDING,
    streams::XRANGE,
    streams::XREAD,
    streams::XREADGROUP,
    streams::XREVRANGE,
    unimplemented::VADD,
    unimplemented::VSIM,
    unimplemented::VCARD,
    unimplemented::VDIM,
    unimplemented::VINFO,
    unimplemented::VISMEMBER,
    unimplemented::VEMB,
    unimplemented::VRANDMEMBER,
    unimplemented::VRANGE,
    unimplemented::VREM,
    unimplemented::VSETATTR,
    unimplemented::VGETATTR,
    unimplemented::VLINKS,
    streams::XTRIM,
    sorted::Z_ADD,
    sorted::Z_CARD,
    sorted::Z_COUNT,
    sorted::Z_INCR_BY,
    sorted::Z_LEX_COUNT,
    sorted::Z_MSCORE,
    sorted::Z_POP_MAX,
    sorted::Z_POP_MIN,
    sorted::Z_RANGE,
    sorted::Z_RANGE_BY_LEX,
    sorted::Z_RANGE_BY_SCORE,
    sorted::ZRANGESTORE,
    sorted::Z_RAND_MEMBER,
    sorted::Z_RANK,
    sorted::Z_REM,
    sorted::Z_REM_RANGE_BY_LEX,
    sorted::Z_REM_RANGE_BY_RANK,
    sorted::Z_REM_RANGE_BY_SCORE,
    sorted::Z_REV_RANGE,
    sorted::Z_REV_RANGE_BY_LEX,
    sorted::Z_REV_RANGE_BY_SCORE,
    sorted::Z_REV_RANK,
    sorted::Z_SCORE,
    sorted::ZDIFF,
    sorted::ZDIFFSTORE,
    sorted::ZINTER,
    sorted::ZINTERCARD,
    sorted::ZINTERSTORE,
    scan::ZSCAN,
    sorted::ZUNION,
    sorted::ZUNIONSTORE,
];
