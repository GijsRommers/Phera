//! Replacing by position and translating: `substr_replace("Hello", "J", 0,
//! 1)` is `"Jello"`, `strtr("abc", "ab", "xy")` is `"xyc"`.

use phera_extension_api::value::{integer_digits, to_int};
use phera_extension_api::{
    ArrayKey, Context, DependsOn, FunctionEntry, LocalFuture, MethodEnv, NativeError, NativeResult,
    Param, ParamType, PhpArray, Value, args, prepare_call, prepare_single_argument,
};

use smallvec::SmallVec;

use super::{buffer, reserve};
use crate::arguments::stringify;
use crate::offsets::clamped_range;

pub(super) const FUNCTIONS: &[FunctionEntry] = &[SUBSTR_REPLACE, STRTR];

/// `substr_replace(array|string $string, array|string $replace,
/// array|int $offset, array|int|null $length = null): string|array`, the
/// part that `$offset` and `$length` select (clamped, as in `substr`)
/// replaced.
///
/// With an array of strings, each array argument gives one value per
/// string, in order and ignoring keys; when one runs out, the replacement is
/// empty, the offset 0 and the length "up to the end".
///
/// ```php
/// substr_replace("Hello", "J", 0, 1);           // "Jello"
/// substr_replace("Hello", "!", -1, 0);          // "Hell!o"
/// substr_replace(["ab", "cd"], "X", [0, 1], 1); // ["Xb", "cX"]
/// ```
const SUBSTR_REPLACE: FunctionEntry = FunctionEntry::asynchronous(
    "substr_replace",
    &[
        Param::new("string", ParamType::ArrayOrString),
        Param::new("replace", ParamType::ArrayOrString),
        // array|int, which a parameter list cannot declare; see below.
        Param::new("offset", ParamType::Mixed),
        Param::new("length", ParamType::Mixed).optional(),
    ],
    substr_replace,
);

/// `$offset` and `$length` as they are prepared when they are not arrays.
const SUBSTR_REPLACE_SCALARS: &[Param] = &[
    Param::new("string", ParamType::Mixed),
    Param::new("replace", ParamType::Mixed),
    Param::new("offset", ParamType::Int),
    Param::new("length", ParamType::Int).nullable().optional(),
];

fn substr_replace(
    context: &mut dyn Context,
    arguments: Vec<Value>,
) -> LocalFuture<'_, NativeResult> {
    Box::pin(async move {
        replace_substrings(context, &arguments)
            .await
            .map_err(|error| context.native_call_error("substr_replace", &arguments, error))
    })
}

/// `substr_replace()` of one string, with arguments of the declared types.
pub(super) fn quiet_replace(_: &mut dyn MethodEnv, slots: &[Option<Value>]) -> Option<Value> {
    let [
        Some(string),
        Some(replacement),
        Some(Value::Int(offset)),
        tail @ ..,
    ] = slots
    else {
        return None;
    };
    let length = match tail {
        [] | [Some(Value::Null)] => None,
        [Some(Value::Int(length))] => Some(*length),
        _ => return None,
    };
    let (string, replacement) = (string.as_str_bytes()?, replacement.as_str_bytes()?);
    // A result too long for a string is an error, which the function throws.
    let result = replace_bytes(string, replacement, *offset, length);
    result.ok().map(Value::from)
}

