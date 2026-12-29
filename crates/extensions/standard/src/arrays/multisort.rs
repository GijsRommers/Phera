//! `array_multisort($prices, SORT_ASC, $names)` sorts rows across columns.
//! The first unequal column decides, and equal rows keep their original order.

use phera_extension_api::value::{Shared, is_numeric};
use std::{cell::RefCell, cmp::Ordering};

use phera_extension_api::{
    ArrayKey, Context, FunctionEntry, NativeError, NativeResult, Param, ParamType, PhpArray,
    Registry, Value,
};

use super::{IntegerKeys, append_entry, ordering::SortFlags, variable_in_use, zend_sort};
use crate::constants::{
    SORT_ASC, SORT_DESC, SORT_FLAG_CASE, SORT_LOCALE_STRING, SORT_NATURAL, SORT_NUMERIC,
    SORT_REGULAR, SORT_STRING,
};

pub(super) fn register(registry: &mut Registry) {
    const PARAMETERS: &[Param] = &[
        Param::new("array", ParamType::Untyped).prefer_ref(),
        Param::new("rest", ParamType::Untyped)
            .prefer_ref()
            .variadic(),
    ];
    registry.function_with_native_frame(FunctionEntry::asynchronous(
        "array_multisort",
        PARAMETERS,
        |context, arguments| Box::pin(sort(context, arguments)),
    ));
    registry.register_extra_named_handler("array_multisort", |_, _| {
        Err(NativeError::argument_count_error(
            "array_multisort() does not accept unknown named parameters",
        ))
    });
    registry.describe_function("array_multisort", "true", None);
}

#[derive(Clone, Copy)]
enum Direction {
    Ascending,
    Descending,
}

struct Column {
    variable: Option<Shared<RefCell<Value>>>,
    original: Shared<PhpArray>,
    entries: Vec<(ArrayKey, Value)>,
    direction: Option<Direction>,
    flags: Option<i64>,
}

impl Column {
    fn new(argument: &Value, array: &Shared<PhpArray>) -> Self {
        let variable = match argument {
            Value::Reference(reference) => Some(reference.clone()),
            _ => None,
        };
        Self {
            variable,
            entries: array
                .iter()
                .map(|(key, value)| (key, value.clone()))
                .collect(),
            original: array.clone(),
            direction: None,
            flags: None,
        }
    }

    fn publish(mut self, order: &[usize]) -> Result<(), NativeError> {
        let Some(variable) = self.variable else {
            return Ok(());
        };
        let mut target = variable.try_borrow_mut().map_err(|_| variable_in_use())?;
        // A PHP comparison can change the variable. The sort still owns the
        // original array and must not overwrite the new value.
        if !matches!(&*target, Value::Array(value) if Shared::ptr_eq(value, &self.original)) {
            return Ok(());
        }
        let mut sorted = if self.original.dense_slots().is_some() {
            // Every key is an integer and the permutation visits each slot
            // once. Move the snapshot values, including reference cells.
            let values = order
                .iter()
                .map(|&index| std::mem::replace(&mut self.entries[index].1, Value::Null));
            let packed = PhpArray::from_values(values, order.len());
            if packed.is_empty() {
                // sort() returns early for empty input.
                return Err(NativeError::error("Could not allocate array"));
            }
            packed
        } else {
            let mut sorted = PhpArray::with_capacity(order.len());
            for &index in order {
                let (key, value) = &self.entries[index];
                append_entry(&mut sorted, key.clone(), value, IntegerKeys::Renumber)?;
            }
            sorted
        };
        sorted.set_next_append_index_to_len();
        sorted.reset();
        *target = Value::from(self.original.sorted_into(sorted));
        Ok(())
    }
}

/// In the C locale PHP's strcoll stops at the first NUL. SORT_STRING
/// instead compares the full binary string.
fn locale_order(a: &[u8], b: &[u8]) -> Ordering {
    fn prefix(bytes: &[u8]) -> &[u8] {
        &bytes[..bytes.iter().position(|&b| b == 0).unwrap_or(bytes.len())]
    }
    prefix(a).cmp(prefix(b))
}

