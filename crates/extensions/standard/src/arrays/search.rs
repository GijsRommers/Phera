//! Ordered membership and search. `array_search("b", ["x" => "b"])` returns `"x"`.

use phera_extension_api::Flag;
use phera_extension_api::value::{
    NoDiagnostics, NumVal, is_numeric, loose_equals, parse_numeric, strict_equals,
};
use phera_extension_api::{
    Context, DependsOn, FunctionEntry, LocalFuture, NativeError, NativeResult, Param, ParamType,
    PhpArray, Registry, Value, args,
};

use crate::arguments::required_array;

pub(super) fn register_sync_selectors(registry: &mut Registry) {
    registry.register_sync_selector("in_array", |slots| {
        can_search_sync(slots).then_some(in_array_sync)
    });
    registry.register_sync_selector("array_search", |slots| {
        can_search_sync(slots).then_some(array_search_sync)
    });
    registry.register_quiet("array_search", |_, slots| {
        let [Some(needle), Some(Value::Array(array)), rest @ ..] = slots else {
            return None;
        };
        match rest {
            [Some(Value::Boolean(Flag::True))] => {
                let key = array.strict_scalar_search(needle)?;
                Some(key.map_or(Value::Bool(false), Value::from))
            }
            [] | [Some(Value::Boolean(Flag::False))] => loose_scalar_search(needle, array),
            _ => None,
        }
    });
}

/// Compare in the argument window until a match or a comparison that can
/// invoke PHP. A decline follows only effect-free mismatches, so the
/// ordinary handler can restart at the beginning.
fn loose_scalar_search(needle: &Value, array: &PhpArray) -> Option<Value> {
    if let Value::Int(left) = needle {
        return first_matching_key(array, |right| match right {
            Value::Int(n) => Some(left == n),
            _ => mixed_scalar_match(needle, right),
        });
    }
    let bytes = needle.as_str_bytes()?;
    // Two strings can compare numerically only if both are numeric.
    if is_numeric(bytes) {
        return None;
    }
    first_matching_key(array, |right| match right.as_str_bytes() {
        Some(other) => Some(bytes == other),
        None => mixed_scalar_match(needle, right),
    })
}

/// A late change of type need not replay the prefix. With an integer or
/// string needle there is no recursive array comparison, and only an
/// object can run PHP or emit a diagnostic. Check through aliases first.
fn mixed_scalar_match(needle: &Value, right: &Value) -> Option<bool> {
    let right = right.try_deref().ok()?;
    if matches!(&*right, Value::Object(_)) {
        return None;
    }
    Some(matches!(
        loose_equals(needle, &right, &mut NoDiagnostics).ok()?,
        Value::Boolean(Flag::True)
    ))
}

fn first_matching_key(array: &PhpArray, matches: impl Fn(&Value) -> Option<bool>) -> Option<Value> {
    // Read values only. Keep the physical position across holes and
    // materialize a key only for the first match.
    let mut start = 0;
    while let Some((slot, value)) = array.live_value(start) {
        if matches(value)? {
            return Some(Value::from(array.entry_at(slot)?.0));
        }
        start = slot + 1;
    }
    Some(Value::Bool(false))
}

fn can_search_sync(slots: &[Option<Value>]) -> bool {
    if matches!(slots.get(2), Some(Some(Value::Boolean(Flag::True)))) {
        return true;
    }
    let [Some(needle), Some(Value::Array(haystack)), ..] = slots else {
        return false;
    };
    can_search_loose(needle, haystack)
}

/// Check before either loose search. Strict comparison never invokes PHP.
pub fn can_search_loose(needle: &Value, haystack: &PhpArray) -> bool {
    if matches!(needle, Value::Object(_) | Value::Reference(_)) {
        return false;
    }
    haystack.values().all(|value| match value {
        Value::Object(_) | Value::Reference(_) => false,
        Value::Array(_) => !matches!(needle, Value::Array(_)),
        _ => true,
    })
}

fn plainly_non_numeric(bytes: &[u8]) -> bool {
    // A numeric string starts with whitespace, a sign, a dot or a digit.
    bytes.first().is_none_or(|first| *first > b'9')
}

fn in_array_sync(context: &mut dyn Context, arguments: &[Value]) -> NativeResult {
    contains(
        &arguments[0],
        required_array(arguments, 1),
        args::bool(arguments, 2).unwrap_or(false),
        context.diagnostics(),
    )
    .map(Value::Bool)
}

/// Loose comparison requires scalar-safe operands. Dispatch objects and recursive comparisons through the VM.
pub fn contains(
    needle: &Value,
    array: &PhpArray,
    strict: bool,
    diagnostics: &mut dyn phera_extension_api::Diagnostics,
) -> Result<bool, NativeError> {
    if strict && let Some(key) = array.strict_scalar_search(needle) {
        return Ok(key.is_some());
    }
    let equality = Equality::new(needle, strict);
    for value in array.values() {
        if equality.equal_sync(diagnostics, value)? {
            return Ok(true);
        }
    }
    Ok(false)
}

fn array_search_sync(context: &mut dyn Context, arguments: &[Value]) -> NativeResult {
    search(
        &arguments[0],
        required_array(arguments, 1),
        args::bool(arguments, 2).unwrap_or(false),
        context.diagnostics(),
    )
    .map(|key| key.map_or(Value::Bool(false), Value::from))
}

