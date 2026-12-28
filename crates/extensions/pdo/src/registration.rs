//! Native method signatures match PHP: `$pdo->query(query: 'SELECT 1', fetchMode: PDO::FETCH_NUM)`.

use phera_extension_api::{
    ClassEntry, ClassHooks, ConstantValue, FunctionEntry, MethodEntry, NativeClone, Param,
    ParamType, PropertyEntry, Registry, Visibility,
};

use crate::{attributes, connection, constants, statement, transactions};

static CONNECTION: ClassHooks = ClassHooks {
    clone: Some(NativeClone::Forbidden),
    fork: Some(connection::fork_session),
    ..ClassHooks::EMPTY
};

static STATEMENT: ClassHooks = ClassHooks {
    clone: Some(NativeClone::Forbidden),
    fork: Some(refuse_fork),
    iterator: Some(crate::iteration::iterator),
    ..ClassHooks::EMPTY
};

pub fn register(registry: &mut Registry) {
    registry.class(ClassEntry {
        parent: Some("RuntimeException"),
        properties: const {
            &[PropertyEntry::new(
                "errorInfo",
                ConstantValue::Null,
                Visibility::Public,
            )]
        },
        ..ClassEntry::class("PDOException")
    });
    registry.class(ClassEntry {
        constants: constants::CONSTANTS,
        deprecated_constants: constants::DRIVER_DEPRECATED,
        methods: PDO_METHODS,
        hooks: Some(&CONNECTION),
        ..ClassEntry::class("PDO")
    });
    for (name, constants) in [
        ("Pdo\\Pgsql", constants::PGSQL),
        ("Pdo\\Mysql", constants::MYSQL),
    ] {
        registry.class(ClassEntry {
            parent: Some("PDO"),
            constants,
            ..ClassEntry::class(name)
        });
    }
    registry.class(ClassEntry {
        parent: Some("PDO"),
        constants: crate::constants::SQLITE,
        methods: SQLITE_METHODS,
        ..ClassEntry::class("Pdo\\Sqlite")
    });
    registry.class(ClassEntry {
        properties: const {
            &[PropertyEntry::new(
                "queryString",
                ConstantValue::String(""),
                Visibility::Public,
            )]
        },
        interfaces: &["IteratorAggregate"],
        methods: STATEMENT_METHODS,
        hooks: Some(&STATEMENT),
        ..ClassEntry::class("PDOStatement")
    });
    registry.function(FunctionEntry::sync("pdo_drivers", &[], connection::drivers));
}

