//! Hashing a string in one call, the lists of algorithms, and comparing
//! two digests:
//!
//! ```php
//! hash('crc32b', 'abc');                   // "352441c2"
//! hash_hmac('sha256', 'message', 'key');   // 64 hexadecimal digits
//! md5('abc', true);                        // 16 raw bytes
//! hash_equals($stored, $computed);         // in constant time
//! ```

use crate::frameless;
use digest::Digest;
use phera_extension_api::{
    FunctionEntry, NativeEnv, NativeError, NativeResult, Param, ParamType, PhpArray, Value, args,
};

use crate::algorithms::ALGORITHMS;
use crate::given;
use crate::hmac::Hmac;
use crate::options::{self, Options};

pub const FUNCTIONS: &[FunctionEntry] = &[
    HASH,
    HASH_HMAC,
    HASH_ALGOS,
    HASH_HMAC_ALGOS,
    HASH_EQUALS,
    MD5,
    SHA1,
];

/// A digest as PHP returns it: the raw bytes, or lowercase hexadecimal.
pub fn output(digest: impl AsRef<[u8]>, binary: bool) -> Value {
    let digest = digest.as_ref();
    if binary {
        Value::from(digest)
    } else {
        Value::from_bytes(frameless::encode(digest, false, &mut [0; 128]))
    }
}

/// Lowercase hexadecimal, two digits per byte.
pub fn hex(bytes: &[u8]) -> Vec<u8> {
    let mut text = vec![0; bytes.len() * 2];
    frameless::hex_into(bytes, &mut text);
    text
}

/// `hash(string $algo, string $data, bool $binary = false, array $options = []): string`
const HASH: FunctionEntry = FunctionEntry::lean(
    "hash",
    &[
        Param::new("algo", ParamType::String),
        Param::new("data", ParamType::String),
        Param::new("binary", ParamType::Bool).optional(),
        Param::new("options", ParamType::Array).optional(),
    ],
    hash,
);

fn hash(context: &mut dyn NativeEnv, arguments: &[Value]) -> NativeResult {
    let name = args::bytes(arguments, 0);
    let data = args::bytes(arguments, 1);
    let binary = args::bool(arguments, 2).unwrap_or(false);
    if arguments.get(3).is_none() {
        return Ok(Value::from_bytes(frameless::hash(
            name,
            data,
            binary,
            &mut [0; 128],
        )?));
    }
    let algorithm = options::algorithm(name, "hash")?;
    let options = Options::read(context, algorithm, arguments.get(3), "hash")?;
    Ok(output(algorithm.digest_once(&options, data), binary))
}

/// `hash_hmac(string $algo, string $data, string $key, bool $binary = false): string`
const HASH_HMAC: FunctionEntry = FunctionEntry::lean(
    "hash_hmac",
    &[
        Param::new("algo", ParamType::String),
        Param::new("data", ParamType::String),
        Param::new("key", ParamType::String),
        Param::new("binary", ParamType::Bool).optional(),
    ],
    hash_hmac,
);

fn hash_hmac(_: &mut dyn NativeEnv, arguments: &[Value]) -> NativeResult {
    let algorithm = options::cryptographic_algorithm(args::bytes(arguments, 0), "hash_hmac")?;
    let key = args::bytes(arguments, 2);
    let data = args::bytes(arguments, 1);
    let binary = args::bool(arguments, 3).unwrap_or(false);
    if let Some(result) = frameless::sign(algorithm, data, key, binary, &mut [0; 128]) {
        return Ok(Value::from_bytes(result));
    }
    Ok(output(Hmac::new(algorithm, key).sign(data), binary))
}

/// `hash_algos(): array`, all sixty names.
const HASH_ALGOS: FunctionEntry = FunctionEntry::lean("hash_algos", &[], hash_algos);

fn hash_algos(_: &mut dyn NativeEnv, _: &[Value]) -> NativeResult {
    list(ALGORITHMS.iter().map(|&(name, _)| name))
}

/// `hash_hmac_algos(): array`, the cryptographic algorithms only.
const HASH_HMAC_ALGOS: FunctionEntry = FunctionEntry::lean("hash_hmac_algos", &[], hash_hmac_algos);

fn hash_hmac_algos(_: &mut dyn NativeEnv, _: &[Value]) -> NativeResult {
    let cryptographic = ALGORITHMS
        .iter()
        .filter(|(_, algorithm)| algorithm.block_size().is_some());
    list(cryptographic.map(|&(name, _)| name))
}

fn list(names: impl Iterator<Item = &'static str>) -> NativeResult {
    let mut list = PhpArray::new();
    for name in names {
        list.push(Value::from(name))?;
    }
    Ok(Value::from(list))
}

/// `hash_equals(string $known_string, string $user_string): bool`
///
/// PHP declares both parameters as strings but never converts them: an int
/// is a `TypeError` even without `strict_types`, so they are taken as
/// `mixed` and checked here.
const HASH_EQUALS: FunctionEntry = FunctionEntry::lean(
    "hash_equals",
    &[
        Param::new("known_string", ParamType::Mixed),
        Param::new("user_string", ParamType::Mixed),
    ],
    hash_equals,
);

fn hash_equals(_: &mut dyn NativeEnv, arguments: &[Value]) -> NativeResult {
    for (index, name) in ["known_string", "user_string"].into_iter().enumerate() {
        let value = &arguments[index];
        if !value.is_string() {
            return Err(NativeError::type_error(format!(
                "hash_equals(): Argument #{} (${name}) must be of type string, {} given",
                index + 1,
                given(value)
            )));
        }
    }
    // The time taken must not tell an attacker how many bytes matched.
    Ok(Value::Bool(frameless::hash_equals(
        args::bytes(arguments, 0),
        args::bytes(arguments, 1),
    )))
}

/// `md5(string $string, bool $binary = false): string`. It and `sha1()`
/// name their algorithm, so they call it directly instead of through
/// `Algorithm`'s dispatch.
const MD5: FunctionEntry = FunctionEntry::lean(
    "md5",
    &[
        Param::new("string", ParamType::String),
        Param::new("binary", ParamType::Bool).optional(),
    ],
    md5,
);

fn md5(_: &mut dyn NativeEnv, arguments: &[Value]) -> NativeResult {
    let digest = md5::Md5::digest(args::bytes(arguments, 0));
    Ok(output(digest, args::bool(arguments, 1).unwrap_or(false)))
}

/// `sha1(string $string, bool $binary = false): string`
const SHA1: FunctionEntry = FunctionEntry::lean(
    "sha1",
    &[
        Param::new("string", ParamType::String),
        Param::new("binary", ParamType::Bool).optional(),
    ],
    sha1,
);

fn sha1(_: &mut dyn NativeEnv, arguments: &[Value]) -> NativeResult {
    let digest = sha1::Sha1::digest(args::bytes(arguments, 0));
    Ok(output(digest, args::bool(arguments, 1).unwrap_or(false)))
}
