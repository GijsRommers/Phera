//! `bindParam(':id', $id, PDO::PARAM_INT)` reads the current referenced value on execute.

use phera_extension_api::value::Shared;

use foldhash::fast::RandomState;
use indexmap::IndexMap;

use phera_extension_api::value::{integer_digits, to_bool, to_int, to_php_string};
use phera_extension_api::{ArrayKey, Context, NativeError, PhpArray, PhpString, Value};

use crate::constants::{PARAM_BOOL, PARAM_INT, PARAM_LOB, PARAM_NULL, PARAM_STR};
use crate::drivers::Prepared;
use crate::errors::{DbError, unsupported};
use crate::placeholders::{Parameter, Sql};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ParameterType {
    Null,
    Int,
    String,
    /// `PARAM_LOB`: bytes, which SQLite stores as a BLOB, not as text.
    Blob,
    Bool,
}

impl ParameterType {
    pub fn parse(value: i64) -> Result<Self, NativeError> {
        match value {
            PARAM_NULL => Ok(Self::Null),
            PARAM_INT => Ok(Self::Int),
            PARAM_STR => Ok(Self::String),
            PARAM_LOB => Ok(Self::Blob),
            PARAM_BOOL => Ok(Self::Bool),
            _ => Err(unsupported("This PDO parameter type")),
        }
    }
}

#[derive(Clone)]
pub struct Binding {
    pub value: Value,
    pub kind: ParameterType,
}

pub use phera_db_drivers::parameters::BoundValue;

/// Parameters in the order PHP registered them, which is the order it converts them in.
pub type Registered = IndexMap<Key, Binding, RandomState>;

/// What a parameter was registered under. PHP knows only names, so `:0` is
/// the first position as well.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Key {
    /// Counted from 0.
    Position(usize),
    Name(Box<str>),
}

impl Key {
    pub fn named(name: &str) -> Self {
        match name.as_bytes() {
            [b'0'] | [b'1'..=b'9', ..] => name
                .bytes()
                .all(|byte| byte.is_ascii_digit())
                .then(|| name.parse().ok())
                .flatten()
                .map_or_else(|| Self::Name(name.into()), Self::Position),
            _ => Self::Name(name.into()),
        }
    }

    /// The position, also of a name like `007`.
    pub fn index(&self) -> Option<usize> {
        match self {
            Self::Position(position) => Some(*position),
            Self::Name(name) => name.parse().ok(),
        }
    }
}

impl std::fmt::Display for Key {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Position(position) => position.fmt(f),
            Self::Name(name) => name.fmt(f),
        }
    }
}

/// The PHP array already puts sequential emulated parameters in SQL order.
pub enum Bindings {
    Packed(Shared<PhpArray>),
    Keyed(Registered),
}

impl Default for Bindings {
    fn default() -> Self {
        Self::Keyed(Registered::default())
    }
}

impl Bindings {
    pub fn packed(params: &Value) -> Option<Self> {
        if let Value::Array(array) = &*params.deref()
            && array.is_list()
        {
            return Some(Self::Packed(array.clone()));
        }
        None
    }

    pub fn from_execute(params: &Value) -> Result<Self, NativeError> {
        execute_bindings(params).map(Self::Keyed)
    }

    /// The same with the text of every value, which is what a server gets for
    /// them. `params` holds no objects and no variables.
    pub fn from_execute_as_text(
        context: &mut dyn Context,
        params: &Value,
    ) -> Result<Self, NativeError> {
        let mut bindings = execute_bindings(params)?;
        for binding in bindings.values_mut() {
            binding.register_now(context)?;
        }
        Ok(Self::Keyed(bindings))
    }

    pub fn insert(&mut self, key: Key, binding: Binding) {
        if let Self::Packed(array) = self {
            let bindings = array.iter().enumerate().map(|(index, (_, value))| {
                (
                    Key::Position(index),
                    Binding {
                        value: value.clone(),
                        kind: ParameterType::String,
                    },
                )
            });
            *self = Self::Keyed(bindings.collect());
        }
        if let Self::Keyed(bindings) = self {
            bindings.insert(key, binding);
        }
    }
}

