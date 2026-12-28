//! Prepared statements retain their PDO connection: `$stmt = $pdo->prepare('SELECT :id')`.

use phera_extension_api::Flag;
use phera_extension_api::value::Shared;
use phera_extension_api::value::to_bool;
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;

use phera_extension_api::{
    ArrayKey, Context, LocalFuture, NativeError, NativeResult, Object, PhpArray, Value, args,
};

use crate::column_keys::ColumnKeys;
use crate::connection::{Session, session};
use crate::constants::{
    FETCH_ASSOC, FETCH_BOTH, FETCH_KEY_PAIR, FETCH_NAMED, FETCH_NUM, FETCH_OBJ, PARAM_STR,
};
use crate::drivers::{Prepared, RowBuffer, Rows};
use crate::dsn::DriverName;
use crate::errors::{DbError, ErrorMode, ErrorState, PdoError, unsupported};
use crate::fetch::FetchMode;
use crate::native_parameters::{has_name, has_position};
use crate::parameters::{self, Binding, Bindings, Key, ParameterType};
use crate::placeholders::Sql;
use crate::statement_execute::{execute_named, fail, keep_error};

/// `This command is not supported in the prepared statement protocol yet`.
const NOT_IN_PREPARED: i64 = 1295;

pub struct Statement {
    // Rust drops fields in declaration order. Queue statement cleanup before
    // releasing the session, whose final drop may immediately start pool reset.
    pub prepared: Prepared,
    pub stream_owner: Option<Arc<()>>,
    pub postgres_lazy: bool,
    pub connection: Rc<Session>,
    pub sql: Rc<Sql>,
    pub bindings: Bindings,
    pub rows: Rows,
    pub keys: ColumnKeys,
    pub cursor: usize,
    pub fetch: FetchMode,
    pub column: usize,
    pub fetch_flags: i64,
    pub row_class: Option<crate::fetch_class::RowClass>,
    pub error: ErrorState,
    /// SQLite: whether the statement ran since it was prepared or its
    /// cursor closed, which `getColumnMeta()` needs.
    pub sqlite_executed: bool,
    /// Replaced when SQLite recompiles the statement during execution.
    pub sqlite_columns: Option<Arc<[phera_sqlite::Column]>>,
    /// SQLite's last rows, which follow those of `rows`.
    pub sqlite_batch: phera_sqlite::Batch,
    /// The next row of `sqlite_batch`.
    pub sqlite_row: usize,
    /// An error that `foreach` met before it could report it.
    pub sqlite_failed: Option<phera_sqlite::Error>,
}

impl Statement {
    /// Whether the next row was already read.
    pub fn has_row(&self) -> bool {
        self.cursor < self.rows.values.len() || self.sqlite_row < self.sqlite_batch.len()
    }

    /// The number of rows that were read and not fetched.
    pub fn rows_left(&self) -> usize {
        self.rows.values.len().saturating_sub(self.cursor)
            + self.sqlite_batch.len().saturating_sub(self.sqlite_row)
    }

    fn clear_sqlite_rows(&mut self) {
        self.sqlite_batch.clear();
        self.sqlite_row = 0;
    }

    /// The methods that read a row or close the cursor forget an earlier error, even if they then
    /// find no row.
    pub fn forget_error(&mut self) {
        if !matches!(self.error, ErrorState::Success) {
            self.error = ErrorState::Success;
        }
    }

    pub fn close_cursor(&mut self) {
        self.sqlite_executed = false;
        self.rows.values.clear();
        self.cursor = 0;
        self.clear_sqlite_rows();
    }

    pub fn set_rows(&mut self, rows: Rows) {
        self.keys.describe(
            &self.rows.columns,
            &rows.columns,
            &self.connection.attributes.borrow(),
        );
        self.rows = rows;
        self.cursor = 0;
        self.clear_sqlite_rows();
    }
}

