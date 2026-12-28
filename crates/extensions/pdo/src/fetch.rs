//! `fetch(PDO::FETCH_ASSOC)` returns named columns; `fetchAll(PDO::FETCH_KEY_PAIR)` builds a map.

use phera_extension_api::value::Shared;

use phera_extension_api::value::to_php_string;
use phera_extension_api::{
    ArrayKey, Context, NativeError, NativeResult, Object, PhpArray, RowShape, Value, args,
};

use crate::attributes::{Attributes, NullHandling};
use crate::column_keys::Layout;
use crate::constants::{
    FETCH_ASSOC, FETCH_BOTH, FETCH_CLASS, FETCH_COLUMN, FETCH_DEFAULT, FETCH_KEY_PAIR, FETCH_NAMED,
    FETCH_NUM, FETCH_OBJ,
};
use crate::errors::{DbError, ErrorMode, ErrorState, PdoError, unsupported};
use crate::statement::{NextRow, Statement, state};

#[derive(Clone, Copy)]
pub struct ValueOptions {
    stringify: bool,
    nulls: NullHandling,
}

impl From<&Attributes> for ValueOptions {
    fn from(attributes: &Attributes) -> Self {
        Self {
            stringify: attributes.stringify,
            nulls: attributes.oracle_nulls,
        }
    }
}

impl ValueOptions {
    /// Whether values go to PHP as the driver gives them.
    fn keep_values(self) -> bool {
        !self.stringify && matches!(self.nulls, NullHandling::Natural)
    }
}

#[derive(Clone, Copy)]
pub enum FetchMode {
    Assoc,
    Num,
    Both,
    Object,
    Class,
    Column,
    KeyPair,
    Named,
    Other(i64),
}

impl FetchMode {
    pub fn parse(number: i64, default: Self) -> Result<Self, NativeError> {
        match number {
            FETCH_DEFAULT => Ok(default),
            FETCH_ASSOC => Ok(Self::Assoc),
            FETCH_NUM => Ok(Self::Num),
            FETCH_BOTH => Ok(Self::Both),
            FETCH_OBJ => Ok(Self::Object),
            FETCH_CLASS => Ok(Self::Class),
            FETCH_COLUMN => Ok(Self::Column),
            FETCH_KEY_PAIR => Ok(Self::KeyPair),
            FETCH_NAMED => Ok(Self::Named),
            _ => Err(unsupported("This PDO fetch mode")),
        }
    }
    pub fn number(self) -> i64 {
        match self {
            Self::Assoc => FETCH_ASSOC,
            Self::Num => FETCH_NUM,
            Self::Both => FETCH_BOTH,
            Self::Object => FETCH_OBJ,
            Self::Class => FETCH_CLASS,
            Self::Column => FETCH_COLUMN,
            Self::KeyPair => FETCH_KEY_PAIR,
            Self::Named => FETCH_NAMED,
            Self::Other(number) => number,
        }
    }

    pub fn default_attribute(number: i64) -> Self {
        Self::parse(number, Self::Other(number)).unwrap_or(Self::Other(number))
    }

    pub fn uses_names(self) -> bool {
        matches!(
            self,
            Self::Assoc | Self::Both | Self::Object | Self::Class | Self::Named
        )
    }
}

/// How a row becomes an array when nobody has to look at its values.
#[derive(Clone, Copy)]
enum Plain<'a> {
    List,
    Named(&'a RowShape),
    /// Each value under its name and under its number.
    Both(&'a RowShape),
}

impl<'a> Plain<'a> {
    #[inline]
    fn new(mode: FetchMode, layout: Layout<'a>) -> Option<Self> {
        match mode {
            FetchMode::Num => Some(Self::List),
            FetchMode::Both => layout.shape(mode).map(Self::Both),
            _ => layout.shape(mode).map(Self::Named),
        }
    }

    #[inline]
    fn row(self, row: impl ExactSizeIterator<Item = Value>) -> PhpArray {
        match self {
            Self::List => {
                let width = row.len();
                PhpArray::from_values(row, width)
            }
            Self::Named(shape) => shape.row(row),
            Self::Both(shape) => shape.row(row.flat_map(|value| [value.clone(), value])),
        }
    }
}

/// What the rows of `fetchAll(PDO::FETCH_OBJ)` have in common, if they become
/// objects without a look at their values.
pub fn object_shape<'a>(
    layout: Layout<'a>,
    mode: FetchMode,
    attributes: ValueOptions,
) -> Option<&'a RowShape> {
    if matches!(mode, FetchMode::Object) && attributes.keep_values() {
        layout.shape(mode)
    } else {
        None
    }
}

