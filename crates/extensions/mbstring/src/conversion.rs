//! Converting between encodings, checking them and guessing them:
//!
//! ```php
//! mb_convert_encoding('é', 'ISO-8859-1', 'UTF-8');   // "\xE9"
//! mb_convert_encoding(['k' => 'é'], 'UTF-16BE');     // arrays are converted value by value
//! mb_check_encoding("\xFF", 'UTF-8');                // false
//! mb_detect_encoding("\xE9t\xE9", 'UTF-8,ISO-8859-1'); // "ISO-8859-1"
//! mb_detect_order();                                 // ["ASCII", "UTF-8"]
//! ```

use std::{cell::RefCell, collections::HashSet};

use phera_extension_api::value::Shared;
use phera_extension_api::{
    ArrayKey, FunctionEntry, NativeEnv, NativeError, NativeResult, Param, ParamType, PhpArray,
    PhpString, Registry, Value, args,
};

use crate::codec::{self, BAD, Substitute, decode};
use crate::encoding::{self, Encoding, Transfer};
use crate::state::Settings;
use crate::text::encode_result;
use crate::walk;

pub fn register(registry: &mut Registry) {
    registry.function(FunctionEntry::lean(
        "mb_convert_encoding",
        MB_CONVERT_ENCODING,
        mb_convert_encoding,
    ));
    registry.function(FunctionEntry::lean(
        "mb_check_encoding",
        MB_CHECK_ENCODING,
        mb_check_encoding,
    ));
    registry.function(FunctionEntry::lean(
        "mb_detect_encoding",
        MB_DETECT_ENCODING,
        mb_detect_encoding,
    ));
    registry.function(FunctionEntry::lean(
        "mb_detect_order",
        MB_DETECT_ORDER,
        mb_detect_order,
    ));
    registry.function(FunctionEntry::lean(
        "mb_convert_variables",
        MB_CONVERT_VARIABLES,
        mb_convert_variables,
    ));
}

const MB_CONVERT_ENCODING: &[Param] = &[
    Param::new("string", ParamType::ArrayOrString),
    Param::new("to_encoding", ParamType::String),
    Param::new("from_encoding", ParamType::ArrayOrString)
        .nullable()
        .optional(),
];

/// `mb_convert_encoding(array|string $string, string $to_encoding,
/// array|string|null $from_encoding = null): array|string|false`: with
/// several source encodings, the likeliest is guessed for each string.
fn mb_convert_encoding(ctx: &mut dyn NativeEnv, a: &[Value]) -> NativeResult {
    let to = encoding::named(
        ctx,
        &String::from_utf8_lossy(args::bytes(a, 1)),
        "mb_convert_encoding",
        2,
        "to_encoding",
    )?;
    let subject = args::value(a, 0);
    let source = args::value(a, 2);
    if to == Encoding::Utf8
        && let Some(bytes) = subject.as_str_bytes()
        && ((source.is_null()
            && ctx
                .state()
                .slot::<Settings>()
                .is_none_or(|s| s.internal == Encoding::Utf8))
            || source.as_str_bytes().is_some_and(|s| {
                s.eq_ignore_ascii_case(b"UTF-8") || s.eq_ignore_ascii_case(b"UTF8")
            }))
        && crate::frameless::mb_convert_encoding_utf8(bytes).is_some()
    {
        return Ok(subject.clone());
    }
    let from = if args::value(a, 2).is_null() {
        vec![ctx.state().slot_or_default::<Settings>().internal]
    } else {
        encoding_list(
            ctx,
            args::value(a, 2),
            "mb_convert_encoding",
            3,
            "from_encoding",
        )?
    };
    // Base64 and Quoted-Printable encode the bytes, whatever their encoding.
    if matches!(
        to.transfer(),
        Some(Transfer::Base64 | Transfer::QuotedPrintable)
    ) && let Some(string) = subject.as_str_bytes()
    {
        let bytes: Vec<u32> = string.iter().map(|&byte| u32::from(byte)).collect();
        return Ok(Value::from(codec::encode(&bytes, to, &Substitute::None)));
    }
    // Decoding Base64, uuencode or Quoted-Printable gives bytes, not text.
    if let [from] = from[..]
        && matches!(
            from.transfer(),
            Some(Transfer::Base64 | Transfer::Uuencode | Transfer::QuotedPrintable)
        )
    {
        let bytes = decode(args::bytes(a, 0), from);
        return Ok(Value::from(encode_result(ctx, &bytes, Encoding::EightBit)));
    }
    Ok(match subject {
        Value::Array(array) => convert_array(ctx, array.clone(), to, &from),
        text => string_bytes(text)
            .and_then(|bytes| convert_text(ctx, bytes, to, &from))
            .map_or(Value::Bool(false), Value::from),
    })
}