async fn replace_substrings(context: &mut dyn Context, arguments: &[Value]) -> NativeResult {
    if let [string, replacement, Value::Int(offset), tail @ ..] = arguments
        && let (Some(string), Some(replacement)) =
            (string.as_str_bytes(), replacement.as_str_bytes())
        && matches!(tail, [] | [Value::Int(_) | Value::Null])
    {
        return replace_bytes(string, replacement, *offset, args::int(arguments, 3))
            .map(Value::from);
    }
    // Arrays aside, `$offset` and `$length` are prepared again as `int` and
    // `?int`, so coercion and errors are PHP's; only the type their messages
    // name needs `array|` added. A null offset is deprecated as PHP words it.
    let mut scalars = arguments.to_vec();
    for index in [2, 3] {
        if matches!(scalars.get(index), Some(Value::Array(_))) {
            scalars[index] = Value::Int(0);
        }
    }
    if !context.strict_types() && scalars[2].is_null() {
        context.deprecated(
            "substr_replace(): Passing null to parameter #3 ($offset) of type array|int is deprecated"
                .to_string(),
        );
        scalars[2] = Value::Int(0);
    }
    if let Err(error) = prepare_call(
        "substr_replace",
        SUBSTR_REPLACE_SCALARS,
        &mut scalars,
        context,
    ) {
        return Err(match error {
            NativeError::Throw {
                class,
                message,
                code,
            } => NativeError::Throw {
                class,
                code,
                message: message
                    .replace("of type ?int", "of type array|int|null")
                    .replace("of type int,", "of type array|int,"),
            },
            other => other,
        });
    }
    let Some(strings) = args::array(arguments, 0) else {
        for (index, name) in [(2, "offset"), (3, "length")] {
            if args::array(arguments, index).is_some() {
                return Err(NativeError::type_error(format!(
                    "substr_replace(): Argument #{} (${name}) cannot be an array when working on a single string",
                    index + 1
                )));
            }
        }
        return replace_part(context, &arguments[0], 0, arguments, &scalars).await;
    };
    let mut result = PhpArray::new();
    for (position, (key, string)) in strings.iter().enumerate() {
        result.insert(
            key,
            replace_part(context, string, position, arguments, &scalars).await?,
        );
    }
    Ok(Value::from(result))
}

/// `substr_replace` for the string at `position`.
async fn replace_part(
    context: &mut dyn Context,
    string: &Value,
    position: usize,
    arguments: &[Value],
    scalars: &[Value],
) -> NativeResult {
    // An array argument gives its value at this position, others give
    // themselves.
    let nth = |index: usize| match args::array(arguments, index) {
        Some(array) => array.values().nth(position),
        None => scalars.get(index),
    };
    let string = stringify(context, string).await?;
    let offset = to_int(nth(2).unwrap_or(&Value::Int(0)), context.diagnostics())?;
    let length = match nth(3) {
        None | Some(Value::Null) => None,
        Some(length) => Some(to_int(length, context.diagnostics())?),
    };
    let replacement = stringify(context, nth(1).unwrap_or(&Value::Null)).await?;
    replace_bytes(&string, &replacement, offset, length).map(Value::from)
}

pub fn replace_bytes(
    string: &[u8],
    replacement: &[u8],
    offset: i64,
    length: Option<i64>,
) -> Result<phera_extension_api::PhpString, NativeError> {
    let range = clamped_range(string.len(), offset, length);
    let size = string.len() - range.len() + replacement.len();
    super::check_size(size)?;
    let mut result = phera_extension_api::value::StringBuilder::for_length(size)
        .ok_or_else(|| NativeError::error("Could not allocate string"))?;
    result.push(&string[..range.start]);
    result.push(replacement);
    result.push(&string[range.end..]);
    Ok(result.finish())
}

/// `strtr(string $string, string $from, string $to): string` and
/// `strtr(string $string, array $replace_pairs): string`.
///
/// The first form maps each byte of `$from` to the byte at the same place
/// in `$to` (extra bytes in either are ignored). The second replaces whole
/// strings, trying the longest key first at each position and never looking
/// at a replacement again; that is how it differs from `str_replace`.
///
/// ```php
/// strtr("abc", "ab", "xy");                   // "xyc"
/// strtr("Hi all", ["Hi" => "Hello", "Hello" => "x"]); // "Hello all"
/// ```
const STRTR: FunctionEntry = FunctionEntry::asynchronous(
    "strtr",
    &[
        Param::new("string", ParamType::String),
        // string|array, depending on the form; see below.
        Param::new("from", ParamType::Mixed),
        Param::new("to", ParamType::Mixed).optional(),
    ],
    strtr,
)
.depends_on(DependsOn::Arguments);

/// The parameters of each form, which decide how the arguments are prepared.
const STRTR_PAIRS: &[Param] = &[
    Param::new("string", ParamType::String),
    Param::new("from", ParamType::Array),
];
const STRTR_BYTES: &[Param] = &[
    Param::new("string", ParamType::String),
    Param::new("from", ParamType::String),
    Param::new("to", ParamType::String),
];