/// The next row of a statement, whose values go to PHP.
pub enum NextRow<'a> {
    Values(std::slice::IterMut<'a, Value>),
    Sqlite(phera_sqlite::TakenRow<'a>),
}

impl<'a> NextRow<'a> {
    /// The next row, first of those in `values`.
    pub fn take(
        values: &'a mut RowBuffer,
        cursor: &mut usize,
        batch: &'a mut phera_sqlite::Batch,
        batch_row: &mut usize,
    ) -> Option<Self> {
        if let Some(row) = values.get_mut(*cursor) {
            *cursor += 1;
            return Some(Self::Values(row.iter_mut()));
        }
        if *batch_row < batch.len() {
            *batch_row += 1;
            return Some(Self::Sqlite(batch.take_row(*batch_row - 1)));
        }
        None
    }
}

impl Iterator for NextRow<'_> {
    type Item = Value;

    #[inline]
    fn next(&mut self) -> Option<Value> {
        match self {
            Self::Values(values) => values.next().map(std::mem::take),
            Self::Sqlite(cells) => cells.next().map(crate::drivers::sqlite::statement::value),
        }
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        match self {
            Self::Values(values) => values.size_hint(),
            Self::Sqlite(cells) => cells.size_hint(),
        }
    }
}

impl ExactSizeIterator for NextRow<'_> {}

pub fn state(this: Option<&Shared<Object>>) -> Result<Rc<RefCell<Statement>>, NativeError> {
    let object = this.ok_or_else(|| NativeError::error("PDOStatement object is missing"))?;
    object
        .native
        .borrow()
        .as_ref()
        .and_then(|native| native.downcast_ref::<Rc<RefCell<Statement>>>())
        .cloned()
        .ok_or_else(|| NativeError::error("PDO object is uninitialized"))
}

pub fn prepare<'a>(
    context: &'a mut dyn Context,
    this: Option<Shared<Object>>,
    arguments: Vec<Value>,
) -> LocalFuture<'a, NativeResult> {
    Box::pin(async move {
        let result = create(context, this.as_ref(), &arguments, false).await?;
        if let Value::Object(object) = &result {
            initialize(context, object).await?;
        }
        Ok(result)
    })
}

pub fn query<'a>(
    context: &'a mut dyn Context,
    this: Option<Shared<Object>>,
    arguments: Vec<Value>,
) -> LocalFuture<'a, NativeResult> {
    Box::pin(async move {
        let result = create(context, this.as_ref(), &arguments, true).await?;
        let Value::Object(object) = &result else {
            return Ok(result);
        };
        initialize(context, object).await?;
        Ok(result)
    })
}

async fn initialize(context: &mut dyn Context, object: &Shared<Object>) -> Result<(), NativeError> {
    let connection = state(Some(object))?.borrow().connection.clone();
    let class = connection.attributes.borrow().statement_class.clone();
    class.initialize(context, object.clone()).await
}

async fn create(
    context: &mut dyn Context,
    this: Option<&Shared<Object>>,
    arguments: &[Value],
    query: bool,
) -> NativeResult {
    let connection = session(this)?;
    let source = args::bytes(arguments, 0);
    let method = if query { "PDO::query" } else { "PDO::prepare" };
    if source.is_empty() {
        return Err(NativeError::value_error(format!(
            "{method}(): Argument #1 ($query) must not be empty"
        )));
    }
    if !query && args::array(arguments, 1).is_some_and(|options| !options.is_empty()) {
        return Err(unsupported("Statement driver options"));
    }
    let attributes = connection.attributes.borrow().clone();
    let row_class = if query {
        crate::fetch_class::RowClass::configured(context, arguments, 1, "PDO::query").await?
    } else {
        None
    };
    let configuration = if query {
        crate::fetch_options::validate(
            crate::fetch_options::Method::Query,
            arguments,
            attributes.fetch,
            0,
            attributes.fetch_flags,
        )?
    } else {
        crate::fetch_options::Configuration {
            mode: attributes.fetch,
            column: 0,
            has_column: true,
            flags: attributes.fetch_flags,
        }
    };
    let parsed = connection
        .driver
        .parse_sql(source.to_vec(), connection.name)
        .await;
    let sql = match parsed {
        Ok(sql) => sql,
        Err(error) => return connection.fail(context, error, method),
    };
    if connection.name == DriverName::Sqlite
        && let Err(error) = connection.driver.locate_sqlite_files(context, source).await
    {
        return connection.fail(context, error, method);
    }
    let prepared = if attributes.emulate {
        Prepared::Emulated
    } else if attributes.pgsql_disable_prepares {
        Prepared::PostgresUnnamed
    } else if connection.name == DriverName::Postgres {
        let number = connection.statement_sequence.get() + 1;
        connection.statement_sequence.set(number);
        Prepared::PostgresDeferred { number }
    } else {
        let result = connection.driver.prepare(&sql, 0).await;
        match result {
            Ok(prepared) => prepared,
            // As in PHP, what the server cannot prepare it gets as text.
            Err(DbError {
                code: Some(NOT_IN_PREPARED),
                ..
            }) => Prepared::Emulated,
            Err(error) => return connection.fail(context, error, method),
        }
    };
    if let (Prepared::Sqlite(handle), Some(object)) = (&prepared, this) {
        handle.work_for(context, object);
    }
    let statement = new_statement(connection, sql, prepared, configuration, row_class);
    let class = attributes.statement_class.name;
    let result = publish(
        context,
        &class,
        args::value(arguments, 0).clone(),
        statement,
    )?;
    let Value::Object(object) = &result else {
        return Ok(result);
    };
    if query {
        let executed = execute_named(context, Some(object.clone()), Vec::new(), method).await;
        if executed.is_err() || matches!(&executed, Ok(Value::Boolean(Flag::False))) {
            let statement = state(Some(object))?;
            let statement = statement.borrow();
            *statement.connection.error.borrow_mut() = statement.error.clone();
            return executed;
        }
    }
    Ok(result)
}

