//! Arrays as tables: `array_count_values`, `array_column` and
//! `array_chunk`.

use phera_extension_api::{
    ArrayKey, ColumnProperty, Context, FunctionEntry, InPlace, LocalFuture, NativeEnv, NativeError,
    NativeResult, Param, ParamType, PhpArray, Value, args,
};

use crate::arguments::required_array;

/// These read their arguments where the caller put them.
pub(super) const IN_PLACE: &[InPlace] = &[("array_chunk", array_chunk)];

pub(super) const FUNCTIONS: &[FunctionEntry] = &[ARRAY_COUNT_VALUES, ARRAY_COLUMN, ARRAY_CHUNK];

/// `array_count_values(array $array): array`, how often each value occurs.
/// Only ints and strings can be counted; others are skipped with a warning.
///
/// ```php
/// array_count_values(["a", "b", "a", 1]); // ["a" => 2, "b" => 1, 1 => 1]
/// ```
const ARRAY_COUNT_VALUES: FunctionEntry = FunctionEntry::lean(
    "array_count_values",
    &[Param::new("array", ParamType::Array)],
    array_count_values,
);

fn array_count_values(context: &mut dyn NativeEnv, arguments: &[Value]) -> NativeResult {
    let array = required_array(arguments, 0);
    let mut result = PhpArray::with_capacity_for_key(array.len().min(8), array.values().next());
    for value in array.values() {
        if !matches!(
            &*value.deref(),
            Value::Int(_) | Value::InternedStr(_) | Value::String(_)
        ) {
            context.warning(
                "array_count_values(): Can only count string and integer values, entry skipped"
                    .into(),
            );
            continue;
        }
        let key = ArrayKey::from_value(value)?;
        let count = match result.get(&key) {
            Some(Value::Int(count)) => *count,
            _ => 0,
        };
        result.insert(key, Value::Int(count + 1));
    }
    Ok(Value::from(result))
}

/// `array_column(array $array, int|string|null $column_key, int|string|null
/// $index_key = null): array`, one column of a list of rows (arrays or
/// objects).
///
/// Rows without the column are skipped. With `$index_key`, the result is
/// keyed by that column; a row without it gets the next integer key. A null
/// column key takes whole rows.
///
/// ```php
/// $rows = [["id" => 3, "name" => "a"], ["id" => 5, "name" => "b"]];
/// array_column($rows, "name");       // ["a", "b"]
/// array_column($rows, "name", "id"); // [3 => "a", 5 => "b"]
/// array_column($rows, null, "id");   // [3 => [...], 5 => [...]]
/// ```
const ARRAY_COLUMN: FunctionEntry = FunctionEntry::asynchronous(
    "array_column",
    &[
        Param::new("array", ParamType::Array),
        Param::new("column_key", ParamType::IntOrString).nullable(),
        Param::new("index_key", ParamType::IntOrString)
            .nullable()
            .optional(),
    ],
    array_column,
);

/// Rows that are arrays run no PHP code, as `__get()` of an object does.
pub(super) fn register_sync_selectors(registry: &mut phera_extension_api::Registry) {
    registry.register_sync_selector("array_column", |slots| {
        let Some(Some(Value::Array(rows))) = slots.first() else {
            return None;
        };
        (!holds_objects(rows)).then_some(array_column_sync)
    });
}

fn holds_objects(rows: &PhpArray) -> bool {
    rows.values().any(|row| row.deref().is_object())
}

/// No index conversion can raise a diagnostic in the two-argument form
/// with an ordinary column key. Leave coercion to argument validation.
pub(super) fn register_quiet(registry: &mut phera_extension_api::Registry) {
    registry.register_quiet("array_column", |_, slots| {
        let [Some(Value::Array(rows)), Some(key)] = slots else {
            return None;
        };
        let column = match key {
            Value::Null => None,
            Value::Int(_) | Value::InternedStr(_) | Value::String(_) => {
                Some(ArrayKey::from_value(key).ok()?)
            }
            _ => return None,
        };
        (column.is_none() || !holds_objects(rows)).then(|| column_list(rows, column.as_ref()))
    });
}

fn column_list(rows: &PhpArray, column: Option<&ArrayKey>) -> Value {
    let cells = rows.values().filter_map(|row| column_value(row, column));
    Value::from(PhpArray::from_values(cells, rows.len()))
}

fn key_argument(arguments: &[Value], index: usize) -> Result<Option<ArrayKey>, NativeError> {
    match args::value(arguments, index) {
        Value::Null => Ok(None),
        key => Ok(Some(ArrayKey::from_value(key)?)),
    }
}

fn array_column(context: &mut dyn Context, arguments: Vec<Value>) -> LocalFuture<'_, NativeResult> {
    Box::pin(async move {
        let column = key_argument(&arguments, 1)?;
        let index = key_argument(&arguments, 2)?;
        let mut result = PhpArray::new();
        for row in required_array(&arguments, 0).values() {
            let Some(value) = row_value(context, row, column.as_ref()).await? else {
                continue;
            };
            let key = match &index {
                Some(index) => row_value(context, row, Some(index)).await?,
                None => None,
            };
            add_row(context, &mut result, key.as_ref(), value)?;
        }
        Ok(Value::from(result))
    })
}

/// [`column_value`] of any row, also of an object.
async fn row_value(
    context: &mut dyn Context,
    row: &Value,
    key: Option<&ArrayKey>,
) -> Result<Option<Value>, NativeError> {
    let object = match (&*row.deref(), key) {
        (Value::Object(object), Some(_)) => object.clone(),
        _ => return Ok(column_value(row, key)),
    };
    let Some(key) = key else {
        return Ok(None);
    };
    let value = match context.column_property(&object, key) {
        ColumnProperty::Stored(value) => value,
        ColumnProperty::Code(read) => read.await?,
    };
    Ok(value.map(|value| value.deref().clone()))
}

