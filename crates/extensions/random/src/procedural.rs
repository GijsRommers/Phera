//! The procedural functions. `mt_rand()`, `rand()` and the shuffles share
//! one Mt19937 per request, seeded at random until `mt_srand()` seeds it:
//!
//! ```php
//! mt_srand(42);
//! mt_rand(1, 6);      // the same as in PHP
//! rand(6, 1);         // rand() accepts its bounds in either order
//! random_int(1, 6);   // from the operating system, never seeded
//! uniqid('id');       // "id" and 13 hexadecimal digits of the time
//! ```

use std::io::Write;
use std::time::{SystemTime, UNIX_EPOCH};

use phera_extension_api::{
    Context, FunctionEntry, LocalFuture, MethodEnv, NativeEnv, NativeError, NativeResult, Param,
    ParamType, RequestState, Value, args, prepare_call,
};

use crate::engines::{self, Engine};
use crate::mt19937::{Mt19937, reject_legacy_mode};

pub const FUNCTIONS: &[FunctionEntry] = &[
    MT_SRAND,
    SRAND,
    MT_RAND,
    RAND,
    MT_GETRANDMAX,
    GETRANDMAX,
    RANDOM_INT,
    RANDOM_BYTES,
    UNIQID,
];

/// The largest number `mt_rand()` returns without arguments: 31 bits.
const MT_RAND_MAX: i64 = 0x7fff_ffff;

/// What the procedural functions remember during a request.
#[derive(Default)]
pub(crate) struct RequestRandom {
    /// Mt19937, made on first use.
    engine: Option<Engine>,
    /// The microsecond of the last `uniqid()`, which must not repeat.
    last_id: u128,
}

/// The request's Mt19937, seeded at random on first use.
pub fn generator(context: &mut dyn NativeEnv) -> Result<&mut Engine, NativeError> {
    let state = context.state().get_or_default::<RequestRandom>();
    if state.engine.is_none() {
        let seed = engines::secure_u64()? as u32;
        state.engine = Some(Engine::Mt(Box::new(Mt19937::new(seed))));
    }
    Ok(state.engine.as_mut().expect("made above"))
}

/// `mt_srand(?int $seed = null, int $mode = MT_RAND_MT19937): void`
const MT_SRAND: FunctionEntry = FunctionEntry::lean("mt_srand", SEED, seed);

/// `srand(?int $seed = null, int $mode = MT_RAND_MT19937): void`, the same.
const SRAND: FunctionEntry = FunctionEntry::lean("srand", SEED, seed);

const SEED: &[Param] = &[
    Param::new("seed", ParamType::Int).nullable().optional(),
    Param::new("mode", ParamType::Int).optional(),
];

/// A null seed is random, and only the low 32 bits count. Unlike the
/// engine's constructor, an unknown mode means the standard one.
fn seed(context: &mut dyn NativeEnv, arguments: &[Value]) -> NativeResult {
    reject_legacy_mode(args::int(arguments, 1).unwrap_or_default())?;
    let seed = match args::int(arguments, 0) {
        Some(seed) => seed as u32,
        None => engines::secure_u64()? as u32,
    };
    let engine = Engine::Mt(Box::new(Mt19937::new(seed)));
    context.state().get_or_default::<RequestRandom>().engine = Some(engine);
    Ok(Value::Null)
}

/// `mt_rand(): int` or `mt_rand(int $min, int $max): int`
const MT_RAND: FunctionEntry = FunctionEntry::sync("mt_rand", ZERO_OR_TWO, mt_rand);

/// `rand(): int` or `rand(int $min, int $max): int`
const RAND: FunctionEntry = FunctionEntry::sync("rand", ZERO_OR_TWO, rand);

/// PHP takes either no arguments or both bounds, and counts them before it
/// converts them. [`bounds`] checks both forms before coercing either bound.
const ZERO_OR_TWO: &[Param] = &[
    Param::new("min", ParamType::Mixed)
        .optional()
        .arity_checked_by_handler(),
    Param::new("max", ParamType::Mixed).optional(),
];

/// The two bounds as ints, or `None` without arguments.
fn bounds(
    context: &mut dyn Context,
    arguments: &[Value],
    function: &str,
) -> Result<Option<(i64, i64)>, NativeError> {
    const BOUNDS: &[Param] = &[
        Param::new("min", ParamType::Int),
        Param::new("max", ParamType::Int),
    ];
    match arguments {
        [] => Ok(None),
        // Already ints, which is the usual case: nothing to check or convert.
        [Value::Int(min), Value::Int(max)] => Ok(Some((*min, *max))),
        _ => {
            let mut prepared = arguments.to_vec();
            prepare_call(function, BOUNDS, &mut prepared, context)?;
            let min = args::int(&prepared, 0).unwrap_or_default();
            let max = args::int(&prepared, 1).unwrap_or_default();
            Ok(Some((min, max)))
        }
    }
}

/// Without arguments, a draw shifted down to 31 bits.
fn unbounded(context: &mut dyn NativeEnv) -> NativeResult {
    let (draw, _) = generator(context)?.generate()?;
    Ok(Value::Int((draw >> 1) as i64))
}

fn mt_rand(context: &mut dyn Context, arguments: &[Value]) -> NativeResult {
    let Some((min, max)) = bounds(context, arguments, "mt_rand")? else {
        return unbounded(context);
    };
    if min > max {
        return Err(NativeError::value_error(
            "mt_rand(): Argument #2 ($max) must be greater than or equal to argument #1 ($min)",
        ));
    }
    Ok(Value::Int(generator(context)?.range(min, max)?))
}

