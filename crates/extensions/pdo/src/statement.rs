//! Prepared statements retain their PDO connection: `$stmt = $pdo->prepare('SELECT :id')`.

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;

use phera_extension_api::{
    ArrayKey, Context, LocalFuture, NativeError, NativeResult, Object, PhpArray, Value, args,
};

use crate::column_keys::ColumnKeys;
use crate::connection::{Session, session};
use crate::constants::PARAM_STR;
use crate::drivers::{Prepared, Rows};
use crate::errors::{DbError, ErrorState, unsupported};
use crate::fetch::FetchMode;
use crate::parameters::{self, Binding, Bindings, ParameterType};
use crate::placeholders::Sql;
use crate::statement_execute::{execute_named, fail};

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
}

impl Statement {
    pub fn set_rows(&mut self, rows: Rows) {
        self.keys.describe(
            &self.rows.columns,
            &rows.columns,
            &self.connection.attributes.borrow(),
        );
        self.rows = rows;
        self.cursor = 0;
    }
}

pub fn state(this: Option<&Rc<Object>>) -> Result<Rc<RefCell<Statement>>, NativeError> {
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
    this: Option<Rc<Object>>,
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
    this: Option<Rc<Object>>,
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

async fn initialize(context: &mut dyn Context, object: &Rc<Object>) -> Result<(), NativeError> {
    let connection = state(Some(object))?.borrow().connection.clone();
    let class = connection.attributes.borrow().statement_class.clone();
    class.initialize(context, object.clone()).await
}

async fn create(
    context: &mut dyn Context,
    this: Option<&Rc<Object>>,
    arguments: &[Value],
    query: bool,
) -> NativeResult {
    let connection = session(this)?;
    let source = args::string(arguments, 0)
        .map(|s| s.to_string_lossy())
        .unwrap_or_default();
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
            flags: attributes.fetch_flags,
        }
    };
    let parsed = connection
        .driver
        .parse_sql(source.clone(), connection.name)
        .await;
    let sql = match parsed {
        Ok(sql) => sql,
        Err(error) => return connection.fail(context, error, method),
    };
    if connection.name == crate::dsn::DriverName::Sqlite
        && let Err(error) = connection
            .driver
            .locate_sqlite_files(context, &source)
            .await
    {
        return connection.fail(context, error, method);
    }
    let mut first = None;
    let prepared = if attributes.emulate {
        Prepared::Emulated
    } else if attributes.pgsql_disable_prepares {
        Prepared::PostgresUnnamed
    } else if connection.name == crate::dsn::DriverName::Postgres {
        let number = connection.statement_sequence.get() + 1;
        connection.statement_sequence.set(number);
        Prepared::PostgresDeferred { number }
    } else if query
        && connection.name == crate::dsn::DriverName::Sqlite
        && attributes.statement_class.name.as_ref() == "PDOStatement"
    {
        match connection.driver.prepare_sqlite_query(&sql).await {
            Ok(query) => {
                first = query.first;
                Prepared::Sqlite(Rc::new(query.statement))
            }
            Err(error) => return connection.fail(context, error, method),
        }
    } else {
        let result = connection.driver.prepare(&sql, 0).await;
        match result {
            Ok(prepared) => prepared,
            Err(error) => return connection.fail(context, error, method),
        }
    };
    let mut properties = PhpArray::new();
    properties.insert(ArrayKey::str("queryString"), Value::from(source));
    let result = context.create_object(&attributes.statement_class.name, properties)?;
    let Value::Object(object) = &result else {
        return Err(NativeError::error(
            "PDOStatement allocation did not create an object",
        ));
    };
    let error = if connection.name == crate::dsn::DriverName::Postgres {
        connection
            .last_error
            .borrow()
            .clone()
            .map_or(ErrorState::Unused, ErrorState::UnusedDriver)
    } else {
        ErrorState::Unused
    };
    connection.success();
    *object.native.borrow_mut() = Some(Box::new(Rc::new(RefCell::new(Statement {
        postgres_lazy: connection.name == crate::dsn::DriverName::Postgres
            && !attributes.pgsql_prefetch,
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
    }))));
    if query {
        let executed = if let Some(execution) = first {
            crate::drivers::sqlite::statement::finish(
                context,
                state(Some(object))?.as_ref(),
                execution,
                method,
            )
        } else {
            execute_named(context, Some(object.clone()), Vec::new(), method).await
        };
        if executed.is_err() || matches!(&executed, Ok(Value::Bool(false))) {
            let statement = state(Some(object))?;
            let statement = statement.borrow();
            *statement.connection.error.borrow_mut() = statement.error.clone();
            return executed;
        }
    }
    Ok(result)
}