const PDO_METHODS: &[MethodEntry] = &[
    MethodEntry::public_async(
        "__construct",
        &[
            Param::new("dsn", ParamType::String),
            Param::new("username", ParamType::String)
                .nullable()
                .with_default(ConstantValue::Null),
            Param::new("password", ParamType::String)
                .nullable()
                .with_default(ConstantValue::Null)
                .sensitive(),
            Param::new("options", ParamType::Array)
                .nullable()
                .with_default(ConstantValue::Null),
        ],
        connection::construct,
    ),
    MethodEntry::public_async(
        "connect",
        &[
            Param::new("dsn", ParamType::String),
            Param::new("username", ParamType::String)
                .nullable()
                .with_default(ConstantValue::Null),
            Param::new("password", ParamType::String)
                .nullable()
                .with_default(ConstantValue::Null)
                .sensitive(),
            Param::new("options", ParamType::Array)
                .nullable()
                .with_default(ConstantValue::Null),
        ],
        connection::connect,
    )
    .static_()
    .returning("static"),
    MethodEntry::public_async("beginTransaction", &[], transactions::begin)
        .with_ready(transactions::begin_now)
        .tentative_return("bool"),
    MethodEntry::public_async("commit", &[], transactions::commit)
        .with_ready(transactions::commit_now)
        .tentative_return("bool"),
    MethodEntry::public("errorCode", &[], connection::error_code).tentative_return("?string"),
    MethodEntry::public("errorInfo", &[], connection::error_info).tentative_return("array"),
    MethodEntry::public_async(
        "exec",
        &[Param::new("statement", ParamType::String)],
        connection::exec,
    )
    .with_ready(crate::drivers::sqlite::now::exec)
    .tentative_return("int|false"),
    MethodEntry::public_async(
        "getAttribute",
        &[Param::new("attribute", ParamType::Int)],
        attributes::get,
    )
    .tentative_return("mixed"),
    MethodEntry::public("getAvailableDrivers", &[], connection::available)
        .static_()
        .tentative_return("array"),
    MethodEntry::public_async("inTransaction", &[], transactions::active)
        .with_ready(crate::drivers::sqlite::now::in_transaction)
        .tentative_return("bool"),
    MethodEntry::public_async(
        "lastInsertId",
        &[Param::new("name", ParamType::String)
            .nullable()
            .with_default(ConstantValue::Null)],
        connection::last_id,
    )
    .with_ready(crate::drivers::sqlite::now::last_id)
    .tentative_return("string|false"),
    MethodEntry::public_async(
        "prepare",
        &[
            Param::new("query", ParamType::String),
            Param::new("options", ParamType::Array).with_default(ConstantValue::EmptyArray),
        ],
        statement::prepare,
    )
    .with_ready(statement::prepare_now)
    .tentative_return("PDOStatement|false"),
    MethodEntry::public_async(
        "query",
        &[
            Param::new("query", ParamType::String),
            Param::new("fetchMode", ParamType::Int)
                .nullable()
                .with_default(ConstantValue::Null),
            Param::new("fetchModeArgs", ParamType::Mixed).variadic(),
        ],
        statement::query,
    )
    .with_ready(statement::query_now)
    .tentative_return("PDOStatement|false"),
    MethodEntry::public_async(
        "quote",
        &[
            Param::new("string", ParamType::String),
            Param::new("type", ParamType::Int)
                .with_default(ConstantValue::Int(constants::PARAM_STR)),
        ],
        connection::quote,
    )
    .tentative_return("string|false"),
    MethodEntry::public_async("rollBack", &[], transactions::rollback)
        .with_ready(transactions::rollback_now)
        .tentative_return("bool"),
    MethodEntry::public_async(
        "setAttribute",
        &[
            Param::new("attribute", ParamType::Int),
            Param::new("value", ParamType::Mixed),
        ],
        attributes::set,
    )
    .tentative_return("bool"),
    MethodEntry::public(
        "pgsqlCopyFromArray",
        &[
            Param::new("tableName", ParamType::String),
            Param::new("rows", ParamType::Iterable),
            Param::new("separator", ParamType::String).optional(),
            Param::new("nullAs", ParamType::String).optional(),
            Param::new("fields", ParamType::String)
                .nullable()
                .optional(),
        ],
        statement::unsupported_method,
    ),
    MethodEntry::public(
        "pgsqlCopyFromFile",
        &[
            Param::new("tableName", ParamType::String),
            Param::new("filename", ParamType::String),
            Param::new("separator", ParamType::String).optional(),
            Param::new("nullAs", ParamType::String).optional(),
            Param::new("fields", ParamType::String)
                .nullable()
                .optional(),
        ],
        statement::unsupported_method,
    ),
    MethodEntry::public(
        "pgsqlCopyToArray",
        &[
            Param::new("tableName", ParamType::String),
            Param::new("separator", ParamType::String).optional(),
            Param::new("nullAs", ParamType::String).optional(),
            Param::new("fields", ParamType::String)
                .nullable()
                .optional(),
        ],
        statement::unsupported_method,
    ),
    MethodEntry::public(
        "pgsqlCopyToFile",
        &[
            Param::new("tableName", ParamType::String),
            Param::new("filename", ParamType::String),
            Param::new("separator", ParamType::String).optional(),
            Param::new("nullAs", ParamType::String).optional(),
            Param::new("fields", ParamType::String)
                .nullable()
                .optional(),
        ],
        statement::unsupported_method,
    ),
];

