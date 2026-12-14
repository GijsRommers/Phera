//! Building `$matches` from the spans of each match.
//!
//! ```php
//! preg_match('/(?<word>a)(b)?/', 'a', $m);
//! // $m = [0 => 'a', 'word' => 'a', 1 => 'a']: a named group is there by
//! // name and by number, and the trailing group 2, unmatched, is left out
//! ```

use crate::compile::Compiled;
use crate::flags::CaptureFlags;
use crate::scan::matched_groups;
use pcre2::bytes::CaptureLocations;
use phera_extension_api::{ArrayKey, NativeResult, PhpArray, StrRef, Value, args};

/// A PHP list of `values`.
pub(crate) fn list(values: impl IntoIterator<Item = Value>) -> Value {
    let values = values.into_iter();
    let (capacity, _) = values.size_hint();
    Value::from(PhpArray::from_values(values, capacity))
}

/// Writes `value` into the by-reference argument at `index`, if the
/// caller passed one.
pub(crate) fn assign(arguments: &[Value], index: usize, value: Value) {
    if let Some(reference) = args::reference(arguments, index) {
        *reference.borrow_mut() = value;
    }
}

/// One group as PHP shows it: its text (`""`, or null with
/// `PREG_UNMATCHED_AS_NULL`, when it did not take part), or with
/// `PREG_OFFSET_CAPTURE` the pair `[text, offset]`, the offset -1 then.
pub(crate) fn captured(
    subject: StrRef<'_>,
    span: Option<(usize, usize)>,
    flags: CaptureFlags,
) -> Value {
    let value = match span {
        Some((start, end)) => subject.slice(start..end),
        None if flags.unmatched_null => Value::Null,
        None => Value::interned(b""),
    };
    if flags.offsets {
        list([
            value,
            Value::Int(span.map_or(-1, |(start, _)| start as i64)),
        ])
    } else {
        value
    }
}

/// A short token enclosed by one capturing group produces [token, token].
/// Keep only immutable, packed rows in this request. A caller that changes
/// either slot or takes a reference separates the row through ordinary COW.
/// Neither the PCRE locations nor the subject survive the call.
#[derive(Default)]
pub(crate) struct CapturePairs([Option<std::rc::Rc<PhpArray>>; 32]);
phera_extension_api::state_slot!(CapturePairs);

impl CapturePairs {
    pub(crate) fn row(&mut self, token: &[u8]) -> Value {
        let slot = &mut self.0[phera_extension_api::value::byte_hash(token) as usize & 31];
        if let Some(row) = slot
            && row.get_int(0).and_then(Value::as_str_bytes) == Some(token)
        {
            return Value::Array(row.clone());
        }
        let value = Value::from(token);
        let row = std::rc::Rc::new(PhpArray::from_values([value.clone(), value], 2));
        *slot = Some(row.clone());
        Value::Array(row)
    }
}

/// One match: each group by number, and a named group by its name too.
/// Trailing groups that did not take part are left out, unless
/// `PREG_UNMATCHED_AS_NULL`.
pub(crate) fn row_from_locations(
    subject: StrRef<'_>,
    locations: &CaptureLocations,
    compiled: &Compiled,
    flags: CaptureFlags,
    mark: Option<&[u8]>,
) -> Value {
    let length = if flags.unmatched_null {
        locations.len()
    } else {
        matched_groups(locations)
    };
    let names = &compiled.names[..length];
    let named = if compiled.named_groups == 0 {
        0
    } else {
        names.iter().flatten().count()
    };
    if named == 0 && mark.is_none() {
        // A single enclosing group often covers the entire match. Compare
        // PCRE's byte ranges before building either string. Both slots can
        // share the immutable value until a PHP write separates them.
        if length == 2 && !flags.offsets && locations.get(0) == locations.get(1) {
            let value = captured(subject, locations.get(0), flags);
            return list([value.clone(), value]);
        }
        return list((0..length).map(|index| captured(subject, locations.get(index), flags)));
    }
    let mut result = PhpArray::with_map_capacity(length + named + usize::from(mark.is_some()));
    for (index, key) in names.iter().enumerate() {
        let span = locations.get(index);
        let value = captured(subject, span, flags);
        if let Some(key) = key {
            // With /J two groups may share a name; one that did not take
            // part does not overwrite one that did.
            if span.is_some() || !result.contains_key(key) {
                result.insert(key.clone(), value.clone());
            }
        }
        result.insert_int(index as i64, value);
    }
    if let Some(name) = mark {
        result.insert(ArrayKey::str("MARK"), Value::from(name));
    }
    Value::from(result)
}

/// Pattern order transposes the capture spans into columns, including the
/// empty columns when there were no matches.
pub(crate) fn pattern_table(
    subject: StrRef<'_>,
    spans: &[Option<(usize, usize)>],
    marks: &[(usize, &[u8])],
    compiled: &Compiled,
    flags: CaptureFlags,
) -> Value {
    let names = &compiled.names;
    let capacity = names.len() + compiled.named_groups + usize::from(!marks.is_empty());
    let mut result = if compiled.named_groups == 0 && marks.is_empty() {
        PhpArray::with_capacity(capacity)
    } else {
        PhpArray::with_map_capacity(capacity)
    };
    let rows = spans.chunks_exact(names.len());
    for (index, name) in names.iter().enumerate() {
        let column = list(rows.clone().map(|row| captured(subject, row[index], flags)));
        if let Some(key) = name {
            result.insert(key.clone(), column.clone());
        }
        result.insert_int(index as i64, column);
    }
    if !marks.is_empty() {
        let column: PhpArray = marks
            .iter()
            .map(|&(index, mark)| (ArrayKey::Int(index as i64), Value::from(mark)))
            .collect();
        result.insert(ArrayKey::str("MARK"), Value::from(column));
    }
    Value::from(result)
}

/// Writes `$count` into the argument at `index` and returns `result`.
pub(crate) fn finish(
    arguments: &[Value],
    index: usize,
    count: usize,
    result: Value,
) -> NativeResult {
    assign(arguments, index, Value::Int(count as i64));
    Ok(result)
}