/// Compare only pairs that require neither conversion through PHP nor a
/// callback. A tie can still reach an arbitrary value in the next column.
fn scalar_order(flags: i64, left: &Value, right: &Value) -> Option<Ordering> {
    match (flags, left, right) {
        (SORT_REGULAR, Value::Int(a), Value::Int(b)) => Some(a.cmp(b)),
        // Numeric sorting compares doubles, so distinct large integers can tie.
        (SORT_NUMERIC, Value::Int(a), Value::Int(b)) => (*a as f64).partial_cmp(&(*b as f64)),
        (SORT_STRING, _, _) => Some(left.as_str_bytes()?.cmp(right.as_str_bytes()?)),
        (SORT_LOCALE_STRING, _, _) => {
            Some(locale_order(left.as_str_bytes()?, right.as_str_bytes()?))
        }
        (SORT_REGULAR, _, _) => {
            let (a, b) = (left.as_str_bytes()?, right.as_str_bytes()?);
            // Regular string comparison is numeric only if both are numeric.
            (!is_numeric(a) || !is_numeric(b)).then(|| a.cmp(b))
        }
        _ => None,
    }
}

async fn sort(context: &mut dyn Context, arguments: Vec<Value>) -> NativeResult {
    let columns = columns(&arguments)?;
    let size = columns.first().map_or(0, |column| column.entries.len());
    if columns.iter().any(|column| column.entries.len() != size) {
        return Err(NativeError::value_error("Array sizes are inconsistent"));
    }
    if size == 0 {
        return Ok(Value::Bool(true));
    }
    let order = zend_sort::order_async(size, async |left, right| {
        for column in &columns {
            let flags = column.flags.unwrap_or(SORT_REGULAR);
            let a = &column.entries[left].1;
            let b = &column.entries[right].1;
            let order = match scalar_order(flags, a, b) {
                Some(order) => order,
                None if flags == SORT_LOCALE_STRING => {
                    let a = context.stringify(a).await?;
                    let b = context.stringify(b).await?;
                    locale_order(a.as_bytes(), b.as_bytes())
                }
                None => {
                    SortFlags::from_flags(flags)
                        .compare_unstable(context, a, b)
                        .await?
                }
            };
            if order != Ordering::Equal {
                return Ok(match column.direction {
                    Some(Direction::Descending) => order.reverse(),
                    _ => order,
                });
            }
        }
        Ok(left.cmp(&right))
    })
    .await?;
    for column in columns {
        column.publish(&order)?;
    }
    Ok(Value::Bool(true))
}

fn columns(arguments: &[Value]) -> Result<Vec<Column>, NativeError> {
    let mut columns = Vec::new();
    for (index, argument) in arguments.iter().enumerate() {
        // PHP separates each array when it gets to its argument, also when
        // it refuses a later one. The references in it stay.
        if let Value::Reference(variable) = argument
            && let Ok(mut value) = variable.try_borrow_mut()
            && let Value::Array(array) = &mut *value
        {
            PhpArray::separate(array);
        }
        match &*argument.try_deref()? {
            Value::Array(array) => columns.push(Column::new(argument, array)),
            Value::Int(flag) => apply_flag(columns.last_mut(), index, *flag)?,
            _ => {
                return Err(NativeError::type_error(format!(
                    "{} must be an array or a sort flag",
                    argument_prefix(index)
                )));
            }
        }
    }
    Ok(columns)
}

fn apply_flag(column: Option<&mut Column>, index: usize, flag: i64) -> Result<(), NativeError> {
    let kind = flag & !SORT_FLAG_CASE;
    if !matches!(
        kind,
        SORT_ASC
            | SORT_DESC
            | SORT_REGULAR
            | SORT_STRING
            | SORT_NUMERIC
            | SORT_LOCALE_STRING
            | SORT_NATURAL
    ) {
        return Err(NativeError::value_error(format!(
            "{} must be a valid sort flag",
            argument_prefix(index)
        )));
    }
    let duplicate = || {
        NativeError::type_error(format!(
            "{} must be an array or a sort flag that has not already been specified",
            argument_prefix(index)
        ))
    };
    let column = column.ok_or_else(duplicate)?;
    match kind {
        SORT_ASC | SORT_DESC => {
            if column.direction.is_some() {
                return Err(duplicate());
            }
            column.direction = Some(if flag == SORT_DESC {
                Direction::Descending
            } else {
                Direction::Ascending
            });
        }
        _ => {
            if column.flags.is_some() {
                return Err(duplicate());
            }
            // Keep locale collation distinct from binary string ordering.
            column.flags = Some(match kind {
                SORT_STRING | SORT_NATURAL => flag,
                _ => kind,
            });
        }
    }
    Ok(())
}

fn argument_prefix(index: usize) -> String {
    if index == 0 {
        "array_multisort(): Argument #1 ($array)".into()
    } else {
        format!("array_multisort(): Argument #{}", index + 1)
    }
}