fn strtr(context: &mut dyn Context, arguments: Vec<Value>) -> LocalFuture<'_, NativeResult> {
    Box::pin(async move {
        translate(context, &arguments)
            .await
            .map_err(|error| context.native_call_error("strtr", &arguments, error))
    })
}

async fn translate(context: &mut dyn Context, arguments: &[Value]) -> NativeResult {
    if let [string_val, Value::Array(pairs)] = arguments
        && let Some(string) = string_val.as_str_bytes()
    {
        if string.is_empty() {
            return Ok(string_val.clone());
        }
        return translate_pairs(context, string, pairs).await;
    }
    if let [string, from, to] = arguments
        && let (Some(s), Some(from), Some(to)) = (
            string.as_str_bytes(),
            from.as_str_bytes(),
            to.as_str_bytes(),
        )
    {
        return Ok(translate_bytes(s, from, to));
    }
    let mut prepared = arguments.to_vec();
    let params = if prepared.len() == 2 {
        STRTR_PAIRS
    } else {
        STRTR_BYTES
    };
    if prepared.len() == STRTR_BYTES.len() && !context.strict_types() {
        // The byte translation form declares two string parameters that
        // are mixed at the outer native boundary shared with the array form.
        for (index, argument) in prepared.iter_mut().enumerate().skip(1) {
            let stringable = matches!(&*argument.deref(), Value::Object(object)
                if object.class.is_instance_of("Stringable"));
            if stringable {
                let text = context.stringify(argument).await?;
                *argument = Value::String(text);
            } else {
                prepare_single_argument("strtr", index, &params[index], argument, context)?;
            }
        }
    }
    prepare_call("strtr", params, &mut prepared, context)?;
    let string = args::bytes(&prepared, 0);
    if string.is_empty() {
        return Ok(Value::from(""));
    }
    if let Some(pairs) = args::array(&prepared, 1) {
        return translate_pairs(context, string, pairs).await;
    }
    Ok(translate_bytes(
        string,
        args::bytes(&prepared, 1),
        args::bytes(&prepared, 2),
    ))
}

pub(super) fn quiet_translate(_: &mut dyn MethodEnv, args: &[Option<Value>]) -> Option<Value> {
    match args {
        [Some(text), Some(from), Some(to)] => Some(translate_bytes(
            text.as_str_bytes()?,
            from.as_str_bytes()?,
            to.as_str_bytes()?,
        )),
        [Some(text), Some(Value::Array(pairs))] => translate_map(text, pairs),
        _ => None,
    }
}

fn translate_map(text: &Value, pairs: &PhpArray) -> Option<Value> {
    let string = text.as_str_bytes()?;
    if string.is_empty() {
        return Some(text.clone());
    }
    // A single key has no competing prefixes. Check the replacement type
    // before searching: even a miss can call __toString() or raise a warning.
    if pairs.len() == 1 {
        let pos = pairs.first_position()?;
        let key = pairs.key_bytes_at(pos)?;
        let &first = key.first()?; // Empty keys warn in the general body.
        if let Some(replacement) = pairs.value_at(pos)?.as_str_bytes() {
            // Avoid preparing a substring finder when no start is possible.
            // Single-byte replacement already starts with this search.
            if key.len() > 1 && memchr::memchr(first, string).is_none() {
                return Some(text.clone());
            }
            let result = super::replace::replace_one(key, replacement, string, &mut 0).ok()?;
            return Some(result.map_or_else(|| text.clone(), Value::from));
        }
    }
    Replacements::of(pairs)?.apply(text, string)
}

/// The text one key of `strtr($text, $pairs)` is replaced by.
#[derive(Clone, Copy)]
enum Replacement<'a> {
    Text(&'a [u8]),
    Int(i64),
}

struct Pair<'a> {
    key: &'a [u8],
    replacement: Replacement<'a>,
    /// The next pair of the same chain, plus one.
    next: u32,
}

/// How many pairs are compared one by one, without chains.
const FEW_PAIRS: usize = 8;