const STATEMENT_METHODS: &[MethodEntry] = &[
    MethodEntry::public_async(
        "execute",
        &[Param::new("params", ParamType::Array).nullable().optional()],
        crate::statement_execute::execute,
    )
    .with_ready(crate::drivers::sqlite::now::execute),
    MethodEntry::public_async(
        "bindValue",
        &[
            Param::new("param", ParamType::IntOrString),
            Param::new("value", ParamType::Mixed),
            Param::new("type", ParamType::Int).optional(),
        ],
        statement::bind_value,
    )
    .with_ready(statement::bind_value_now)
    .with_direct(statement::bind_value_directly),
    MethodEntry::public_async(
        "bindParam",
        &[
            Param::new("param", ParamType::IntOrString),
            Param::new("var", ParamType::Mixed).by_ref(),
            Param::new("type", ParamType::Int).optional(),
            Param::new("maxLength", ParamType::Int).optional(),
            Param::new("driverOptions", ParamType::Mixed)
                .nullable()
                .optional(),
        ],
        statement::bind_param,
    ),
    MethodEntry::public_async(
        "fetch",
        &[
            Param::new("mode", ParamType::Int).optional(),
            Param::new("cursorOrientation", ParamType::Int).optional(),
            Param::new("cursorOffset", ParamType::Int).optional(),
        ],
        crate::drivers::sqlite::fetch::fetch,
    )
    .with_ready(crate::drivers::sqlite::now::fetch),
    MethodEntry::public_async(
        "fetchAll",
        &[
            Param::new("mode", ParamType::Int).optional(),
            Param::new("args", ParamType::Mixed).variadic(),
        ],
        crate::drivers::sqlite::fetch::all,
    )
    .with_ready(crate::drivers::sqlite::now::all),
    MethodEntry::public_async(
        "fetchColumn",
        &[Param::new("column", ParamType::Int).optional()],
        crate::drivers::sqlite::fetch::column,
    )
    .with_ready(crate::drivers::sqlite::now::column),
    MethodEntry::public_async(
        "setFetchMode",
        &[
            Param::new("mode", ParamType::Int),
            Param::new("args", ParamType::Mixed).variadic(),
        ],
        crate::drivers::sqlite::fetch::set_mode,
    )
    .with_direct(statement::set_mode_directly),
    MethodEntry::public_async("closeCursor", &[], crate::drivers::sqlite::fetch::close)
        .with_ready(crate::drivers::sqlite::now::close),
    MethodEntry::public("columnCount", &[], statement::column_count),
    MethodEntry::public("rowCount", &[], statement::row_count),
    MethodEntry::public("errorCode", &[], statement::error_code),
    MethodEntry::public("errorInfo", &[], statement::error_info),
    MethodEntry::public_async(
        "fetchObject",
        &[
            Param::new("class", ParamType::String).nullable().optional(),
            Param::new("constructorArgs", ParamType::Array).optional(),
        ],
        crate::drivers::sqlite::fetch::object,
    )
    .with_ready(crate::drivers::sqlite::now::object),
    MethodEntry::public(
        "bindColumn",
        &[
            Param::new("column", ParamType::IntOrString),
            Param::new("var", ParamType::Mixed).by_ref(),
            Param::new("type", ParamType::Int).optional(),
            Param::new("maxLength", ParamType::Int).optional(),
            Param::new("driverOptions", ParamType::Mixed).optional(),
        ],
        statement::unsupported_method,
    ),
    MethodEntry::public_async(
        "getColumnMeta",
        &[Param::new("column", ParamType::Int)],
        crate::metadata::get,
    ),
    MethodEntry::public("nextRowset", &[], statement::unsupported_method),
    MethodEntry::public_async("getIterator", &[], crate::iteration::get_iterator)
        .returning("Iterator"),
    MethodEntry::public("debugDumpParams", &[], statement::unsupported_method),
    MethodEntry::public(
        "getAttribute",
        &[Param::new("name", ParamType::Int)],
        crate::drivers::sqlite::methods::statement_attribute,
    ),
    MethodEntry::public(
        "setAttribute",
        &[
            Param::new("attribute", ParamType::Int),
            Param::new("value", ParamType::Mixed),
        ],
        statement::unsupported_method,
    ),
];

const SQLITE_METHODS: &[MethodEntry] = &[MethodEntry::public(
    "loadExtension",
    &[Param::new("name", ParamType::String)],
    crate::drivers::sqlite::methods::load,
)];

/// A statement belongs to the session that prepared it, and a fork has a
/// session of its own: prepare it again after `Phera\snapshot()`.
fn refuse_fork(
    _object: &phera_extension_api::Object,
    _state: &dyn std::any::Any,
    _fork: &mut phera_extension_api::value::Fork<'_>,
) -> Result<Box<dyn std::any::Any>, String> {
    Err("a prepared statement belongs to the session of one request; prepare it after Phera\\snapshot()".into())
}