/// `bytes` in `to`, from the likeliest of the encodings in `from`. None, with
/// PHP's warning, when no candidate fits.
fn convert_text(
    ctx: &mut dyn NativeEnv,
    bytes: &[u8],
    to: Encoding,
    from: &[Encoding],
) -> Option<PhpString> {
    let source = match from {
        [only] => Some(*only),
        _ => guess(bytes, from, true),
    };
    let Some(source) = source else {
        ctx.warning("mb_convert_encoding(): Unable to detect character encoding".into());
        return None;
    };
    Some(PhpString::from(encode_result(
        ctx,
        &decode(bytes, source),
        to,
    )))
}

/// An array that [`convert_array`] is converting.
struct Conversion {
    source: Shared<PhpArray>,
    /// Where the walk goes on.
    next: usize,
    converted: PhpArray,
    /// Its key in the array around it.
    key: ArrayKey,
}

/// Converts the strings and the string keys of an array at any depth, on a
/// stack of its own. As in PHP, what cannot be converted is left out with a
/// warning, and an array that contains itself is empty there:
///
/// ```php
/// $list = ["\xE9"];
/// $list[1] = &$list;
/// mb_convert_encoding($list, 'UTF-8', 'ISO-8859-1');   // ['é', []]
/// ```
fn convert_array(
    ctx: &mut dyn NativeEnv,
    source: Shared<PhpArray>,
    to: Encoding,
    from: &[Encoding],
) -> Value {
    // The arrays being converted, by address: `open` holds them.
    let mut inside = HashSet::from([Shared::as_ptr(&source) as usize]);
    let mut open = vec![Conversion {
        source,
        next: 0,
        converted: PhpArray::new(),
        key: ArrayKey::Int(0),
    }];
    loop {
        let current = open.last_mut().expect("the outermost array returns below");
        let entry = current
            .source
            .live_from(current.next)
            .and_then(|position| Some((position, current.source.entry_at(position)?)));
        let Some((position, (key, value))) = entry else {
            let done = open.pop().expect("the array just walked is open");
            inside.remove(&(Shared::as_ptr(&done.source) as usize));
            let Some(outer) = open.last_mut() else {
                return Value::from(done.converted);
            };
            add(&mut outer.converted, done.key, Value::from(done.converted));
            continue;
        };
        current.next = position + 1;
        let key = match key.str_ref() {
            None => key,
            Some(text) => match convert_text(ctx, text.as_bytes(), to, from) {
                Some(text) => ArrayKey::from_string(text),
                None => continue,
            },
        };
        let value = value.deref();
        let converted = match &*value {
            Value::Array(array) if inside.insert(Shared::as_ptr(array) as usize) => {
                let source = array.clone();
                drop(value);
                open.push(Conversion {
                    source,
                    next: 0,
                    converted: PhpArray::new(),
                    key,
                });
                continue;
            }
            Value::Array(_) => {
                ctx.warning(
                    "mb_convert_encoding(): Cannot convert recursively referenced values".into(),
                );
                Value::from(PhpArray::new())
            }
            Value::Null | Value::Boolean(_) | Value::Int(_) | Value::Double(_) => value.clone(),
            other => match string_bytes(other) {
                Some(bytes) => match convert_text(ctx, bytes, to, from) {
                    Some(text) => Value::from(text),
                    None => continue,
                },
                None => {
                    ctx.warning("mb_convert_encoding(): Object is not supported".into());
                    continue;
                }
            },
        };
        drop(value);
        add(&mut current.converted, key, converted);
    }
}

/// Two keys can be the same once converted. The first stays.
fn add(array: &mut PhpArray, key: ArrayKey, value: Value) {
    if !array.contains_key(&key) {
        array.insert(key, value);
    }
}

const MB_CHECK_ENCODING: &[Param] = &[
    Param::new("value", ParamType::ArrayOrString)
        .nullable()
        .optional(),
    crate::ENCODING,
];

/// `mb_check_encoding(array|string|null $value = null, ?string $encoding = null): bool`:
/// for an array, every string inside it and every string key.
fn mb_check_encoding(ctx: &mut dyn NativeEnv, a: &[Value]) -> NativeResult {
    let encoding = encoding::argument(ctx, a, 1, "mb_check_encoding")?;
    if args::value(a, 0).is_null() {
        ctx.deprecated(
            "mb_check_encoding(): Calling mb_check_encoding() without argument is deprecated"
                .into(),
        );
        return Ok(Value::Bool(true));
    }
    if encoding == Encoding::Utf8
        && let Some(bytes) = args::value(a, 0).as_str_bytes()
    {
        return Ok(Value::Bool(crate::frameless::mb_check_encoding_utf8(bytes)));
    }
    let Ok(strings) = walk::strings(args::value(a, 0).clone()) else {
        ctx.warning("mb_check_encoding(): Cannot not handle circular references".into());
        return Ok(Value::Bool(false));
    };
    let valid = |string: &PhpString| !decode(string.as_bytes(), encoding).contains(&BAD);
    Ok(Value::Bool(
        strings.values.iter().chain(&strings.keys).all(valid),
    ))
}

