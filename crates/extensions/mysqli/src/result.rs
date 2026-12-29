//! A result is a cursor over rows returned by `mysqli_query($db, 'SELECT ...')`.

mod fields;
mod iteration;
mod object;
mod properties;
pub(crate) mod stream;

pub use iteration::{get_iterator, iterator};
pub use object::{fetch_object, fetch_plain_object, fetch_plain_object_quietly};
use phera_extension_api::value::Shared;
pub use properties::ACCESS;

use std::cell::{OnceCell, RefCell};
use std::rc::{Rc, Weak};

use crate::connection::properties::uint;
use phera_db_drivers::drivers::mysql::values::Cells;
use phera_db_drivers::drivers::mysql::{Malformed, StoredRows};
use phera_db_drivers::row_keys::{Numbers, RowKeys};
use phera_extension_api::{
    Context, LocalFuture, NativeError, NativeResult, Object, PhpArray, Value, args,
};

pub const FREE: usize = 0;
pub const ROW: usize = 1;
pub const ASSOC: usize = 2;
pub const ARRAY: usize = 3;
pub const ALL: usize = 4;
pub const COLUMN: usize = 5;
pub const SEEK: usize = 6;
pub const FIELD_SEEK: usize = 7;
pub const FIELD_TELL: usize = 8;
pub const FIELD: usize = 9;
pub const FIELD_DIRECT: usize = 10;
pub const FIELDS: usize = 11;
pub const NUM_FIELDS: usize = 12;
pub const NUM_ROWS: usize = 13;
pub const LENGTHS: usize = 14;

type Handle = Rc<RefCell<Option<ResultSet>>>;

pub struct ResultSet {
    pub rows: StoredRows,
    keys: OnceCell<RowKeys>,
    properties: OnceCell<RowKeys>,
    position: usize,
    last: Option<usize>,
    field: usize,
    unbuffered: bool,
    stream: Option<stream::Stream>,
    /// Of an unbuffered result, also after its last row.
    connection: Weak<RefCell<crate::connection::Connection>>,
    stream_count: Option<usize>,
}

#[derive(Clone, Copy)]
enum Fetch {
    Assoc,
    Num,
    Both,
}

impl Fetch {
    fn parse(mode: i64, call: &str, number: usize) -> Result<Self, NativeError> {
        match mode {
            1 => Ok(Self::Assoc),
            2 => Ok(Self::Num),
            3 => Ok(Self::Both),
            _ => Err(NativeError::value_error(format!(
                "{call}(): Argument #{number} ($mode) must be one of MYSQLI_NUM, MYSQLI_ASSOC, \
                 or MYSQLI_BOTH"
            ))),
        }
    }
}

/// What a fetch finds.
enum Fetched<T> {
    Row(T),
    End,
    /// The cells do not fit in the row that the server sent.
    Malformed,
}

pub fn create_rows(context: &mut dyn Context, rows: StoredRows, unbuffered: bool) -> NativeResult {
    let value = context.create_object("mysqli_result", PhpArray::new())?;
    if let Value::Object(object) = &value {
        attach(object, rows, unbuffered, None);
    }
    Ok(value)
}

fn attach(object: &Object, rows: StoredRows, unbuffered: bool, stream: Option<stream::Stream>) {
    let set = ResultSet {
        rows,
        keys: OnceCell::new(),
        properties: OnceCell::new(),
        position: 0,
        last: None,
        field: 0,
        unbuffered,
        stream_count: stream.as_ref().map(|_| 0),
        connection: stream
            .as_ref()
            .map_or_else(Weak::new, |stream| stream.connection.clone()),
        stream,
    };
    *object.native.borrow_mut() = Some(Box::new(Rc::new(RefCell::new(Some(set)))));
}

fn handle(object: &Object) -> Result<Handle, NativeError> {
    object
        .native
        .borrow()
        .as_ref()
        .and_then(|value| value.downcast_ref::<Handle>())
        .cloned()
        .ok_or_else(closed)
}

/// Whether the result is open and the server has nothing more to send for it.
pub fn is_received(object: &Object) -> bool {
    with_open(object, |set| set.stream.is_none().then_some(())).is_some()
}