pub fn bind_value(
    context: &mut dyn Context,
    this: Option<&Rc<Object>>,
    arguments: &[Value],
) -> NativeResult {
    bind(context, this, arguments, "PDOStatement::bindValue")
}

pub fn bind_param(
    context: &mut dyn Context,
    this: Option<&Rc<Object>>,
    arguments: &[Value],
) -> NativeResult {
    bind(context, this, arguments, "PDOStatement::bindParam")
}

fn bind(
    context: &mut dyn Context,
    this: Option<&Rc<Object>>,
    arguments: &[Value],
    method: &str,
) -> NativeResult {
    if args::int(arguments, 3).unwrap_or(0) != 0 || !args::value(arguments, 4).is_null() {
        return Err(unsupported("Output parameter bindings"));
    }
    let state = state(this)?;
    let key = parameters::key(args::value(arguments, 0), Some(method))?;
    let invalid = {
        let statement = state.borrow();
        if matches!(
            statement.prepared,
            Prepared::PostgresDeferred { .. } | Prepared::Postgres { .. }
        ) {
            let valid = crate::native_parameters::valid_key(&statement.sql, &key)
                || (statement.sql.parameters.is_empty() && key.parse::<usize>().is_ok());
            if valid {
                None
            } else {
                let detail = match args::value(arguments, 0) {
                    Value::InternedStr(_) | Value::String(_) => format!(":{key}"),
                    _ => "parameter was not defined".into(),
                };
                Some(DbError::parameter(&detail))
            }
        } else {
            None
        }
    };
    if let Some(error) = invalid {
        return fail(&state, context, error, method);
    }
    let kind = ParameterType::parse(args::int(arguments, 2).unwrap_or(PARAM_STR))?;
    let mut binding = Binding {
        value: args::value(arguments, 1).clone(),
        kind,
    };
    // Conversion errors are immediate for bindValue; references are read at
    // execute time. pdo_sqlite converts the bound variable itself at once.
    if state.borrow().connection.name == crate::dsn::DriverName::Sqlite {
        crate::drivers::sqlite::bindings::normalize(context, &mut binding)?;
    } else if !binding.value.is_reference() {
        binding.read(context)?;
    }
    state.borrow_mut().bindings.insert(key, binding);
    Ok(Value::Bool(true))
}

pub fn row_count(_: &mut dyn Context, this: Option<&Rc<Object>>, _: &[Value]) -> NativeResult {
    Ok(Value::Int(state(this)?.borrow().rows.affected as i64))
}

pub fn column_count(_: &mut dyn Context, this: Option<&Rc<Object>>, _: &[Value]) -> NativeResult {
    Ok(Value::Int(state(this)?.borrow().rows.columns.len() as i64))
}

pub fn close(_: &mut dyn Context, this: Option<&Rc<Object>>, _: &[Value]) -> NativeResult {
    let state = state(this)?;
    let mut statement = state.borrow_mut();
    statement.sqlite_executed = false;
    statement.rows.values.clear();
    statement.cursor = 0;
    Ok(Value::Bool(true))
}

pub fn error_code(_: &mut dyn Context, this: Option<&Rc<Object>>, _: &[Value]) -> NativeResult {
    Ok(state(this)?.borrow().error.code())
}

pub fn error_info(_: &mut dyn Context, this: Option<&Rc<Object>>, _: &[Value]) -> NativeResult {
    state(this)?.borrow().error.info()
}

pub fn unsupported_method(
    _: &mut dyn Context,
    _: Option<&Rc<Object>>,
    _: &[Value],
) -> NativeResult {
    Err(unsupported("This PDOStatement operation"))
}