pub fn convert(
    context: &mut dyn Context,
    mut row: impl ExactSizeIterator<Item = Value>,
    layout: Layout<'_>,
    mode: FetchMode,
    column: usize,
    attributes: ValueOptions,
) -> NativeResult {
    if attributes.keep_values()
        && let Some(plain) = Plain::new(mode, layout)
    {
        let array = plain.row(row);
        return if matches!(mode, FetchMode::Object) {
            context.create_object("stdClass", array)
        } else {
            Ok(Value::from(array))
        };
    }
    if matches!(mode, FetchMode::Other(_)) {
        return Err(unsupported("This PDO fetch mode"));
    }
    if matches!(mode, FetchMode::Column) {
        return row
            .nth(column)
            .ok_or_else(|| NativeError::value_error("Invalid column index"))
            .and_then(|value| stringify(context, value, attributes));
    }
    if matches!(mode, FetchMode::KeyPair) {
        let (Some(key), Some(value)) = (row.next(), row.next()) else {
            return Err(NativeError::error("a pair has two columns"));
        };
        let key = stringify(context, key, attributes)?;
        let key = group_key(context, &key)?;
        let mut pair = PhpArray::with_capacity(1);
        pair.insert(key, stringify(context, value, attributes)?);
        return Ok(Value::from(pair));
    }
    let keys = layout.keys;
    if matches!(
        mode,
        FetchMode::Assoc | FetchMode::Named | FetchMode::Object
    ) && layout.distinct()
    {
        let capacity = row.len().min(keys.len());
        let entries = row.zip(keys).map(|(value, key)| {
            let key = if matches!(mode, FetchMode::Object | FetchMode::Named) {
                &key.property
            } else {
                &key.array
            };
            stringify(context, value, attributes).map(|value| (key.clone(), value))
        });
        let array = PhpArray::try_from_distinct_with_capacity(entries, capacity)?;
        return if matches!(mode, FetchMode::Object) {
            context.create_object("stdClass", array)
        } else {
            Ok(Value::from(array))
        };
    }
    if matches!(mode, FetchMode::Both) && !layout.has_number && layout.distinct() {
        let capacity = 2 * row.len().min(keys.len());
        let mut entries = Vec::with_capacity(capacity);
        for (index, (value, key)) in (layout.first..).zip(row.zip(keys)) {
            let value = stringify(context, value, attributes)?;
            entries.push((key.array.clone(), value.clone()));
            entries.push((ArrayKey::Int(index as i64), value));
        }
        let entries = entries.into_iter().map(Ok::<_, NativeError>);
        return PhpArray::try_from_distinct_with_capacity(entries, capacity).map(Value::from);
    }
    let mut values = PhpArray::with_capacity(row.len());
    if matches!(mode, FetchMode::Num) {
        for value in row {
            values.push(stringify(context, value, attributes)?)?;
        }
    } else if matches!(mode, FetchMode::Named) {
        let mut duplicates = std::collections::HashSet::new();
        for (value, key) in row.zip(keys) {
            let value = stringify(context, value, attributes)?;
            let key = &key.property;
            if let Some(previous) = values.get(key) {
                let mut group = if duplicates.insert(key.clone()) {
                    let mut group = PhpArray::new();
                    group.push(previous.clone())?;
                    group
                } else if let Value::Array(group) = previous {
                    (**group).clone()
                } else {
                    PhpArray::new()
                };
                group.push(value)?;
                values.insert(key.clone(), Value::from(group));
            } else {
                values.insert(key.clone(), value);
            }
        }
    } else {
        for (index, (value, key)) in (layout.first..).zip(row.zip(keys)) {
            let value = stringify(context, value, attributes)?;
            match mode {
                FetchMode::Object => values.insert(key.property.clone(), value),
                FetchMode::Both => {
                    values.insert(key.array.clone(), value.clone());
                    // `SELECT 1 AS "1", 2 AS b`: a number does not replace
                    // the name of an earlier column.
                    values.insert_if_absent(&ArrayKey::Int(index as i64), &value);
                    continue;
                }
                _ => values.insert(key.array.clone(), value),
            };
        }
    }
    if matches!(mode, FetchMode::Object) {
        context.create_object("stdClass", values)
    } else {
        Ok(Value::from(values))
    }
}

pub(crate) fn stringify(
    context: &mut dyn Context,
    value: Value,
    attributes: ValueOptions,
) -> NativeResult {
    if matches!(attributes.nulls, NullHandling::EmptyString)
        && value.as_str_bytes().is_some_and(<[u8]>::is_empty)
    {
        return Ok(Value::Null);
    }
    if value.is_null() && matches!(attributes.nulls, NullHandling::ToString) {
        return Ok(Value::from(""));
    }
    if !attributes.stringify || value.is_null() {
        return Ok(value);
    }
    if let Value::Boolean(value) = value {
        return Ok(Value::from(if value.get() { "1" } else { "0" }));
    }
    Ok(Value::String(to_php_string(&value, context.diagnostics())?))
}

pub fn fetch(
    context: &mut dyn Context,
    this: Option<&Shared<Object>>,
    arguments: &[Value],
) -> NativeResult {
    if args::int(arguments, 1).unwrap_or(0) != 0 || args::int(arguments, 2).unwrap_or(0) != 0 {
        return Err(unsupported("Scrollable cursors"));
    }
    let state = state(this)?;
    let mut statement = state.borrow_mut();
    let number = args::int(arguments, 0).unwrap_or(0);
    let mode = match FetchMode::parse(number, statement.fetch)? {
        // PHP makes pairs only for who asks here.
        FetchMode::KeyPair if number == FETCH_DEFAULT => FetchMode::Assoc,
        mode => mode,
    };
    let column = statement.column;
    next(context, &mut statement, mode, column)
}

