//! `str_replace("fox", "cat", "the fox")` is `"the cat"`.

use phera_extension_api::{
    Context, FunctionEntry, LocalFuture, NativeError, NativeResult, Param, ParamType, PhpArray,
    PhpString, Value, args, finish_now,
};

use super::{CaseSensitivity, check_size};
use crate::arguments::stringify;

pub(super) const FUNCTIONS: &[FunctionEntry] = &[STR_REPLACE, STR_IREPLACE];

pub(super) fn register_sync_selectors(registry: &mut phera_extension_api::Registry) {
    registry.register_sync_selector("str_replace", |slots| {
        if string_window(slots) {
            return Some(replace_strings);
        }
        plain_window(slots).then_some(replace_plain)
    });
    registry.register_sync_selector("str_ireplace", |slots| {
        if string_window(slots) {
            return Some(ireplace_strings);
        }
        plain_window(slots).then_some(ireplace_plain)
    });
}

/// Arrays without objects: `str_replace(['-', '_'], ' ', $value)` calls no
/// `__toString()`.
fn plain_window(slots: &[Option<Value>]) -> bool {
    slots.len() == 3
        && slots.iter().all(|slot| match slot {
            Some(Value::Array(array)) => array
                .values()
                .all(|value| !matches!(value, Value::Object(_) | Value::Reference(_))),
            Some(Value::InternedStr(_) | Value::String(_)) => true,
            _ => false,
        })
}

fn replace_plain(context: &mut dyn Context, arguments: &[Value]) -> NativeResult {
    let name = "str_replace";
    let replaced = replace_with(context, arguments, name, CaseSensitivity::Sensitive);
    finish_now(replaced).map_err(|error| context.native_call_error(name, arguments, error))
}

fn ireplace_plain(context: &mut dyn Context, arguments: &[Value]) -> NativeResult {
    let name = "str_ireplace";
    let replaced = replace_with(context, arguments, name, CaseSensitivity::Insensitive);
    finish_now(replaced).map_err(|error| context.native_call_error(name, arguments, error))
}

fn string_window(slots: &[Option<Value>]) -> bool {
    matches!(
        slots,
        [
            Some(Value::InternedStr(_) | Value::String(_)),
            Some(Value::InternedStr(_) | Value::String(_)),
            Some(Value::InternedStr(_) | Value::String(_))
        ]
    )
}

fn replace_strings(_: &mut dyn Context, arguments: &[Value]) -> NativeResult {
    replace_string_subject(arguments, CaseSensitivity::Sensitive)
}

fn ireplace_strings(_: &mut dyn Context, arguments: &[Value]) -> NativeResult {
    replace_string_subject(arguments, CaseSensitivity::Insensitive)
}

fn replace_string_subject(arguments: &[Value], case: CaseSensitivity) -> NativeResult {
    let [search, replace, subject_val] = arguments else {
        return Err(NativeError::error("Invalid string replacement arguments"));
    };
    let (Some(needle), Some(replacement), Some(subject)) = (
        search.as_str_bytes(),
        replace.as_str_bytes(),
        subject_val.as_str_bytes(),
    ) else {
        return Err(NativeError::error("Invalid string replacement arguments"));
    };
    if needle.is_empty() || subject.is_empty() {
        return Ok(subject_val.clone());
    }
    let replaced = match case {
        CaseSensitivity::Sensitive => replace_one(needle, replacement, subject, &mut 0)?,
        CaseSensitivity::Insensitive => replace_all(case, &mut 0, subject, needle, replacement)?,
    };
    Ok(replaced.map_or_else(|| subject_val.clone(), Value::from))
}

/// `str_replace(array|string $search, array|string $replace,
/// string|array $subject, &$count = null): string|array`
///
/// With arrays, each search string is replaced in turn, in the result of
/// the one before, so a replacement can be replaced again by a later
/// search. A missing replacement is the empty string. An array subject is
/// replaced in value by value, keeping its keys.
///
/// ```php
/// str_replace("fox", "cat", "the fox");      // "the cat"
/// str_replace(["a", "b"], ["b", "c"], "ab"); // "cc"
/// str_replace("a", "x", ["k" => "aa"], $n);  // ["k" => "xx"], and $n is 2
/// ```
const STR_REPLACE: FunctionEntry = FunctionEntry::asynchronous(
    "str_replace",
    &[
        Param::new("search", ParamType::ArrayOrString),
        Param::new("replace", ParamType::ArrayOrString),
        Param::new("subject", ParamType::ArrayOrString),
        Param::new("count", ParamType::Mixed).by_ref().optional(),
    ],
    str_replace,
);

fn str_replace(context: &mut dyn Context, arguments: Vec<Value>) -> LocalFuture<'_, NativeResult> {
    Box::pin(async move {
        replace_with(
            context,
            &arguments,
            "str_replace",
            CaseSensitivity::Sensitive,
        )
        .await
        .map_err(|error| context.native_call_error("str_replace", &arguments, error))
    })
}

/// `str_ireplace()`, `str_replace()` finding the search strings in any
/// ASCII case.
///
/// ```php
/// str_ireplace("FOX", "cat", "the Fox"); // "the cat"
/// ```
const STR_IREPLACE: FunctionEntry = FunctionEntry::asynchronous(
    "str_ireplace",
    &[
        Param::new("search", ParamType::ArrayOrString),
        Param::new("replace", ParamType::ArrayOrString),
        Param::new("subject", ParamType::ArrayOrString),
        Param::new("count", ParamType::Mixed).by_ref().optional(),
    ],
    str_ireplace,
);

