//! Grouped, unique, key-pair and ordinary fetchAll result construction.

use crate::column_keys::Layout;
use crate::constants::FETCH_GROUP;
use crate::drivers::sqlite::statement::{take_rows, value};
use crate::fetch::{FetchMode, ValueOptions, convert, group_key, object_shape, stringify};
use crate::fetch_options::Configuration;
use crate::statement::{Statement, state};
use phera_sqlite::Batch;

use phera_extension_api::{Context, NativeError, NativeResult, Object, PhpArray, Value};
use std::rc::Rc;

#[derive(Clone, Copy)]
enum Grouping {
    None,
    Group,
    Unique,
}

pub fn all(
    context: &mut dyn Context,
    this: Option<&Rc<Object>>,
    arguments: &[Value],
) -> NativeResult {
    let state = state(this)?;
    let mut statement = state.borrow_mut();
    let configuration = configuration(&statement, arguments)?;
    rows(context, &mut statement, arguments, &configuration, None)
}

pub fn configuration(
    statement: &Statement,
    arguments: &[Value],
) -> Result<Configuration, NativeError> {
    crate::fetch_options::validate(
        crate::fetch_options::Method::All,
        arguments,
        statement.fetch,
        statement.column,
        statement.fetch_flags,
    )
}

/// All rows that the statement read. SQLite's last ones have only the column
/// `one`, if there is one.
pub fn rows(
    context: &mut dyn Context,
    statement: &mut Statement,
    arguments: &[Value],
    configuration: &Configuration,
    one: Option<usize>,
) -> NativeResult {
    let grouping = grouping(configuration);
    let mode = configuration.mode;
    let plain = matches!(grouping, Grouping::None) && !matches!(mode, FetchMode::KeyPair);
    if !plain {
        take_rows(statement);
    }
    let left = statement.rows_left();
    if matches!(mode, FetchMode::KeyPair)
        && matches!(grouping, Grouping::None)
        && statement.rows.columns.len() != 2
        && left > 0
    {
        statement.cursor += 1;
        crate::fetch::not_a_pair(context, statement, "PDOStatement::fetchAll")?;
        return Ok(Value::from(PhpArray::new()));
    }
    let mut batch = std::mem::take(&mut statement.sqlite_batch);
    let mut row = std::mem::take(&mut statement.sqlite_row);
    let result = collect(
        context,
        statement,
        arguments,
        configuration,
        one,
        left,
        (&mut batch, &mut row),
    );
    match result {
        Ok(_) => batch.clear(),
        // PHP did not read further than this row.
        Err(_) => statement.sqlite_row = row,
    }
    statement.sqlite_batch = batch;
    result
}

/// `next` is the first row to take from the batch, and then the one after.
fn collect(
    context: &mut dyn Context,
    statement: &mut Statement,
    arguments: &[Value],
    configuration: &Configuration,
    one: Option<usize>,
    left: usize,
    (batch, next): (&mut Batch, &mut usize),
) -> NativeResult {
    let grouping = grouping(configuration);
    let mode = configuration.mode;
    let column = configuration.column;
    let Statement {
        connection,
        rows,
        keys,
        cursor,
        fetch_flags,
        ..
    } = statement;
    let attributes = ValueOptions::from(&*connection.attributes.borrow());
    let keys = if mode.uses_names() {
        keys.get(&rows.columns)
    } else {
        Layout::default()
    };
    let mut result = PhpArray::with_capacity(left);
    if matches!(grouping, Grouping::None)
        && let Some(shape) = object_shape(keys, mode, attributes)
    {
        let mut received = std::iter::from_fn(|| {
            let row = rows.values.get_mut(*cursor)?;
            *cursor += 1;
            Some(shape.row(row.iter_mut().map(std::mem::take)))
        });
        context.create_objects("stdClass", &mut received, &mut result)?;
        let mut read = std::iter::from_fn(|| {
            (*next < batch.len()).then(|| {
                *next += 1;
                shape.row(batch.take_row(*next - 1).map(value))
            })
        });
        context.create_objects("stdClass", &mut read, &mut result)?;
        return Ok(Value::from(result));
    }
    while let Some(row) = rows.values.get_mut(*cursor) {
        *cursor += 1;
        match grouping {
            Grouping::None if matches!(mode, FetchMode::KeyPair) => {
                let [first, second] = row else {
                    continue;
                };
                let key = stringify(context, std::mem::take(first), attributes)?;
                result.insert(
                    group_key(context, &key)?,
                    stringify(context, std::mem::take(second), attributes)?,
                );
            }
            Grouping::None => {
                result.push(convert(
                    context,
                    row.iter_mut().map(std::mem::take),
                    keys,
                    mode,
                    column,
                    attributes,
                )?)?;
            }
            Grouping::Group | Grouping::Unique => {
                let Some((first, rest)) = row.split_first_mut() else {
                    continue;
                };
                let (key, value) = if matches!(mode, FetchMode::Column) {
                    let explicit = arguments.len() > 1
                        || (*fetch_flags != 0
                            && (arguments.is_empty()
                                || matches!(arguments.first(), Some(Value::Int(0)))));
                    let key_column = if matches!(grouping, Grouping::Group) && explicit {
                        column
                    } else {
                        0
                    };
                    let value_column = if explicit {
                        if matches!(grouping, Grouping::Group) {
                            0
                        } else {
                            column
                        }
                    } else {
                        1
                    };
                    let key = row
                        .get(key_column)
                        .cloned()
                        .ok_or_else(|| NativeError::value_error("Invalid column index"))?;
                    let value = convert(
                        context,
                        row.iter_mut().map(std::mem::take),
                        keys,
                        mode,
                        value_column,
                        attributes,
                    )?;
                    let key = stringify(context, key, attributes)?;
                    (group_key(context, &key)?, value)
                } else {
                    let first = stringify(context, std::mem::take(first), attributes)?;
                    let key = group_key(context, &first)?;
                    let value = convert(
                        context,
                        rest.iter_mut().map(std::mem::take),
                        keys.without_first(),
                        mode,
                        column,
                        attributes,
                    )?;
                    (key, value)
                };
                if matches!(grouping, Grouping::Unique) {
                    result.insert(key, value);
                } else if let Some(Value::Array(values)) = result.get_mut(&key) {
                    // The group already exists; append in place through the
                    // Rc instead of cloning the whole array on every row.
                    Rc::make_mut(values).push(value)?;
                } else {
                    let mut group = PhpArray::new();
                    group.push(value)?;
                    result.insert(key, Value::from(group));
                }
            }
        }
    }
    // A batch of one column has it as its first.
    let column = if one.is_some() { 0 } else { column };
    while *next < batch.len() {
        *next += 1;
        let cells = batch.take_row(*next - 1).map(value);
        result.push(convert(context, cells, keys, mode, column, attributes)?)?;
    }
    Ok(Value::from(result))
}

fn grouping(configuration: &Configuration) -> Grouping {
    match configuration.flags {
        0 => Grouping::None,
        FETCH_GROUP => Grouping::Group,
        _ => Grouping::Unique,
    }
}
