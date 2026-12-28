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
use phera_extension_api::value::Shared;
use phera_extension_api::{ArrayKey, NativeResult, PhpArray, StrRef, Value, args};
use std::cell::RefCell;

/// A PHP list of `values`.
pub(crate) fn list(values: impl IntoIterator<Item = Value>) -> Value {
    let values = values.into_iter();
    let (capacity, _) = values.size_hint();
    Value::from(PhpArray::from_values(values, capacity))
}

/// Writes `value` into the by-reference argument at `index`, if the
/// caller passed one.
pub(crate) fn assign(arguments: &[impl args::Slot], index: usize, value: Value) {
    if let Some(reference) = args::reference(arguments, index) {
        *reference.borrow_mut() = value;
    }
}

/// A raw subject has no PHP owner. Preserve sharing when the caller has one.
#[derive(Clone, Copy)]
pub(crate) struct Subject<'a> {
    pub bytes: &'a [u8],
    pub owner: Option<StrRef<'a>>,
}

impl<'a> From<StrRef<'a>> for Subject<'a> {
    fn from(owner: StrRef<'a>) -> Self {
        Self {
            bytes: owner.as_bytes(),
            owner: Some(owner),
        }
    }
}

/// One group as PHP shows it: its text (`""`, or null with
/// `PREG_UNMATCHED_AS_NULL`, when it did not take part), or with
/// `PREG_OFFSET_CAPTURE` the pair `[text, offset]`, the offset -1 then.
pub(crate) fn captured<'a>(
    subject: impl Into<Subject<'a>>,
    span: Option<(usize, usize)>,
    flags: CaptureFlags,
) -> Value {
    let subject = subject.into();
    let value = match span {
        Some((0, end)) if end == subject.bytes.len() => subject
            .owner
            .map_or_else(|| Value::from(subject.bytes), StrRef::to_value),
        Some((start, end)) => Value::from(&subject.bytes[start..end]),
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
    Value::from(row_array(subject.into(), locations, compiled, flags, mark))
}

/// [`row_from_locations`] before it becomes a value, so that `preg_match`
/// can store it in the allocation of the `$matches` array it replaces.
pub(crate) fn row_array(
    subject: Subject<'_>,
    locations: &CaptureLocations,
    compiled: &Compiled,
    flags: CaptureFlags,
    mark: Option<&[u8]>,
) -> PhpArray {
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
        return PhpArray::from_values(
            (0..length).map(|index| captured(subject, locations.get(index), flags)),
            length,
        );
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
    result
}

/// Stores `array` as the new value of a `$matches` argument. When the old
/// value is an array that nothing else shares (the `$matches` of the
/// previous call, in a loop), the new one takes over its allocation. The
/// old elements are released at the same point as by a plain assignment.
pub(crate) fn store(cell: &RefCell<Value>, array: PhpArray) {
    if array.is_empty() {
        drop(cell.replace(Value::empty_array()));
        return;
    }
    let mut slot = cell.borrow_mut();
    if let Value::Array(existing) = &mut *slot
        && let Some(existing) = Shared::get_mut(existing)
    {
        let old = std::mem::replace(existing, array);
        drop(slot);
        drop(old);
    } else {
        let old = std::mem::replace(&mut *slot, Value::from(array));
        drop(slot);
        drop(old);
    }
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
    let column = |index: usize| {
        if spans.is_empty() {
            return Value::empty_array();
        }
        list(
            spans
                .chunks_exact(names.len())
                .map(|row| captured(subject, row[index], flags)),
        )
    };
    // Without aliases or marks, the outer table is a dense list too.
    if compiled.named_groups == 0 && marks.is_empty() {
        return list((0..names.len()).map(column));
    }
    let capacity = names.len() + compiled.named_groups + usize::from(!marks.is_empty());
    let mut result = PhpArray::with_map_capacity(capacity);
    for (index, name) in names.iter().enumerate() {
        let column = column(index);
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
    arguments: &[impl args::Slot],
    index: usize,
    count: usize,
    result: Value,
) -> NativeResult {
    assign(arguments, index, Value::Int(count as i64));
    Ok(result)
}
