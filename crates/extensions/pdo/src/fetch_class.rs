//! `fetchObject(Row::class)` hydrates columns before invoking Row's constructor.
//! `PDO::FETCH_PROPS_LATE` invokes the constructor before publishing columns.

use phera_extension_api::value::Shared;
use std::cell::Cell;

use phera_extension_api::reflection::{ClassSelector, MemberKind};
use phera_extension_api::{
    ArrayKey, Context, NativeError, NativeResult, Object, PhpArray, Value, args,
};

use crate::constants::{
    FETCH_CLASS, FETCH_CLASSTYPE, FETCH_GROUPING, FETCH_KNOWN_BITS, FETCH_MODE_BITS,
    FETCH_PROPS_LATE, FETCH_SERIALIZE,
};
use crate::fetch::{ValueOptions, stringify};
use crate::statement::{NextRow, Statement, state};

#[derive(Clone, Copy)]
enum HydrationOrder {
    PropertiesFirst,
    ConstructorFirst,
}

impl HydrationOrder {
    fn of(mode: i64) -> Self {
        if mode & FETCH_PROPS_LATE != 0 {
            Self::ConstructorFirst
        } else {
            Self::PropertiesFirst
        }
    }
}

#[derive(Clone)]
pub struct RowClass {
    name: String,
    arguments: Option<Shared<PhpArray>>,
    order: HydrationOrder,
}

impl RowClass {
    pub async fn configured(
        context: &mut dyn Context,
        arguments: &[Value],
        offset: usize,
        function: &str,
    ) -> Result<Option<Self>, NativeError> {
        let mode = args::int(arguments, offset).unwrap_or(0);
        if mode & FETCH_MODE_BITS != FETCH_CLASS {
            return Ok(None);
        }
        if mode < 0 || mode & !FETCH_KNOWN_BITS != 0 {
            let number = offset + 1;
            let name = if offset == 0 { "mode" } else { "fetchMode" };
            return Err(NativeError::value_error(format!(
                "{function}(): Argument #{number} (${name}) must be a bitmask of PDO::FETCH_* constants"
            )));
        }
        if mode & (FETCH_CLASSTYPE | FETCH_SERIALIZE | FETCH_GROUPING) != 0 {
            return Err(crate::errors::unsupported("This PDO fetch class flag"));
        }
        let count = arguments.len();
        let minimum = offset + 2;
        let allow_default = function == "PDOStatement::fetchAll";
        if !allow_default && count < minimum || count > minimum + 1 {
            let relation = if count < minimum {
                "at least"
            } else {
                "at most"
            };
            let limit = if count < minimum {
                minimum
            } else {
                minimum + 1
            };
            return Err(NativeError::argument_count_error(format!(
                "{function}() expects {relation} {limit} arguments for the fetch mode provided, {count} given"
            )));
        }

        let order = HydrationOrder::of(mode);
        let class = args::string(arguments, offset + 1);
        let class_name = class.map_or_else(|| "stdClass".into(), |name| name.to_string_lossy());
        let Some(class) = context.lookup_class(&class_name).await? else {
            return Err(NativeError::type_error(format!(
                "{function}(): Argument #{} must be a valid class",
                offset + 2
            )));
        };
        if class_name == "stdClass"
            && arguments
                .get(offset + 1)
                .is_some_and(|value| !value.is_null() && !value.is_string())
        {
            return Err(NativeError::type_error(format!(
                "{function}(): Argument #{} must be a valid class",
                offset + 2
            )));
        }
        let argument = args::value(arguments, offset + 2);
        let ctor_arguments = match &*argument.deref() {
            Value::Null => None,
            Value::Array(arguments) => Some(arguments.clone()),
            value => {
                return Err(NativeError::type_error(format!(
                    "{function}(): Argument #{} must be of type ?array, {} given",
                    offset + 3,
                    value.type_name()
                )));
            }
        };
        if refuses(context, class.name(), ctor_arguments.as_deref()) {
            return Err(NativeError::value_error(format!(
                "{function}(): Argument #{} must be empty when class provided in argument #{} ($class) does not have a constructor",
                offset + 3,
                offset + 2
            )));
        }
        Ok(Some(Self {
            name: class.name().into(),
            arguments: ctor_arguments,
            order,
        }))
    }