/// Loose comparison requires scalar-safe operands. Dispatch objects and recursive comparisons through the VM.
pub fn search(
    needle: &Value,
    array: &PhpArray,
    strict: bool,
    diagnostics: &mut dyn phera_extension_api::Diagnostics,
) -> Result<Option<phera_extension_api::ArrayKey>, NativeError> {
    if strict && let Some(key) = array.strict_scalar_search(needle) {
        return Ok(key);
    }
    let equality = Equality::new(needle, strict);
    let mut start = 0;
    while let Some((slot, value)) = array.live_value(start) {
        if equality.equal_sync(diagnostics, value)? {
            return Ok(array.entry_at(slot).map(|(key, _)| key));
        }
        start = slot + 1;
    }
    Ok(None)
}

/// Keep the filter on the left, including recursive comparisons. Parse a
/// numeric string once for all comparisons against integer elements. String
/// pairs still need PHP's overflow and byte comparison rules.
pub(super) struct Equality<'a> {
    needle: &'a Value,
    strict: bool,
    number: Option<NumVal>,
}

impl<'a> Equality<'a> {
    pub(super) fn new(needle: &'a Value, strict: bool) -> Self {
        let number = match needle {
            Value::Int(i) => Some(NumVal::Int(*i)),
            _ if !strict => needle
                .as_str_bytes()
                .filter(|s| !plainly_non_numeric(s))
                .map(parse_numeric)
                .filter(|parsed| parsed.exact)
                .and_then(|parsed| parsed.value),
            _ => None,
        };
        Self {
            needle,
            strict,
            number,
        }
    }

    pub(super) async fn equal(
        &self,
        context: &mut dyn Context,
        right: &Value,
    ) -> Result<bool, NativeError> {
        if !self.strict && super::ordering::needs_context_comparison(self.needle, right) {
            return Ok(context.compare(self.needle, right).await? == 0);
        }
        self.equal_sync(context.diagnostics(), right)
    }

    fn equal_sync(
        &self,
        diagnostics: &mut dyn phera_extension_api::Diagnostics,
        right: &Value,
    ) -> Result<bool, NativeError> {
        if let (Some(number), Value::Int(value)) = (self.number, right) {
            return Ok(match number {
                NumVal::Int(i) => i == *value,
                NumVal::Float(f) => f == *value as f64,
            });
        }
        let left = self.needle;
        if let (Some(left), Some(right)) = (left.str_ref(), right.str_ref())
            && (self.strict
                || plainly_non_numeric(left.as_bytes())
                || plainly_non_numeric(right.as_bytes()))
        {
            return Ok(left == right);
        }
        let compare = if self.strict {
            strict_equals
        } else {
            loose_equals
        };
        Ok(matches!(
            compare(left, right, diagnostics)?,
            Value::Boolean(Flag::True)
        ))
    }
}

/// `in_array(mixed $needle, array $haystack, bool $strict = false): bool`
///
/// ```php
/// in_array("1e1", [10]);       // true: "1e1" == 10
/// in_array("1e1", [10], true); // false
/// ```
pub(super) const IN_ARRAY: FunctionEntry = FunctionEntry::asynchronous(
    "in_array",
    &[
        Param::new("needle", ParamType::Mixed),
        Param::new("haystack", ParamType::Array),
        Param::new("strict", ParamType::Bool).optional(),
    ],
    in_array,
)
.depends_on(DependsOn::Arguments);

fn in_array(context: &mut dyn Context, arguments: Vec<Value>) -> LocalFuture<'_, NativeResult> {
    Box::pin(async move {
        let equality = Equality::new(&arguments[0], args::bool(&arguments, 2).unwrap_or(false));
        for value in required_array(&arguments, 1).values() {
            if equality.equal(context, value).await? {
                return Ok(Value::Bool(true));
            }
        }
        Ok(Value::Bool(false))
    })
}

/// `array_search(mixed $needle, array $haystack, bool $strict = false):
/// int|string|false`, the first key whose value equals the needle.
///
/// ```php
/// array_search("b", ["x" => "a", "y" => "b"]); // "y"
/// array_search("c", ["a"]);                    // false
/// ```
pub(super) const ARRAY_SEARCH: FunctionEntry = FunctionEntry::asynchronous(
    "array_search",
    &[
        Param::new("needle", ParamType::Mixed),
        Param::new("haystack", ParamType::Array),
        Param::new("strict", ParamType::Bool).optional(),
    ],
    array_search,
);

fn array_search(context: &mut dyn Context, arguments: Vec<Value>) -> LocalFuture<'_, NativeResult> {
    Box::pin(async move {
        let equality = Equality::new(&arguments[0], args::bool(&arguments, 2).unwrap_or(false));
        let array = required_array(&arguments, 1);
        let mut start = 0;
        while let Some((slot, value)) = array.live_value(start) {
            if equality.equal(context, value).await? {
                return Ok(Value::from(array.entry_at(slot).expect("live slot").0));
            }
            start = slot + 1;
        }
        Ok(Value::Bool(false))
    })
}