fn new_statement(
    connection: Rc<Session>,
    sql: Sql,
    prepared: Prepared,
    configuration: crate::fetch_options::Configuration,
    row_class: Option<crate::fetch_class::RowClass>,
) -> Rc<RefCell<Statement>> {
    // These two describe a new statement with the last error of the connection.
    let error = if connection.name != DriverName::Mysql {
        connection
            .last_error
            .borrow()
            .clone()
            .map_or(ErrorState::Unused, ErrorState::UnusedDriver)
    } else {
        ErrorState::Unused
    };
    connection.success();
    Rc::new(RefCell::new(Statement {
        postgres_lazy: connection.name == DriverName::Postgres
            && !connection.attributes.borrow().pgsql_prefetch,
        connection,
        sql: Rc::new(sql),
        prepared,
        stream_owner: None,
        bindings: Bindings::default(),
        rows: Rows::default(),
        keys: ColumnKeys::default(),
        cursor: 0,
        fetch: configuration.mode,
        column: configuration.column,
        fetch_flags: configuration.flags,
        row_class,
        error,
        sqlite_executed: false,
        sqlite_columns: None,
        sqlite_batch: phera_sqlite::Batch::default(),
        sqlite_row: 0,
        sqlite_failed: None,
    }))
}

/// Makes the statement's PHP object.
fn publish(
    context: &mut dyn Context,
    class: &str,
    source: Value,
    statement: Rc<RefCell<Statement>>,
) -> NativeResult {
    let mut properties = PhpArray::new();
    properties.insert(ArrayKey::str("queryString"), source);
    let result = context.create_object(class, properties)?;
    let Value::Object(object) = &result else {
        return Err(NativeError::error(
            "PDOStatement allocation did not create an object",
        ));
    };
    *object.native.borrow_mut() = Some(Box::new(statement));
    Ok(result)
}

pub fn prepare_now(
    context: &mut dyn Context,
    this: &Shared<Object>,
    arguments: &[Value],
) -> Option<NativeResult> {
    create_now(context, this, arguments, false)
}

pub fn query_now(
    context: &mut dyn Context,
    this: &Shared<Object>,
    arguments: &[Value],
) -> Option<NativeResult> {
    create_now(context, this, arguments, true)
}

/// `prepare($sql)` and `query($sql)` for SQLite, if they can finish at once.
fn create_now(
    context: &mut dyn Context,
    this: &Shared<Object>,
    arguments: &[Value],
    query: bool,
) -> Option<NativeResult> {
    let connection = session(Some(this)).ok()?;
    let database = connection.driver.sqlite()?;
    let [source] = arguments else { return None };
    let sql = std::str::from_utf8(source.as_str_bytes()?).ok()?;
    let configuration = {
        let attributes = connection.attributes.borrow();
        if sql.is_empty()
            || attributes.emulate
            || !attributes.statement_class.is_default()
            || matches!(attributes.fetch, FetchMode::Class)
        {
            return None;
        }
        crate::fetch_options::Configuration {
            mode: attributes.fetch,
            column: 0,
            has_column: true,
            flags: attributes.fetch_flags,
        }
    };
    let method = if query { "PDO::query" } else { "PDO::prepare" };
    let prepared = match database.try_prepare(sql)? {
        Ok(statement) => {
            statement.work_for(context, this);
            Prepared::Sqlite(Rc::new(statement))
        }
        Err(error) => {
            let error = crate::drivers::sqlite::error(error);
            return Some(connection.fail(context, error, method));
        }
    };
    let sql = Sql::sqlite(sql.into());
    let statement = new_statement(connection.clone(), sql, prepared, configuration, None);
    if query {
        let executed = crate::drivers::sqlite::now::run(context, &statement, None, method)?;
        if executed.is_err() || matches!(&executed, Ok(Value::Boolean(Flag::False))) {
            *connection.error.borrow_mut() = statement.borrow().error.clone();
            return Some(executed);
        }
    }
    Some(publish(context, "PDOStatement", source.clone(), statement))
}