    pub async fn object(
        context: &mut dyn Context,
        this: Option<&Shared<Object>>,
        arguments: &[Value],
    ) -> NativeResult {
        let name = args::string(arguments, 0)
            .map_or_else(|| "stdClass".into(), |name| name.to_string_lossy());
        let Some(class) = context.lookup_class(&name).await? else {
            // PHP prints the name as a C string.
            let name = name.split('\0').next().unwrap_or_default();
            return Err(NativeError::type_error(format!(
                "PDOStatement::fetchObject(): Argument #1 ($class) must be a valid class name, {name} given"
            )));
        };
        let caller = Caller::new(Some("PDOStatement->fetchObject"), this, arguments);
        let arguments = args::array(arguments, 1).cloned();
        if refuses(context, class.name(), arguments.as_deref()) {
            return Err(NativeError::value_error(
                "PDOStatement::fetchObject(): Argument #2 ($constructorArgs) must be empty when class provided in argument #1 ($class) does not have a constructor",
            ));
        }
        let class = Self {
            name: class.name().into(),
            arguments,
            order: HydrationOrder::PropertiesFirst,
        };
        class.next(context, caller).await
    }

    /// `fetch(PDO::FETCH_CLASS)` has its own flags, not those of
    /// `setFetchMode()`.
    pub fn with_flags_of(mut self, mode: i64) -> Self {
        if mode != 0 {
            self.order = HydrationOrder::of(mode);
        }
        self
    }

    /// A class of [`Context::plain_row_class`].
    pub fn plain(name: &str) -> Self {
        Self {
            name: name.into(),
            arguments: None,
            order: HydrationOrder::PropertiesFirst,
        }
    }

    /// [`Self::next`] for a class made with [`Self::plain`].
    pub fn next_at_once(&self, context: &mut dyn Context, this: &Shared<Object>) -> NativeResult {
        let object = self.start(context, &mut Vec::new(), Some(this))?;
        Ok(object.map_or(Value::Bool(false), Value::Object))
    }

    pub async fn next(&self, context: &mut dyn Context, caller: Caller<'_>) -> NativeResult {
        let mut fields = Vec::new();
        let Some(object) = self.start(context, &mut fields, caller.statement)? else {
            return Ok(Value::Bool(false));
        };
        if !fields.is_empty() || context.has_constructor(&object) {
            // Boxed, since mostly there is nothing to finish and the future of
            // each fetch would have to hold it.
            let finished = Box::pin(self.finish(context, &object, &mut fields, &caller)).await;
            caller.leave(context);
            finished?;
        }
        Ok(Value::Object(object))
    }

    pub async fn all(&self, context: &mut dyn Context, caller: Caller<'_>) -> NativeResult {
        let remaining = state(caller.statement)?.borrow().rows_left();
        let mut rows = PhpArray::with_capacity(remaining);
        // Only room for the columns, empty again after each row.
        let mut fields = Vec::new();
        let read = loop {
            let object = match self.start(context, &mut fields, caller.statement) {
                Ok(Some(object)) => object,
                Ok(None) => break Ok(Value::from(rows)),
                Err(error) => break Err(error),
            };
            if (!fields.is_empty() || context.has_constructor(&object))
                && let Err(error) = self.finish(context, &object, &mut fields, &caller).await
            {
                break Err(error);
            }
            if let Err(error) = rows.push(Value::Object(object)) {
                break Err(error.into());
            }
        };
        caller.leave(context);
        read
    }