/// The fork hook of `mysqli_result`: a stored result is rows in memory, and
/// each fork reads its own copy from the same position. A result still
/// streaming from the server (`MYSQLI_USE_RESULT`) belongs to its session.
///
/// ```php
/// $options = $db->query('SELECT * FROM options');   // stored
/// Phera\snapshot();
/// $options->fetch_assoc();   // every request: the first row
/// ```
pub fn fork_result(
    _object: &Object,
    state: &dyn std::any::Any,
    _fork: &mut phera_extension_api::value::Fork<'_>,
) -> Result<Box<dyn std::any::Any>, String> {
    let handle = state
        .downcast_ref::<Handle>()
        .ok_or("its built-in state is not initialized")?;
    let copy = match handle.borrow().as_ref() {
        None => None,
        Some(set) if set.stream.is_some() => {
            return Err("it is still being read from the server (MYSQLI_USE_RESULT); read it to the end or free it before Phera\\snapshot()".into());
        }
        Some(set) => Some(ResultSet {
            rows: set.rows.clone(),
            keys: OnceCell::new(),
            properties: OnceCell::new(),
            position: set.position,
            last: set.last,
            field: set.field,
            unbuffered: set.unbuffered,
            stream: None,
            connection: Weak::new(),
            stream_count: set.stream_count,
        }),
    };
    Ok(Box::new(Rc::new(RefCell::new(copy))) as Box<dyn std::any::Any>)
}

fn closed() -> NativeError {
    NativeError::error("mysqli_result object is already closed")
}

pub fn construct(
    _: &mut dyn Context,
    this: Option<Shared<Object>>,
    arguments: Vec<Value>,
) -> LocalFuture<'_, NativeResult> {
    Box::pin(async move {
        let object = this.ok_or_else(closed)?;
        let connection = crate::connection::handle(args::object(&arguments, 0))?;
        let (pending, native) = {
            let mut connection = connection.borrow_mut();
            connection.ensure_open()?;
            let pending = connection.pending.take().ok_or_else(|| {
                NativeError::error("mysqli_result object is not fully initialized")
            })?;
            (pending, connection.native_numbers)
        };
        let unbuffered = args::int(&arguments, 1) == Some(1);
        attach_pending(&object, pending, native, unbuffered).await?;
        Ok(Value::Null)
    })
}

pub async fn create_pending(
    context: &mut dyn Context,
    pending: crate::connection::query::Pending,
    native: bool,
    unbuffered: bool,
) -> NativeResult {
    let value = context.create_object("mysqli_result", PhpArray::new())?;
    if let Value::Object(object) = &value {
        attach_pending(object, pending, native, unbuffered).await?;
    }
    Ok(value)
}

async fn attach_pending(
    object: &Object,
    mut pending: crate::connection::query::Pending,
    native: bool,
    unbuffered: bool,
) -> Result<(), NativeError> {
    let mut rows = pending.rows;
    if native && pending.stream.is_none() {
        rows.make_native();
    }
    if !unbuffered && let Some(stream) = pending.stream.take() {
        let end;
        (rows, _, end) = stream.read(true, rows).await;
        end.map_err(|e| NativeError::error(e.detail))?;
        stream.complete(rows.len() as u64);
    }
    attach(object, rows, unbuffered, pending.stream);
    Ok(())
}

impl ResultSet {
    fn column(&self, number: i64, call: &str, argument: usize) -> Result<usize, NativeError> {
        let wrong = match usize::try_from(number) {
            Ok(index) if index < self.rows.columns.len() => return Ok(index),
            Ok(_) => "less than the number of fields for this result set",
            Err(_) => "greater than or equal to 0",
        };
        Err(NativeError::value_error(format!(
            "{call}(): Argument #{argument} ($column) must be {wrong}"
        )))
    }

    /// What its columns are called as properties of an object.
    fn properties(&self) -> &RowKeys {
        let columns = &self.rows.columns;
        self.properties
            .get_or_init(|| RowKeys::properties(columns.iter().map(|column| &*column.name)))
    }