pub fn bind_value(
    context: &mut dyn Context,
    this: Option<Shared<Object>>,
    arguments: Vec<Value>,
) -> LocalFuture<'_, NativeResult> {
    bind(context, this, arguments, BIND_VALUE)
}

pub fn bind_param(
    context: &mut dyn Context,
    this: Option<Shared<Object>>,
    arguments: Vec<Value>,
) -> LocalFuture<'_, NativeResult> {
    bind(context, this, arguments, BIND_PARAM)
}

const BIND_VALUE: &str = "PDOStatement::bindValue";
const BIND_PARAM: &str = "PDOStatement::bindParam";

/// Only an object has to wait, for its `__toString()`.
pub fn bind_value_now(
    context: &mut dyn Context,
    this: &Shared<Object>,
    arguments: &[Value],
) -> Option<NativeResult> {
    let bound = requested(arguments, BIND_VALUE).and_then(|(key, mut binding)| {
        if !binding.register_now(context)? {
            return Ok(None);
        }
        insert(context, Some(this), arguments, key, binding, BIND_VALUE).map(Some)
    });
    bound.transpose()
}

fn bind<'a>(
    context: &'a mut dyn Context,
    this: Option<Shared<Object>>,
    arguments: Vec<Value>,
    method: &'static str,
) -> LocalFuture<'a, NativeResult> {
    Box::pin(async move {
        let (key, mut binding) = requested(&arguments, method)?;
        binding.register(context).await?;
        insert(context, this.as_ref(), &arguments, key, binding, method)
    })
}

fn requested(arguments: &[Value], method: &str) -> Result<(Key, Binding), NativeError> {
    if args::int(arguments, 3).unwrap_or(0) != 0 || !args::value(arguments, 4).is_null() {
        return Err(unsupported("Output parameter bindings"));
    }
    let key = parameters::key(args::value(arguments, 0), Some(method))?;
    let binding = Binding {
        value: args::value(arguments, 1).clone(),
        kind: ParameterType::parse(args::int(arguments, 2).unwrap_or(PARAM_STR))?,
    };
    Ok((key, binding))
}

fn insert(
    context: &mut dyn Context,
    this: Option<&Shared<Object>>,
    arguments: &[Value],
    key: Key,
    binding: Binding,
    method: &str,
) -> NativeResult {
    let state = state(this)?;
    let name = args::value(arguments, 0).as_str_bytes().is_some();
    if !takes_key(&state.borrow(), &key, name) {
        return refuse_key(&state, context, &key, name, method);
    }
    add(&mut state.borrow_mut(), key, binding);
    Ok(Value::Bool(true))
}

#[cold]
fn refuse_key(
    state: &RefCell<Statement>,
    context: &mut dyn Context,
    key: &Key,
    name: bool,
    method: &str,
) -> NativeResult {
    let connection = state.borrow().connection.clone();
    let mysql = connection.name == DriverName::Mysql;
    let has_names = state.borrow().sql.has_names();
    let error = DbError::parameter(&if mysql && !has_names {
        String::new()
    } else if !mysql && name {
        format!(":{key}")
    } else {
        "parameter was not defined".into()
    });
    if connection.name == DriverName::Postgres {
        // For its driver this is an error of the connection.
        *connection.last_error.borrow_mut() = Some(error.clone());
    }
    let mode = connection.attributes.borrow().errors;
    if mysql && has_names && matches!(mode, ErrorMode::Silent) {
        // PDO itself looks for the name, and warns in the silent mode as well.
        return keep_error(state, error).report(context, ErrorMode::Warning, method);
    }
    fail(state, context, error, method)
}