    /// Makes the object of the next row. The columns that could not be set yet
    /// stay in `fields`.
    fn start(
        &self,
        context: &mut dyn Context,
        fields: &mut Vec<(ArrayKey, Value)>,
        this: Option<&Shared<Object>>,
    ) -> Result<Option<Shared<Object>>, NativeError> {
        {
            let state = state(this)?;
            let mut statement = state.borrow_mut();
            let Statement {
                rows,
                keys,
                cursor,
                connection,
                sqlite_batch,
                sqlite_row,
                ..
            } = &mut *statement;
            let Some(row) = NextRow::take(&mut rows.values, cursor, sqlite_batch, sqlite_row)
            else {
                return Ok(None);
            };
            let attributes = ValueOptions::from(&*connection.attributes.borrow());
            for (value, key) in row.zip(keys.get(&rows.columns).keys) {
                let value = stringify(context, value, attributes)?;
                fields.push((key.property.clone(), value));
            }
        }
        let object = match self.order {
            HydrationOrder::PropertiesFirst => {
                let mut row = fields.drain(..);
                let object = context.create_row_object(&self.name, &mut row, false)?;
                if row.len() != 0 {
                    let rest: Vec<_> = row.collect();
                    *fields = rest;
                }
                object
            }
            HydrationOrder::ConstructorFirst => {
                context.create_row_object(&self.name, &mut std::iter::empty(), false)?
            }
        };
        match object {
            Value::Object(object) => Ok(Some(object)),
            _ => Err(NativeError::error("PDO did not allocate a row object")),
        }
    }

    /// Calls the constructor and sets the columns that are left.
    async fn finish(
        &self,
        context: &mut dyn Context,
        object: &Shared<Object>,
        fields: &mut Vec<(ArrayKey, Value)>,
        caller: &Caller<'_>,
    ) -> Result<(), NativeError> {
        caller.enter(context);
        let early = match self.order {
            HydrationOrder::PropertiesFirst => fields.len(),
            HydrationOrder::ConstructorFirst => 0,
        };
        for (name, value) in fields.drain(..early) {
            context.set_row_column(object, name, value).await?;
        }
        if context.has_constructor(object) {
            let empty = PhpArray::new();
            let arguments = self.arguments.as_deref().unwrap_or(&empty);
            context
                .call_hydration_constructor(object.clone(), arguments)
                .await?;
        }
        if !fields.is_empty() {
            let mut late = fields.drain(..);
            context.fill_row_object(object, &mut late)?;
            for (name, value) in late {
                context.set_row_column(object, name, value).await?;
            }
        }
        Ok(())
    }
}

/// Whether there are arguments for a constructor that the class does not have.
fn refuses(context: &mut dyn Context, class: &str, arguments: Option<&PhpArray>) -> bool {
    arguments.is_some_and(|arguments| !arguments.is_empty())
        && context.reflection().is_some_and(|reflection| {
            !reflection
                .reflect_members(ClassSelector::Name(class), MemberKind::Method)
                .iter()
                .any(|member| member.name.eq_ignore_ascii_case("__construct"))
        })
}

/// The call that makes the objects, which backtraces of their constructors,
/// `__set()` and property hooks show.
pub struct Caller<'a> {
    /// `None` in `foreach ($statement as $row)`.
    method: Option<&'static str>,
    statement: Option<&'a Shared<Object>>,
    arguments: &'a [Value],
    entered: Cell<bool>,
}

impl<'a> Caller<'a> {
    pub fn new(
        method: Option<&'static str>,
        statement: Option<&'a Shared<Object>>,
        arguments: &'a [Value],
    ) -> Self {
        Self {
            method,
            statement,
            arguments,
            entered: Cell::new(false),
        }
    }

    /// Puts the call in backtraces until [`Caller::leave`].
    fn enter(&self, context: &mut dyn Context) {
        if let Some(method) = self.method
            && !self.entered.replace(true)
        {
            let arguments = self.arguments.to_vec();
            context.push_callback_frame(method, self.statement.cloned(), arguments);
        }
    }

    fn leave(&self, context: &mut dyn Context) {
        if self.entered.replace(false) {
            context.pop_callback_frame();
        }
    }
}