    /// Goes to the next row, with what `make` makes of it.
    #[inline]
    fn fetch<T>(&mut self, make: impl FnOnce(&Self, &mut Cells<'_>) -> T) -> Fetched<T> {
        if self.unbuffered {
            self.forget_error();
        }
        let index = self.position;
        match self.rows.row(index, |cells| make(self, cells)) {
            Some(Ok(row)) => {
                self.last = Some(index);
                self.position = index + 1;
                Fetched::Row(row)
            }
            Some(Err(Malformed)) => {
                self.pass_malformed();
                Fetched::Malformed
            }
            None => {
                self.position = index.saturating_add(1);
                Fetched::End
            }
        }
    }

    /// Each fetch of an unbuffered result can have an error of its own, so PHP
    /// forgets the last one of the connection. A stored result has nothing to
    /// do with that.
    fn forget_error(&self) {
        if let Some(connection) = self.connection.upgrade()
            && let Ok(mut connection) = connection.try_borrow_mut()
        {
            connection.error = None;
        }
    }

    /// [`ResultSet::fetch`] for a `make` that must not see half of a row.
    fn fetch_whole<T>(&mut self, make: impl FnOnce(&Self, &mut Cells<'_>) -> T) -> Fetched<T> {
        if let Some(Err(Malformed)) = self.rows.row(self.position, |_| ()) {
            self.pass_malformed();
            return Fetched::Malformed;
        }
        self.fetch(make)
    }

    /// [`ResultSet::fetch`] that leaves a malformed row for the usual way,
    /// which warns of it.
    #[inline]
    fn fetch_quietly<T>(
        &mut self,
        make: impl FnOnce(&Self, &mut Cells<'_>) -> T,
    ) -> Option<Option<T>> {
        let before = (self.position, self.last, self.stream_count);
        match self.fetch(make) {
            Fetched::Row(row) => Some(Some(row)),
            Fetched::End => Some(None),
            Fetched::Malformed => {
                (self.position, self.last, self.stream_count) = before;
                None
            }
        }
    }

    /// A stored result stays at the row. An unbuffered one has read it, and
    /// does not count it.
    #[cold]
    fn pass_malformed(&mut self) {
        if self.unbuffered {
            self.last = None;
            self.position += 1;
            self.stream_count = self.stream_count.map(|count| count.saturating_sub(1));
        }
    }

    fn next_property_array(&mut self) -> Fetched<PhpArray> {
        self.fetch(Self::property_row)
    }

    fn property_row(&self, cells: &mut Cells<'_>) -> PhpArray {
        self.properties().row(cells, Numbers::None)
    }

    /// Goes on to the next row of an unbuffered result if the connection has
    /// it already. False leaves the reading to [`stream::load`]: the row, the
    /// end or an error still has to come.
    #[inline]
    fn has_arrived(&mut self) -> bool {
        let Some(stream) = &self.stream else {
            return true;
        };
        if self.has_next() {
            return true;
        }
        if !stream.read_arrived(&mut self.rows) {
            return false;
        }
        self.position = 0;
        self.stream_count = self.stream_count.map(|count| count + 1);
        true
    }

    /// Whether the next row is in memory.
    fn has_next(&self) -> bool {
        self.position < self.rows.len()
    }

    /// Whether a fetch was told that there are no more rows.
    fn is_read_to_the_end(&self) -> bool {
        self.stream.is_none() && self.position > self.rows.len()
    }

    fn array(&mut self, mode: Fetch) -> Fetched<PhpArray> {
        self.fetch(|set, cells| set.array_row(mode, cells))
    }

    #[inline]
    fn array_row(&self, mode: Fetch, cells: &mut Cells<'_>) -> PhpArray {
        self.row_builder(mode)(cells)
    }

    #[inline]
    fn row_builder(&self, mode: Fetch) -> impl Fn(&mut Cells<'_>) -> PhpArray + '_ {
        let columns = &self.rows.columns;
        let named = match mode {
            Fetch::Num => None,
            Fetch::Assoc => Some(Numbers::None),
            Fetch::Both => Some(Numbers::First),
        }
        .map(|numbers| {
            let keys = self
                .keys
                .get_or_init(|| RowKeys::new(columns.iter().map(|column| &*column.name)));
            (keys, numbers)
        });
        move |cells| match named {
            None => PhpArray::from_values(cells, columns.len()),
            Some((keys, numbers)) => keys.row(cells, numbers),
        }
    }

    /// The stream has already been read. No PHP code can observe the
    /// cursor between rows, so publish it once, before any warning.
    fn all(&mut self, mode: Fetch) -> (PhpArray, bool) {
        if self.unbuffered {
            self.forget_error();
        }
        let start = self.position;
        let end = self.rows.len();
        if start >= end {
            self.position = start.saturating_add(1);
            return (PhpArray::new(), false);
        }
        let mut failed = false;
        let all = {
            let make = self.row_builder(mode);
            let rows = (start..end).map_while(|index| match self.rows.row(index, &make)? {
                Ok(row) => Some(Value::from(row)),
                Err(Malformed) => {
                    failed = true;
                    None
                }
            });
            PhpArray::from_values(rows, end - start)
        };
        self.position += all.len();
        if !all.is_empty() {
            self.last = Some(self.position - 1);
        }
        if failed {
            self.pass_malformed();
        } else {
            // The final fetch read past the last row.
            self.position = end.saturating_add(1);
        }
        (all, failed)
    }

    /// The bytes of each text in the last row, and 0 for any other value. A
    /// prepared statement's result does not keep them. A stored result keeps
    /// them when it goes to another row, but does not tell before the first
    /// row and after the end.
    fn lengths(&self) -> Value {
        let there = self.unbuffered || (1..=self.rows.len()).contains(&self.position);
        if self.rows.is_prepared() || !there {
            return Value::Null;
        }
        let count = self.rows.columns.len();
        let lengths = match self.last {
            Some(last) => self.rows.row(last, |cells| {
                PhpArray::from_values(
                    cells.lengths().map(|length| Value::Int(length as i64)),
                    count,
                )
            }),
            None if self.unbuffered => None,
            None => {
                let none = std::iter::repeat_n(Value::Int(0), count);
                Some(Ok(PhpArray::from_values(none, count)))
            }
        };
        lengths
            .and_then(Result::ok)
            .map_or(Value::Null, Value::from)
    }

    /// Whether `mysqli_num_rows()` answers; the property says 0 until then.
    fn can_be_counted(&self) -> bool {
        !self.unbuffered || self.is_read_to_the_end()
    }

    fn num_rows(&self) -> Value {
        if let Some(count) = self.stream_count {
            return uint(if self.stream.is_some() || self.has_next() {
                0
            } else {
                count as u64
            });
        }
        uint(if self.unbuffered && self.position <= self.rows.len() {
            0
        } else {
            self.rows.len() as u64
        })
    }
}

/// [`execute`] for a call that needs nothing but the result: no error, no
/// warning and nothing to wait for. `None` has changed nothing.
pub fn execute_quietly<const OP: usize>(
    object: &Object,
    arguments: &[Option<Value>],
) -> Option<Value> {
    with_open(object, |results| {
        let number = match arguments {
            [] => None,
            [Some(Value::Int(number))] => Some(*number),
            _ => return None,
        };
        let index = number.and_then(|number| usize::try_from(number).ok());
        Some(match OP {
            SEEK => {
                let index = index.filter(|_| !results.unbuffered)?;
                let there = index < results.rows.len();
                if there {
                    results.position = index;
                }
                Value::Bool(there)
            }
            FIELD_SEEK => {
                results.field = index.filter(|index| *index < results.rows.columns.len())?;
                Value::Bool(true)
            }
            FIELD_TELL => Value::Int(results.field as i64),
            NUM_FIELDS => Value::Int(results.rows.columns.len() as i64),
            NUM_ROWS if results.can_be_counted() => results.num_rows(),
            COLUMN => {
                let index = match number {
                    None => 0,
                    Some(_) => index?,
                };
                if index >= results.rows.columns.len() || !results.has_arrived() {
                    return None;
                }
                let cell = results.fetch_quietly(|_, cells| cells.nth(index))?;
                cell.map_or(Value::Bool(false), Option::unwrap_or_default)
            }
            ROW | ASSOC | ARRAY => {
                let mode = match (OP, number) {
                    (ROW, _) | (_, Some(2)) => Fetch::Num,
                    (ASSOC, _) | (_, Some(1)) => Fetch::Assoc,
                    (_, None | Some(3)) => Fetch::Both,
                    _ => return None,
                };
                if !results.has_arrived() {
                    return None;
                }
                let row = results.fetch_quietly(|set, cells| set.array_row(mode, cells))?;
                row.map_or(Value::Null, Value::from)
            }
            _ => return None,
        })
    })
}

/// Runs `with` on a result that is open and not in use.
#[inline]
fn with_open<T>(object: &Object, with: impl FnOnce(&mut ResultSet) -> Option<T>) -> Option<T> {
    let native = object.native.borrow();
    let handle = native.as_ref()?.downcast_ref::<Handle>()?;
    let mut state = handle.try_borrow_mut().ok()?;
    with(state.as_mut()?)
}

pub fn execute<const OP: usize>(
    context: &mut dyn Context,
    object: &Object,
    arguments: &[Value],
    call: &str,
) -> NativeResult {
    let raw_index = args::int(arguments, 0).unwrap_or_default();
    let index = usize::try_from(raw_index).ok();
    let arg = if call.starts_with("mysqli_result::") {
        1
    } else {
        2
    };
    if matches!(OP, SEEK | FIELD_SEEK | FIELD_DIRECT) && raw_index < 0 {
        let name = if OP == SEEK { "offset" } else { "index" };
        return Err(NativeError::value_error(format!(
            "{call}(): Argument #{arg} (${name}) must be greater than or equal to 0"
        )));
    }
    let handle = handle(object)?;
    let mut state = handle.borrow_mut();
    let results = state.as_mut().ok_or_else(closed)?;
    match OP {
        FREE => {
            *state = None;
            Ok(Value::Null)
        }
        FIELD_SEEK | FIELD_TELL | FIELD | FIELD_DIRECT | FIELDS => {
            fields::execute::<OP>(context, results, index.unwrap_or_default(), call, arg)
        }
        NUM_FIELDS => Ok(Value::Int(results.rows.columns.len() as i64)),
        NUM_ROWS if !results.can_be_counted() => Err(NativeError::error(format!(
            "{call}() cannot be used in MYSQLI_USE_RESULT mode"
        ))),
        NUM_ROWS => Ok(results.num_rows()),
        LENGTHS => Ok(match results.lengths() {
            Value::Null => Value::Bool(false),
            value => value,
        }),
        SEEK => {
            if results.unbuffered {
                return Err(NativeError::error(format!(
                    "{call}() cannot be used in MYSQLI_USE_RESULT mode"
                )));
            }
            let Some(index) = index.filter(|index| *index < results.rows.len()) else {
                return Ok(Value::Bool(false));
            };
            results.position = index;
            Ok(Value::Bool(true))
        }
        COLUMN => {
            let index = results.column(raw_index, call, arg)?;
            let cell = results.fetch(|_, cells| cells.nth(index));
            drop(state);
            Ok(match cell {
                Fetched::Row(value) => value.unwrap_or(Value::Null),
                Fetched::End => Value::Bool(false),
                Fetched::Malformed => malformed(context, call),
            })
        }
        _ => {
            let mode = match OP {
                ROW => Fetch::Num,
                ASSOC => Fetch::Assoc,
                _ => Fetch::parse(
                    args::int(arguments, 0).unwrap_or(if OP == ALL { 2 } else { 3 }),
                    call,
                    arg,
                )?,
            };
            if OP == ALL {
                let (all, failed) = results.all(mode);
                if failed {
                    drop(state);
                    malformed(context, call);
                }
                return Ok(Value::from(all));
            }
            let row = results.array(mode);
            drop(state);
            Ok(match row {
                Fetched::Row(row) => Value::from(row),
                Fetched::End => Value::Null,
                Fetched::Malformed => malformed(context, call),
            })
        }
    }
}

/// The error handler that this runs may use the result, so nobody borrows it.
#[cold]
fn malformed(context: &mut dyn Context, call: &str) -> Value {
    context.warning(format!(
        "{call}(): Malformed server packet. Field length pointing after end of packet"
    ));
    Value::Bool(false)
}