fn add(statement: &mut Statement, key: Key, mut binding: Binding) {
    if statement.connection.name == DriverName::Postgres
        && matches!(statement.prepared, Prepared::Emulated)
        && binding.kind == ParameterType::Bool
    {
        // The SQL text gets what the value is now, also of a variable.
        let value = to_bool(&binding.value.deref());
        binding = Binding {
            value: Value::from(if value { "t" } else { "f" }),
            kind: ParameterType::String,
        };
    }
    statement.bindings.insert(key, binding);
}

/// Statements that a server prepared refuse a parameter that they do not have
/// here, the others in `execute()`. For them the name `'1'` is no position.
fn takes_key(statement: &Statement, key: &Key, name: bool) -> bool {
    let sql = &statement.sql;
    match statement.prepared {
        Prepared::PostgresDeferred { .. }
        | Prepared::Postgres { .. }
        | Prepared::PostgresUnnamed => {
            has_name(sql, key) || !name && (sql.parameters.is_empty() || has_position(sql, key))
        }
        Prepared::Mysql(_) => has_name(sql, key) || !name && has_position(sql, key),
        _ => true,
    }
}

/// `bindValue(1, $id, PDO::PARAM_INT)` in the interpreter loop. `None`, with
/// nothing changed, for what can warn, fail or run PHP code.
pub fn bind_value_directly(this: &Object, arguments: &[Option<Value>]) -> Option<Value> {
    let (key, value, kind) = match arguments {
        [Some(key), Some(value)] => (key, value, PARAM_STR),
        [Some(key), Some(value), Some(Value::Int(kind))] => (key, value, *kind),
        _ => return None,
    };
    let name = key.as_str_bytes().is_some();
    let key = parameters::key(key, Some(BIND_VALUE)).ok()?;
    let mut binding = Binding {
        kind: ParameterType::parse(kind).ok()?,
        value: value.clone(),
    };
    if !binding.register_silently() {
        return None;
    }
    let native = this.native.try_borrow().ok()?;
    let mut statement = native
        .as_ref()?
        .downcast_ref::<Rc<RefCell<Statement>>>()?
        .try_borrow_mut()
        .ok()?;
    if !takes_key(&statement, &key, name) {
        return None;
    }
    add(&mut statement, key, binding);
    Some(Value::Bool(true))
}

/// `setFetchMode(PDO::FETCH_OBJ)` in the interpreter loop, for the modes that
/// have no other arguments.
pub fn set_mode_directly(this: &Object, arguments: &[Option<Value>]) -> Option<Value> {
    let [Some(Value::Int(number))] = arguments else {
        return None;
    };
    if !matches!(
        *number,
        FETCH_ASSOC | FETCH_NUM | FETCH_BOTH | FETCH_OBJ | FETCH_NAMED | FETCH_KEY_PAIR
    ) {
        return None;
    }
    let native = this.native.try_borrow().ok()?;
    let mut statement = native
        .as_ref()?
        .downcast_ref::<Rc<RefCell<Statement>>>()?
        .try_borrow_mut()
        .ok()?;
    statement.fetch = FetchMode::parse(*number, statement.fetch).ok()?;
    statement.column = 0;
    statement.fetch_flags = 0;
    Some(Value::Bool(true))
}

pub fn row_count(_: &mut dyn Context, this: Option<&Shared<Object>>, _: &[Value]) -> NativeResult {
    Ok(Value::Int(state(this)?.borrow().rows.affected as i64))
}

pub fn column_count(
    _: &mut dyn Context,
    this: Option<&Shared<Object>>,
    _: &[Value],
) -> NativeResult {
    Ok(Value::Int(state(this)?.borrow().rows.columns.len() as i64))
}

pub fn close(_: &mut dyn Context, this: Option<&Shared<Object>>, _: &[Value]) -> NativeResult {
    let state = state(this)?;
    let mut statement = state.borrow_mut();
    statement.forget_error();
    statement.close_cursor();
    Ok(Value::Bool(true))
}

pub fn error_code(_: &mut dyn Context, this: Option<&Shared<Object>>, _: &[Value]) -> NativeResult {
    Ok(state(this)?.borrow().error.code())
}

pub fn error_info(_: &mut dyn Context, this: Option<&Shared<Object>>, _: &[Value]) -> NativeResult {
    state(this)?.borrow().error.info()
}

pub fn unsupported_method(
    _: &mut dyn Context,
    _: Option<&Shared<Object>>,
    _: &[Value],
) -> NativeResult {
    Err(unsupported("This PDOStatement operation"))
}