fn add_row(
    context: &mut dyn Context,
    result: &mut PhpArray,
    key: Option<&Value>,
    value: Value,
) -> Result<(), NativeError> {
    match key {
        Some(Value::Int(index)) => {
            result.insert_int(*index, value);
        }
        Some(key) => {
            result.insert(
                ArrayKey::from_value_diag(key, context.diagnostics())?,
                value,
            );
        }
        None => {
            // PHP ignores a failed next-index insertion after PHP_INT_MAX.
            if result.next_free_index() != Some(i64::MAX) || result.get_int(i64::MAX).is_none() {
                result.push(value)?;
            }
        }
    }
    Ok(())
}

fn array_column_sync(context: &mut dyn Context, arguments: &[Value]) -> NativeResult {
    let column = key_argument(arguments, 1)?;
    let index = key_argument(arguments, 2)?;
    let rows = required_array(arguments, 0);
    let Some(index) = index else {
        return Ok(column_list(rows, column.as_ref()));
    };
    let mut result = PhpArray::new();
    for row in rows.values() {
        let Some(value) = column_value(row, column.as_ref()) else {
            continue;
        };
        // Borrow ordinary index cells. Release any reference borrow before
        // converting a key that can dispatch an error handler.
        let owned;
        let key = if let Value::Array(array) = row {
            match cell(array, &index) {
                Some(key @ Value::Reference(_)) => {
                    owned = Some(key.deref().duplicate());
                    owned.as_ref()
                }
                key => key,
            }
        } else {
            owned = column_value(row, Some(&index));
            owned.as_ref()
        };
        if result.is_empty() {
            result = PhpArray::with_capacity_for_key(rows.len(), key);
        }
        add_row(context, &mut result, key, value)?;
    }
    Ok(Value::from(result))
}

#[inline]
fn cell<'a>(array: &'a PhpArray, key: &ArrayKey) -> Option<&'a Value> {
    match key {
        ArrayKey::Interned(name) => array.get_interned(name),
        ArrayKey::Int(index) => array.get_int(*index),
        ArrayKey::String(_) => array.get(key),
    }
}

/// A null column selects the row itself. Borrow ordinary cells until the
/// final copy, dereferencing only the reference cells.
fn column_value(row: &Value, key: Option<&ArrayKey>) -> Option<Value> {
    let borrowed;
    let row = if row.is_reference() {
        borrowed = row.deref();
        &*borrowed
    } else {
        row
    };
    let Some(key) = key else {
        return Some(row.duplicate());
    };
    let Value::Array(array) = row else {
        return None;
    };
    Some(cell(array, key)?.deref().duplicate())
}

/// `array_chunk(array $array, int $length, bool $preserve_keys = false):
/// array`, the entries in lists of `$length`; the last may be shorter.
///
/// ```php
/// array_chunk([1, 2, 3], 2);                 // [[1, 2], [3]]
/// array_chunk(["a" => 1, "b" => 2], 1, true); // [["a" => 1], ["b" => 2]]
/// ```
const ARRAY_CHUNK: FunctionEntry = FunctionEntry::lean(
    "array_chunk",
    &[
        Param::new("array", ParamType::Array),
        Param::new("length", ParamType::Int),
        Param::new("preserve_keys", ParamType::Bool).optional(),
    ],
    array_chunk,
);

fn array_chunk(_: &mut dyn NativeEnv, arguments: &[impl args::Slot]) -> NativeResult {
    let length = args::int(arguments, 1).unwrap_or_default();
    if length <= 0 {
        return Err(NativeError::value_error(
            "array_chunk(): Argument #2 ($length) must be greater than 0",
        ));
    }
    let array = required_array(arguments, 0);
    if array.is_empty() {
        return Ok(Value::empty_array());
    }
    let preserve = args::bool(arguments, 2).unwrap_or(false);
    let width = usize::try_from(length)
        .unwrap_or(usize::MAX)
        .min(array.len());
    let count = array.len().div_ceil(width);

    if let Some((first, slots)) = array.dense_slots() {
        let mut chunks = PhpArray::with_capacity(count);
        for (index, part) in slots.chunks(width).enumerate() {
            let chunk = if preserve {
                let start = first + (index * width) as i64;
                let values = part
                    .iter()
                    .map(|slot| array.copy_element(slot.as_ref().expect("dense array")));
                PhpArray::from_indexed_values(start, values)?
            } else {
                let slots = part
                    .iter()
                    .map(|slot| slot.as_ref().map(|value| array.copy_element(value)));
                PhpArray::from_list_slots(slots.collect())
            };
            chunks.push(Value::from(chunk))?;
        }
        return Ok(Value::from(chunks));
    }
    if !preserve {
        let mut values = array.copied_values();
        let chunks = (0..array.len()).step_by(width).map(|start| {
            let size = width.min(array.len() - start);
            Value::from(PhpArray::from_values(values.by_ref().take(size), size))
        });
        return Ok(Value::from(PhpArray::from_values(chunks, count)));
    }

    let mut entries = array.iter().peekable();
    let chunks = (0..array.len()).step_by(width).map(|start| {
        let size = width.min(array.len() - start);
        let mut chunk = match entries.peek() {
            Some((ArrayKey::Int(_), _)) => PhpArray::with_capacity(size),
            _ => PhpArray::with_map_capacity(size),
        };
        for (key, value) in entries.by_ref().take(size) {
            chunk.insert(key, array.copy_element(value));
        }
        Value::from(chunk)
    });
    Ok(Value::from(PhpArray::from_values(chunks, count)))
}