/// Like `mt_rand()`, except that bounds in the wrong order are swapped.
fn rand(context: &mut dyn Context, arguments: &[Value]) -> NativeResult {
    let Some((min, max)) = bounds(context, arguments, "rand")? else {
        return unbounded(context);
    };
    let (min, max) = if min > max { (max, min) } else { (min, max) };
    Ok(Value::Int(generator(context)?.range(min, max)?))
}

/// `mt_getrandmax(): int`
const MT_GETRANDMAX: FunctionEntry = FunctionEntry::lean("mt_getrandmax", &[], getrandmax);

/// `getrandmax(): int`, the same.
const GETRANDMAX: FunctionEntry = FunctionEntry::lean("getrandmax", &[], getrandmax);

fn getrandmax(_: &mut dyn NativeEnv, _: &[Value]) -> NativeResult {
    Ok(Value::Int(MT_RAND_MAX))
}

/// `random_int(int $min, int $max): int`, from the operating system.
const RANDOM_INT: FunctionEntry = FunctionEntry::lean(
    "random_int",
    &[
        Param::new("min", ParamType::Int),
        Param::new("max", ParamType::Int),
    ],
    random_int,
);

fn random_int(_: &mut dyn NativeEnv, arguments: &[Value]) -> NativeResult {
    let min = args::int(arguments, 0).unwrap_or_default();
    let max = args::int(arguments, 1).unwrap_or_default();
    if min > max {
        return Err(NativeError::value_error(
            "random_int(): Argument #1 ($min) must be less than or equal to argument #2 ($max)",
        ));
    }
    // PHP draws nothing when there is only one possible answer.
    if min == max {
        return Ok(Value::Int(min));
    }
    Ok(Value::Int(Engine::Secure.range(min, max)?))
}

/// `length` zero bytes, or PHP's error when there is no memory for them.
pub fn zeroed(length: usize) -> Result<Vec<u8>, NativeError> {
    let mut bytes = Vec::new();
    bytes
        .try_reserve_exact(length)
        .map_err(|_| NativeError::error("Insufficient memory"))?;
    bytes.resize(length, 0);
    Ok(bytes)
}

/// `random_bytes(int $length): string`, from the operating system.
const RANDOM_BYTES: FunctionEntry = FunctionEntry::lean(
    "random_bytes",
    &[Param::new("length", ParamType::Int)],
    random_bytes,
);

fn random_bytes(_: &mut dyn NativeEnv, arguments: &[Value]) -> NativeResult {
    let length = args::int(arguments, 0).unwrap_or_default();
    if length < 1 {
        return Err(NativeError::value_error(
            "random_bytes(): Argument #1 ($length) must be greater than 0",
        ));
    }
    let mut bytes = zeroed(length as usize)?;
    engines::fill(&mut bytes)?;
    Ok(Value::from(bytes))
}

/// `uniqid(string $prefix = "", bool $more_entropy = false): string`
const UNIQID: FunctionEntry = FunctionEntry::asynchronous(
    "uniqid",
    &[
        Param::new("prefix", ParamType::String).optional(),
        Param::new("more_entropy", ParamType::Bool).optional(),
    ],
    uniqid,
);

/// The prefix, then the seconds and microseconds in hexadecimal; with
/// `$more_entropy`, ten more characters of a random number below 10. Two
/// calls in one request never return the same id: PHP sleeps until the
/// next microsecond, and Phera yields to other requests until then.
fn uniqid(context: &mut dyn Context, arguments: Vec<Value>) -> LocalFuture<'_, NativeResult> {
    Box::pin(async move {
        let more_entropy = args::bool(&arguments, 1).unwrap_or(false);
        loop {
            let id = new_id(context.state(), args::bytes(&arguments, 0), more_entropy)?;
            if let Some(id) = id {
                return Ok(id);
            }
            tokio::task::yield_now().await;
        }
    })
}

/// `uniqid()` with arguments of the declared types, unless it has to wait.
pub(crate) fn quiet_uniqid(env: &mut dyn MethodEnv, slots: &[Option<Value>]) -> Option<Value> {
    let (prefix, more_entropy) = match slots {
        [] => (&b""[..], false),
        [Some(prefix)] => (prefix.as_str_bytes()?, false),
        [Some(prefix), Some(Value::Boolean(more))] => (prefix.as_str_bytes()?, more.get()),
        _ => return None,
    };
    new_id(env.native().state(), prefix, more_entropy).ok()?
}

/// An id for this microsecond, or `None` when the request already has one.
fn new_id(
    state: &mut RequestState,
    prefix: &[u8],
    more_entropy: bool,
) -> Result<Option<Value>, NativeError> {
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|error| NativeError::error(error.to_string()))?;
    let state = state.get_or_default::<RequestRandom>();
    if state.last_id == now.as_micros() {
        return Ok(None);
    }
    state.last_id = now.as_micros();
    // The prefix ends at a NUL byte, as a C string does.
    let prefix = prefix.split(|&byte| byte == 0).next().unwrap_or_default();
    let mut id = Vec::with_capacity(prefix.len() + 24);
    id.extend_from_slice(prefix);
    // Writing to a Vec cannot fail.
    let _ = write!(
        id,
        "{:08x}{:05x}",
        now.as_secs() as u32,
        now.subsec_micros()
    );
    if more_entropy {
        let fraction = f64::from(engines::secure_u64()? as u32) / f64::from(u32::MAX);
        let _ = write!(id, "{:.8}", fraction * 10.0);
    }
    Ok(Some(Value::from(id)))
}