fn str_ireplace(context: &mut dyn Context, arguments: Vec<Value>) -> LocalFuture<'_, NativeResult> {
    Box::pin(async move {
        replace_with(
            context,
            &arguments,
            "str_ireplace",
            CaseSensitivity::Insensitive,
        )
        .await
        .map_err(|error| context.native_call_error("str_ireplace", &arguments, error))
    })
}

async fn replace_with(
    context: &mut dyn Context,
    arguments: &[Value],
    function: &str,
    case: CaseSensitivity,
) -> NativeResult {
    let search = args::value(arguments, 0);
    let replace = args::value(arguments, 1);
    if !search.is_array() && replace.is_array() {
        return Err(NativeError::type_error(format!(
            "{function}(): Argument #2 ($replace) must be of type string \
             when argument #1 ($search) is a string"
        )));
    }
    let mut replacer = Replacer {
        search,
        replace,
        case,
        count: 0,
    };
    let result = replacer.subjects(context, args::value(arguments, 2)).await;
    if let Some(count) = args::reference(arguments, 3) {
        *count.borrow_mut() = Value::Int(replacer.count);
    }
    result
}

struct Replacer<'a> {
    search: &'a Value,
    replace: &'a Value,
    case: CaseSensitivity,
    count: i64,
}

impl Replacer<'_> {
    async fn subjects(&mut self, context: &mut dyn Context, subject: &Value) -> NativeResult {
        if let Value::Array(subjects) = subject {
            let mut result = PhpArray::new();
            for (key, subject) in subjects.iter() {
                let subject = stringify(context, subject).await?;
                let value = self.replace_subject(context, subject).await?;
                result.insert(key, Value::String(value));
            }
            Ok(Value::from(result))
        } else {
            let subject = stringify(context, subject).await?;
            Ok(Value::String(self.replace_subject(context, subject).await?))
        }
    }

    /// Convert array elements for each subject independently. A replacement
    /// may have side effects even when the corresponding search does not match.
    async fn replace_subject(
        &mut self,
        context: &mut dyn Context,
        mut subject: PhpString,
    ) -> Result<PhpString, NativeError> {
        if subject.is_empty() {
            return Ok(subject);
        }
        if let Value::Array(search) = self.search {
            let mut replacements = match self.replace {
                Value::Array(array) => Some(array.values()),
                _ => None,
            };
            for term in search.values() {
                let needle = stringify(context, term).await?;
                let replacement = match &mut replacements {
                    Some(values) => values.next(),
                    None => Some(self.replace),
                };
                let replacement = match replacement {
                    Some(value) => stringify(context, value).await?,
                    None => PhpString::from(""),
                };
                if !needle.is_empty()
                    && let Some(replaced) = replace_all(
                        self.case,
                        &mut self.count,
                        subject.as_bytes(),
                        &needle,
                        replacement.as_bytes(),
                    )?
                {
                    subject = replaced;
                }
            }
        } else {
            let needle = stringify(context, self.search).await?;
            let replacement = stringify(context, self.replace).await?;
            if !needle.is_empty()
                && let Some(replaced) = replace_all(
                    self.case,
                    &mut self.count,
                    subject.as_bytes(),
                    &needle,
                    replacement.as_bytes(),
                )?
            {
                subject = replaced;
            }
        }
        Ok(subject)
    }
}

pub fn replace_one(
    needle: &[u8],
    replacement: &[u8],
    subject: &[u8],
    count: &mut i64,
) -> Result<Option<PhpString>, NativeError> {
    replace_all(
        CaseSensitivity::Sensitive,
        count,
        subject,
        needle,
        replacement,
    )
}

/// The subject with every `needle` replaced, or `None` when there is
/// none, so an unchanged subject keeps sharing its bytes.
fn replace_all(
    case: CaseSensitivity,
    count: &mut i64,
    subject: &[u8],
    needle: &[u8],
    replacement: &[u8],
) -> Result<Option<PhpString>, NativeError> {
    if needle.is_empty() {
        return Ok(None);
    }
    if let (CaseSensitivity::Sensitive, [needle], [replacement]) = (case, needle, replacement) {
        let Some(first) = subject.iter().position(|byte| byte == needle) else {
            return Ok(None);
        };
        check_size(subject.len())?;
        let mut result = PhpString::from(subject);
        for byte in &mut result.make_mut_bytes()[first..] {
            if byte == needle {
                *byte = *replacement;
                *count += 1;
            }
        }
        return Ok(Some(result));
    }
    let mut result = phera_extension_api::value::StringBuilder::new();
    let mut rest = subject;
    while let Some(position) = case.find(rest, needle) {
        check_size(
            result
                .len()
                .saturating_add(position)
                .saturating_add(replacement.len()),
        )?;
        result.push(&rest[..position]);
        result.push(replacement);
        rest = &rest[position + needle.len()..];
        *count += 1;
    }
    if rest.len() == subject.len() {
        return Ok(None);
    }
    check_size(result.len().saturating_add(rest.len()))?;
    result.push(rest);
    Ok(Some(result.finish()))
}