/// The pairs of `strtr($text, $pairs)` when none of them can raise anything:
/// keys that are strings, replacements that are strings or have a fixed text.
struct Replacements<'a> {
    pairs: SmallVec<[Pair<'a>; FEW_PAIRS]>,
    /// The bytes that start a key: most of a text is copied without looking
    /// at any pair.
    starts: [u64; 4],
    /// With more pairs, the first pair of each chain, plus one: chains by
    /// the first two bytes of a key, then those by the byte of a key that
    /// has only one.
    chains: Vec<u32>,
}

impl<'a> Replacements<'a> {
    fn of(pairs: &'a PhpArray) -> Option<Self> {
        let mut starts = [0u64; 4];
        let mut list: SmallVec<[Pair<'a>; FEW_PAIRS]> = SmallVec::with_capacity(pairs.len());
        for position in 0..pairs.end_position() {
            let Some(value) = pairs.value_at(position) else {
                continue;
            };
            let key = pairs.key_bytes_at(position)?;
            let first = usize::from(*key.first()?);
            starts[first / 64] |= 1 << (first % 64);
            let replacement = match value {
                Value::Int(number) => Replacement::Int(*number),
                Value::Null => Replacement::Text(b""),
                Value::Boolean(flag) => Replacement::Text(if flag.get() { b"1" } else { b"" }),
                value => Replacement::Text(value.as_str_bytes()?),
            };
            list.push(Pair {
                key,
                replacement,
                next: 0,
            });
        }
        let mut chains = Vec::new();
        if list.len() > FEW_PAIRS {
            chains.resize(512, 0);
            for (index, pair) in list.iter_mut().enumerate() {
                let chain = &mut chains[Self::chain(pair.key)];
                pair.next = std::mem::replace(chain, u32::try_from(index + 1).ok()?);
            }
        }
        Some(Self {
            pairs: list,
            starts,
            chains,
        })
    }

    /// The chain of the keys that start like `text`, which is not empty.
    fn chain(text: &[u8]) -> usize {
        match *text {
            [first] => 256 + usize::from(first),
            [first, second, ..] => usize::from(first.wrapping_mul(31).wrapping_add(second)),
            [] => 0,
        }
    }

    /// The pair with the longest key that `text` starts with; keys are
    /// unique, so there is one.
    fn longest(&self, text: &[u8]) -> Option<&Pair<'a>> {
        if self.chains.is_empty() {
            return self
                .pairs
                .iter()
                .filter(|pair| text.starts_with(pair.key))
                .max_by_key(|pair| pair.key.len());
        }
        let mut found: Option<&Pair<'a>> = None;
        for chain in [Self::chain(text), 256 + usize::from(text[0])] {
            let mut next = self.chains[chain];
            while let Some(index) = next.checked_sub(1) {
                let pair = &self.pairs[index as usize];
                if found.is_none_or(|found| pair.key.len() > found.key.len())
                    && text.starts_with(pair.key)
                {
                    found = Some(pair);
                }
                next = pair.next;
            }
            if found.is_some() {
                break;
            }
        }
        found
    }

    /// `string`, the bytes of `text`, with every key replaced; `None` when
    /// the result is too long for a string.
    fn apply(&self, text: &Value, string: &[u8]) -> Option<Value> {
        let mut result = Vec::new();
        let mut copied = 0;
        let mut at = 0;
        while let Some(&byte) = string.get(at) {
            if self.starts[usize::from(byte / 64)] & (1 << (byte % 64)) == 0 {
                at += 1;
                continue;
            }
            let Some(pair) = self.longest(&string[at..]) else {
                at += 1;
                continue;
            };
            let kept = &string[copied..at];
            let digits;
            let replacement = match pair.replacement {
                Replacement::Text(text) => text,
                Replacement::Int(number) => {
                    let (buffer, start) = integer_digits(number);
                    digits = buffer;
                    &digits[start..]
                }
            };
            at += pair.key.len();
            copied = at;
            if result.capacity() == 0 {
                result = buffer(string.len()).ok()?;
            }
            reserve(&mut result, kept.len() + replacement.len()).ok()?;
            result.extend_from_slice(kept);
            result.extend_from_slice(replacement);
        }
        if copied == 0 {
            return Some(text.clone());
        }
        reserve(&mut result, string.len() - copied).ok()?;
        result.extend_from_slice(&string[copied..]);
        Some(Value::from(result))
    }
}