pub fn column(
    context: &mut dyn Context,
    this: Option<&Shared<Object>>,
    arguments: &[Value],
) -> NativeResult {
    let state = state(this)?;
    let mut statement = state.borrow_mut();
    if !statement.has_row() {
        return Ok(Value::Bool(false));
    }
    let Ok(column) = usize::try_from(args::int(arguments, 0).unwrap_or(0)) else {
        // PHP has read the row by then.
        next(context, &mut statement, FetchMode::Num, 0)?;
        return Err(NativeError::value_error(
            "Column index must be greater than or equal to 0",
        ));
    };
    next(context, &mut statement, FetchMode::Column, column)
}

/// The error of PDO itself, without a message.
fn general_error() -> DbError {
    DbError {
        state: "HY000".into(),
        code: None,
        detail: String::new(),
    }
}

/// PHP warns of this mistake in the silent mode as well.
pub fn not_a_pair(
    context: &mut dyn Context,
    statement: &mut Statement,
    method: &str,
) -> NativeResult {
    statement.error = ErrorState::Failed(general_error());
    let error = DbError {
        detail: "PDO::FETCH_KEY_PAIR fetch mode requires the result set to contain exactly \
                 2 columns."
            .into(),
        ..general_error()
    };
    let mode = statement.connection.attributes.borrow().errors;
    match mode {
        ErrorMode::Exception => error.report(context, mode, method),
        ErrorMode::Silent => error.report(context, ErrorMode::Warning, method),
        ErrorMode::Warning => {
            error.report(context, mode, method)?;
            // PHP looks at the statement's error once more.
            general_error().report(context, mode, method)
        }
    }
}

pub fn group_key(context: &mut dyn Context, value: &Value) -> Result<ArrayKey, NativeError> {
    let text = to_php_string(value, context.diagnostics())?;
    Ok(ArrayKey::from_value(&Value::String(text))?)
}

/// The next row, which was read already, in the statement's own mode. `None`,
/// with the row still there, when that can take more than making an array.
pub fn next_plain(statement: &mut Statement) -> Option<Value> {
    let mode = statement.fetch;
    let attributes = ValueOptions::from(&*statement.connection.attributes.borrow());
    let layout = match mode {
        FetchMode::Num => Layout::default(),
        _ => statement.keys.get(&statement.rows.columns),
    };
    if !attributes.keep_values() || matches!(mode, FetchMode::Object) {
        return None;
    }
    let plain = Plain::new(mode, layout)?;
    let row = NextRow::take(
        &mut statement.rows.values,
        &mut statement.cursor,
        &mut statement.sqlite_batch,
        &mut statement.sqlite_row,
    )?;
    Some(Value::from(plain.row(row)))
}

fn next(
    context: &mut dyn Context,
    statement: &mut Statement,
    mode: FetchMode,
    column: usize,
) -> NativeResult {
    if matches!(mode, FetchMode::KeyPair)
        && statement.rows.columns.len() != 2
        && statement.has_row()
    {
        next(context, statement, FetchMode::Num, 0)?;
        return not_a_pair(context, statement, "PDOStatement::fetch");
    }
    let Statement {
        rows,
        keys,
        cursor,
        connection,
        sqlite_batch,
        sqlite_row,
        ..
    } = statement;
    let Some(row) = NextRow::take(&mut rows.values, cursor, sqlite_batch, sqlite_row) else {
        return Ok(Value::Bool(false));
    };
    let attributes = ValueOptions::from(&*connection.attributes.borrow());
    let keys = if mode.uses_names() {
        keys.get(&rows.columns)
    } else {
        Layout::default()
    };
    convert(context, row, keys, mode, column, attributes)
}

pub async fn set_mode(
    context: &mut dyn Context,
    this: Option<&Shared<Object>>,
    arguments: &[Value],
) -> NativeResult {
    let state = state(this)?;
    // `setFetchMode(PDO::FETCH_DEFAULT)` goes back to what the connection
    // has by now.
    let (mode, flags) = {
        let statement = state.borrow();
        let attributes = statement.connection.attributes.borrow();
        (attributes.fetch, attributes.fetch_flags)
    };
    let configuration = crate::fetch_options::validate(
        crate::fetch_options::Method::SetMode,
        arguments,
        mode,
        0,
        flags,
    )?;
    let class = crate::fetch_class::RowClass::configured(
        context,
        arguments,
        0,
        "PDOStatement::setFetchMode",
    )
    .await?;
    let mut statement = state.borrow_mut();
    statement.fetch = configuration.mode;
    statement.column = configuration.column;
    statement.fetch_flags = configuration.flags;
    if let Some(class) = class {
        statement.row_class = Some(class);
    }
    Ok(Value::Bool(true))
}