pub fn read_packed(
    context: &mut dyn Context,
    array: &PhpArray,
) -> Result<Vec<BoundValue>, NativeError> {
    array
        .iter()
        .map(|(_, value)| {
            let value = value.deref();
            if value.is_null() {
                Ok(BoundValue::Null)
            } else {
                Ok(BoundValue::String(
                    to_php_string(&value, context.diagnostics())?
                        .as_bytes()
                        .to_vec(),
                ))
            }
        })
        .collect()
}

impl Binding {
    /// Registering a parameter converts it, or the bound variable itself:
    /// `$n = 5; $stmt->bindParam(1, $n);` leaves `$n` as `'5'`. Changes
    /// nothing and returns false when `__toString()` has to run for that.
    pub fn register_now(&mut self, context: &mut dyn Context) -> Result<bool, NativeError> {
        if self.register_silently() {
            return Ok(true);
        }
        let text = match &*self.value.deref() {
            Value::Object(_) => return Ok(false),
            value => to_php_string(value, context.diagnostics())?,
        };
        self.store(Value::String(text));
        Ok(true)
    }

    /// The same for a value whose conversion runs no PHP and warns of
    /// nothing. Changes nothing and returns false for another one.
    pub fn register_silently(&mut self) -> bool {
        let converted = match (self.kind, &*self.value.deref()) {
            (ParameterType::String, Value::Null | Value::String(_) | Value::InternedStr(_)) => {
                return true;
            }
            (ParameterType::String, Value::Int(number)) => {
                let (digits, start) = integer_digits(*number);
                Value::from(&digits[start..])
            }
            (ParameterType::String, Value::Boolean(value)) => {
                Value::from(if value.get() { "1" } else { "" })
            }
            (ParameterType::String, _) => return false,
            (ParameterType::Int, Value::Boolean(value)) => Value::Int(i64::from(value.get())),
            (ParameterType::Bool, Value::Int(value)) => Value::Bool(*value != 0),
            _ => return true,
        };
        self.store(converted);
        true
    }

    pub async fn register(&mut self, context: &mut dyn Context) -> Result<(), NativeError> {
        if !self.register_now(context)? {
            let text = self.stringify(context).await?;
            self.store(Value::String(text));
        }
        Ok(())
    }

    /// Replaces the value, or that of the bound variable.
    pub fn store(&mut self, value: Value) {
        let previous = if let Value::Reference(reference) = &self.value {
            std::mem::replace(&mut *reference.borrow_mut(), value)
        } else {
            std::mem::replace(&mut self.value, value)
        };
        drop(previous);
    }

    /// Whether the value is an object whose `__toString()` gives the text to send.
    pub fn runs_php(&self) -> bool {
        matches!(self.kind, ParameterType::String | ParameterType::Blob) && self.value.is_object()
    }

    /// Whether the value is an object that is sent as something else than NULL.
    pub fn holds_object(&self) -> bool {
        self.kind != ParameterType::Null && self.value.is_object()
    }

    pub async fn stringify(&self, context: &mut dyn Context) -> Result<PhpString, NativeError> {
        let value = self.value.deref().clone();
        context.stringify(&value).await
    }

    /// The value to send, after `__toString()` if it needs that.
    pub async fn resolve(
        &self,
        context: &mut dyn Context,
        statement: &Prepared,
    ) -> Result<BoundValue, NativeError> {
        if !self.runs_php() {
            return self.read_for(context, statement);
        }
        let bytes = self.stringify(context).await?.into_bytes();
        Ok(self.bytes(bytes))
    }

    /// The value to send. For a statement that the server prepared, it goes by
    /// the value and not by the type it was bound with:
    /// `bindValue(1, '12abc', PDO::PARAM_INT)` sends `12abc`.
    pub fn read_for(
        &self,
        context: &mut dyn Context,
        statement: &Prepared,
    ) -> Result<BoundValue, NativeError> {
        let by_text = match statement {
            Prepared::Mysql(_) => false,
            Prepared::Postgres { .. }
            | Prepared::PostgresDeferred { .. }
            | Prepared::PostgresUnnamed => true,
            _ => return self.read(context),
        };
        let value = self.value.deref();
        let text = match &*value {
            _ if self.kind == ParameterType::Null => return Ok(BoundValue::Null),
            Value::Null => return Ok(BoundValue::Null),
            Value::Boolean(value) => return Ok(BoundValue::Bool(value.get())),
            Value::Int(value) if !by_text => return Ok(BoundValue::Int(*value)),
            Value::Double(value) if !by_text => return Ok(BoundValue::Double(value.get())),
            Value::Int(_) | Value::Double(_) => to_php_string(&value, context.diagnostics())?,
            value => match value.as_str_bytes() {
                Some(bytes) => return Ok(self.bytes(bytes.to_vec())),
                None => return self.read(context),
            },
        };
        drop(value);
        let sent = self.bytes(text.as_bytes().to_vec());
        // PostgreSQL's driver leaves the text in the bound variable.
        if let Value::Reference(reference) = &self.value {
            *reference.borrow_mut() = Value::String(text);
        }
        Ok(sent)
    }