const MB_DETECT_ENCODING: &[Param] = &[
    Param::new("string", ParamType::String),
    Param::new("encodings", ParamType::ArrayOrString)
        .nullable()
        .optional(),
    Param::new("strict", ParamType::Bool).optional(),
];

/// `mb_detect_encoding(string $string, array|string|null $encodings = null,
/// bool $strict = false): string|false`
fn mb_detect_encoding(ctx: &mut dyn NativeEnv, a: &[Value]) -> NativeResult {
    let candidates = encoding_list(ctx, args::value(a, 1), "mb_detect_encoding", 2, "encodings")?;
    let strict = args::bool(a, 2).unwrap_or(false);
    Ok(guess(args::bytes(a, 0), &candidates, strict)
        .map_or(Value::Bool(false), |encoding| Value::from(encoding.name())))
}

/// The bitmap of code points PHP considers rare in real text, one bit each,
/// from php-src's `rare_cp_bitvec.h`.
const RARE: &[u8] = include_bytes!("../data/rare.bin");

/// PHP's guess: the candidate under which the string looks least unusual.
/// Each character costs a penalty, invalid sequences most; candidates
/// later in the list cost up to 30 percent more. Strict mode rules out
/// candidates the string is invalid in.
pub fn guess(bytes: &[u8], candidates: &[Encoding], strict: bool) -> Option<Encoding> {
    let penalty = |point: u32| match point {
        BAD => 1000,
        0x10000.. => 40,
        0x21..=0x2F => 6,
        _ if RARE[point as usize / 8] & (1 << (point % 8)) != 0 => 30,
        _ => 1,
    };
    candidates
        .iter()
        .enumerate()
        .filter_map(|(index, &encoding)| {
            let points = decode(bytes, encoding);
            if strict && points.contains(&BAD) {
                return None;
            }
            let score: usize = points.into_iter().map(penalty).sum();
            let position = 1.0 + 0.3 * index as f64 / candidates.len() as f64;
            Some((encoding, (score as f64 * position) as usize))
        })
        .min_by_key(|&(_, score)| score)
        .map(|(encoding, _)| encoding)
}

const MB_DETECT_ORDER: &[Param] = &[Param::new("encoding", ParamType::ArrayOrString)
    .nullable()
    .optional()];

/// `mb_detect_order(array|string|null $encoding = null): array|bool`: the
/// candidates `mb_detect_encoding` and `"auto"` mean.
fn mb_detect_order(ctx: &mut dyn NativeEnv, a: &[Value]) -> NativeResult {
    if args::value(a, 0).is_null() {
        let order = &ctx.state().slot_or_default::<Settings>().detect;
        return Ok(crate::names::list(
            order.iter().map(|encoding| Value::from(encoding.name())),
        ));
    }
    let order = encoding_list(ctx, args::value(a, 0), "mb_detect_order", 1, "encoding")?;
    ctx.state().slot_or_default::<Settings>().detect = order;
    Ok(Value::Bool(true))
}

const MB_CONVERT_VARIABLES: &[Param] = &[
    Param::new("to_encoding", ParamType::String),
    Param::new("from_encoding", ParamType::ArrayOrString),
    Param::new("var", ParamType::Mixed).nullable().by_ref(),
    Param::new("vars", ParamType::Mixed)
        .nullable()
        .optional()
        .by_ref()
        .variadic(),
];

/// `mb_convert_variables(string $to_encoding, array|string $from_encoding,
/// mixed &$var, mixed &...$vars): string|false`: one source encoding is
/// guessed from all the strings together, and returned.
fn mb_convert_variables(ctx: &mut dyn NativeEnv, a: &[Value]) -> NativeResult {
    let to = encoding::resolve(
        &String::from_utf8_lossy(args::bytes(a, 0)),
        "mb_convert_variables",
        1,
        "to_encoding",
    )?;
    let candidates = encoding_list(
        ctx,
        args::value(a, 1),
        "mb_convert_variables",
        2,
        "from_encoding",
    )?;
    let mut combined = Vec::new();
    for variable in &a[2..] {
        let Ok(strings) = walk::strings(variable.clone()) else {
            ctx.warning("mb_convert_variables(): Cannot handle recursive references".into());
            return Ok(Value::Bool(false));
        };
        for string in strings.values {
            combined.extend_from_slice(string.as_bytes());
        }
    }
    let Some(from) = guess(&combined, &candidates, false) else {
        return Ok(Value::Bool(false));
    };
    for index in 2..a.len() {
        if let Some(cell) = args::reference(a, index) {
            convert_variable(ctx, cell, to, from);
        }
    }
    Ok(Value::from(from.name()))
}