fn translate_bytes(string: &[u8], from: &[u8], to: &[u8]) -> Value {
    Value::from(strtr_bytes(string, from, to))
}

pub fn strtr_bytes(string: &[u8], from: &[u8], to: &[u8]) -> phera_extension_api::PhpString {
    let mut table: [u8; 256] = std::array::from_fn(|byte| byte as u8);
    for (&from, &to) in from.iter().zip(to) {
        table[usize::from(from)] = to;
    }
    let mut result = phera_extension_api::PhpString::from(string);
    for byte in result.make_mut_bytes() {
        *byte = table[usize::from(*byte)];
    }
    result
}

async fn translate_pairs(
    context: &mut dyn Context,
    string: &[u8],
    pairs: &PhpArray,
) -> NativeResult {
    // With a single pair, PHP converts the replacement to a string at once,
    // so its diagnostics come even when the key never matches.
    let single_replacement = match pairs.values().next() {
        Some(value) if pairs.len() == 1 => Some(Value::String(stringify(context, value).await?)),
        _ => None,
    };
    let mut patterns = Vec::with_capacity(pairs.len());
    for (key, value) in pairs.iter() {
        let key = match key {
            ArrayKey::Int(number) => number.to_string().into_bytes().into(),
            ArrayKey::Interned(string) => string.to_php_string(),
            ArrayKey::String(string) => string,
        };
        if key.is_empty() {
            context.warning("strtr(): Ignoring replacement of empty string".to_string());
            continue;
        }
        patterns.push((key, single_replacement.as_ref().unwrap_or(value)));
    }
    // A stable sort, so keys of the same length keep their order.
    patterns.sort_by_key(|(key, _)| std::cmp::Reverse(key.len()));
    let mut result = buffer(string.len())?;
    let mut rest = string;
    while let Some(&byte) = rest.first() {
        if let Some((key, replacement)) = patterns
            .iter()
            .find(|(key, _)| rest.starts_with(key.as_bytes()))
        {
            let replacement = stringify(context, replacement).await?;
            reserve(&mut result, replacement.len())?;
            result.extend_from_slice(replacement.as_bytes());
            rest = &rest[key.len()..];
        } else {
            reserve(&mut result, 1)?;
            result.push(byte);
            rest = &rest[1..];
        }
    }
    Ok(Value::from(result))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_pair_uses_the_live_key_and_preserves_binary_bytes() {
        let mut pairs = PhpArray::new();
        let other = ArrayKey::str("removed");
        pairs.insert(other.clone(), Value::from("ignore"));
        pairs.insert(ArrayKey::str("aa"), Value::from(&b"aa\0\xff"[..]));
        pairs.remove(&other);
        let text = Value::from("aaaaa");
        let result = translate_map(&text, &pairs).unwrap();
        assert_eq!(result.as_str_bytes().unwrap(), b"aa\0\xffaa\0\xffa");
        assert_eq!(text, Value::from("aaaaa"));
    }

    #[test]
    fn missed_translation_shares_the_input_and_keeps_diagnostics() {
        let text = Value::from("a long message with no placeholder".repeat(32));
        let mut pairs = PhpArray::new();
        for key in ["%name%", "message_id"] {
            let key = ArrayKey::str(key);
            pairs.insert(key.clone(), Value::from("value"));
            let result = translate_map(&text, &pairs).unwrap();
            assert!(std::ptr::eq(
                text.as_str_bytes().unwrap(),
                result.as_str_bytes().unwrap()
            ));
            pairs.remove(&key);
        }
        pairs.insert(ArrayKey::str(""), Value::from("value"));
        assert!(translate_map(&text, &pairs).is_none());
        let mut pairs = PhpArray::new();
        pairs.insert(ArrayKey::str("%name%"), Value::empty_array());
        assert!(translate_map(&text, &pairs).is_none());
    }
}