    fn bytes(&self, bytes: Vec<u8>) -> BoundValue {
        match self.kind {
            ParameterType::Blob => BoundValue::Blob(bytes),
            _ => BoundValue::String(bytes),
        }
    }

    fn read(&self, context: &mut dyn Context) -> Result<BoundValue, NativeError> {
        let value = self.value.deref();
        if value.is_null() {
            return Ok(BoundValue::Null);
        }
        match self.kind {
            ParameterType::Null => Ok(BoundValue::Null),
            ParameterType::Int => Ok(BoundValue::Int(to_int(&value, context.diagnostics())?)),
            ParameterType::Bool => Ok(BoundValue::Bool(to_bool(&value))),
            ParameterType::Blob => Ok(BoundValue::Blob(
                to_php_string(&value, context.diagnostics())?
                    .as_bytes()
                    .to_vec(),
            )),
            ParameterType::String => Ok(BoundValue::String(
                to_php_string(&value, context.diagnostics())?
                    .as_bytes()
                    .to_vec(),
            )),
        }
    }
}

pub fn key(value: &Value, method: Option<&str>) -> Result<Key, NativeError> {
    match &*value.deref() {
        Value::Int(number) => {
            let position = if method.is_none() {
                *number
            } else {
                number.saturating_sub(1)
            };
            let Ok(position) = usize::try_from(position) else {
                return Err(NativeError::value_error(format!(
                    "{}(): Argument #1 ($param) must be greater than or equal to 1",
                    method.unwrap_or("PDOStatement::execute")
                )));
            };
            Ok(Key::Position(position))
        }
        Value::InternedStr(_) | Value::String(_) => {
            let name = value.deref();
            let name = name.str_ref().expect("checked string");
            if name.as_bytes().is_empty()
                && let Some(method) = method
            {
                return Err(NativeError::value_error(format!(
                    "{method}(): Argument #1 ($param) must not be empty"
                )));
            }
            Ok(Key::named(
                String::from_utf8_lossy(name.as_bytes()).trim_start_matches(':'),
            ))
        }
        _ => Err(NativeError::type_error(
            "Parameter must be an integer or string",
        )),
    }
}

/// The name a key of the `execute()` array registers under.
pub fn execute_key(param: &ArrayKey) -> Result<Key, NativeError> {
    let name = match param {
        ArrayKey::Int(position) => return key(&Value::Int(*position), None),
        ArrayKey::Interned(name) => name.as_bytes(),
        ArrayKey::String(name) => name.as_bytes(),
    };
    Ok(Key::named(
        String::from_utf8_lossy(name).trim_start_matches(':'),
    ))
}

fn execute_bindings(params: &Value) -> Result<Registered, NativeError> {
    let mut bindings = Registered::default();
    if let Value::Array(array) = &*params.deref() {
        bindings.reserve(array.len());
        for (param, value) in array.iter() {
            bindings.insert(
                execute_key(&param)?,
                Binding {
                    value: value.clone(),
                    kind: ParameterType::String,
                },
            );
        }
    }
    Ok(bindings)
}

pub fn ordered<'a>(sql: &Sql, bindings: &'a Registered) -> Result<Vec<&'a Binding>, DbError> {
    if sql.binding_count() != bindings.len() {
        return Err(DbError::parameter(
            "number of bound variables does not match number of tokens",
        ));
    }
    sql.parameters
        .iter()
        .map(|parameter| {
            match parameter {
                Parameter::Name(name) => bindings.get(&Key::named(name)),
                Parameter::Position(position) => bindings.get(&Key::Position(*position)),
            }
            .ok_or_else(|| DbError::parameter("parameter was not defined"))
        })
        .collect()
}