/// An array taken out of its place while [`convert_variable`] changes it.
struct OpenArray {
    array: Shared<PhpArray>,
    /// Where the walk goes on.
    next: usize,
    /// The reference to put it back in. Without one it goes to the element
    /// of the array opened before it that the walk was at.
    reference: Option<Shared<RefCell<Value>>>,
}

/// Converts the strings of a variable where they are. An element that is a
/// reference to a string becomes a string of its own; every other element
/// stays what it was, and an array behind a reference changes for all that
/// refer to it:
///
/// ```php
/// $name = "\xE9";
/// $count = 1;
/// $list = [&$name, &$count];
/// mb_convert_variables('UTF-8', 'ISO-8859-1', $list);
/// // $list[0] is "é" and $name still "\xE9"; $list[1] still refers to $count
/// ```
///
/// The caller made sure that nothing contains itself. No PHP code runs here,
/// so nothing sees the places whose array is taken out.
fn convert_variable(
    ctx: &mut dyn NativeEnv,
    variable: &Shared<RefCell<Value>>,
    to: Encoding,
    from: Encoding,
) {
    let mut convert = |bytes: &[u8]| Value::from(encode_result(ctx, &decode(bytes, from), to));
    let taken = std::mem::take(&mut *variable.borrow_mut());
    let array = match taken {
        Value::Array(array) => array,
        other => {
            let converted = string_bytes(&other).map(&mut convert);
            *variable.borrow_mut() = converted.unwrap_or(other);
            return;
        }
    };
    let mut open = vec![OpenArray {
        array,
        next: 0,
        reference: Some(variable.clone()),
    }];
    while let Some(current) = open.last_mut() {
        let array = PhpArray::separate(&mut current.array);
        let Some(position) = array.live_from(current.next) else {
            let done = open.pop().expect("the array just walked is open");
            let value = Value::Array(done.array);
            if let Some(reference) = done.reference {
                *reference.borrow_mut() = value;
            } else if let Some(outer) = open.last_mut()
                && let Some((_, element)) =
                    PhpArray::separate(&mut outer.array).entry_at_mut(outer.next - 1)
            {
                *element = value;
            }
            continue;
        };
        current.next = position + 1;
        let Some((_, element)) = array.entry_at_mut(position) else {
            continue;
        };
        let converted = string_bytes(&element.deref()).map(&mut convert);
        if let Some(converted) = converted {
            *element = converted;
            continue;
        }
        if !matches!(&*element.deref(), Value::Array(_)) {
            continue;
        }
        let reference = match element {
            Value::Reference(cell) => Some(cell.clone()),
            _ => None,
        };
        let taken = match &reference {
            Some(cell) => std::mem::take(&mut *cell.borrow_mut()),
            None => std::mem::take(element),
        };
        if let Value::Array(array) = taken {
            open.push(OpenArray {
                array,
                next: 0,
                reference,
            });
        }
    }
}

fn string_bytes(value: &Value) -> Option<&[u8]> {
    match value {
        Value::InternedStr(string) => Some(string.as_bytes()),
        Value::String(string) => Some(string.as_bytes()),
        _ => None,
    }
}

/// An encoding list as PHP accepts it: an array of names, or names separated
/// by commas, where `"auto"` stands for the detect order. Null is the detect
/// order itself.
fn encoding_list(
    ctx: &mut dyn NativeEnv,
    value: &Value,
    function: &str,
    number: usize,
    parameter: &str,
) -> Result<Vec<Encoding>, NativeError> {
    let detect_order = ctx.state().slot_or_default::<Settings>().detect.clone();
    let names: Vec<String> = match value {
        Value::Null => return Ok(detect_order),
        Value::Array(array) => array
            .iter()
            .map(|(_, name)| crate::string_of(name))
            .collect(),
        Value::InternedStr(names) => names
            .to_string_lossy()
            .split(',')
            .map(str::to_owned)
            .collect(),
        Value::String(names) => names
            .to_string_lossy()
            .split(',')
            .map(str::to_owned)
            .collect(),
        _ => Vec::new(),
    };
    let mut list = Vec::new();
    for name in &names {
        let name = name.trim();
        if name.eq_ignore_ascii_case("auto") {
            list.extend_from_slice(&detect_order);
        } else if let Some(encoding) = Encoding::find(name) {
            list.push(encoding);
        } else if !name.is_empty() {
            return Err(NativeError::value_error(format!(
                "{function}(): Argument #{number} (${parameter}) \
                 contains invalid encoding \"{name}\""
            )));
        }
    }
    if list.is_empty() {
        return Err(NativeError::value_error(format!(
            "{function}(): Argument #{number} (${parameter}) must specify at least one encoding"
        )));
    }
    Ok(list)
}
