//! PHP value model. See `docs/architecture.md`, section 3.

use crate::Shared;
use crate::scalar::Word;
use crate::{Double, Flag};
use phera_value_repr::Tag;
use std::cell::{Ref, RefCell};
use std::fmt;

use crate::array::{ArrayKey, PhpArray};
use crate::error::OpError;
use crate::intern::{InternedStr, StrRef};
use crate::object::{Object, Resource};
use crate::string::PhpString;

/// A PHP value: a kind and one word. Every payload is an integer or a
/// pointer, so that a value is passed, returned and moved in two registers
/// (see `crate::scalar`). [`Value::Bool`] and [`Value::Float`] make the two
/// kinds whose payload has a type of its own.
#[repr(C, u64)]
#[derive(Default)]
pub enum Value {
    #[default]
    Null = Tag::Null as u64,
    Boolean(Flag) = Tag::Boolean as u64,
    Int(i64) = Tag::Int as u64,
    Double(Double) = Tag::Double as u64,
    /// Immortal deduplicated string: `Copy`, zero `Rc`, zero `Drop`, and
    /// pointer equality (`std::ptr::eq`) for exact byte equality.
    InternedStr(&'static InternedStr) = Tag::InternedStr as u64,
    String(PhpString) = Tag::String as u64,
    /// Copy-on-write through `Shared::make_mut`.
    Array(Shared<PhpArray>) = Tag::Array as u64,
    /// Handle semantics: clones share the object.
    Object(Shared<Object>) = Tag::Object as u64,
    Resource(Shared<Resource>) = Tag::Resource as u64,
    /// A PHP `&` reference. Only found in variable slots and array slots;
    /// operators see through it. The inner value is never itself a
    /// `Reference` (enforced where references are created).
    Reference(Shared<RefCell<Value>>) = Tag::Reference as u64,
}

const _: () = assert!(std::mem::size_of::<Value>() == 16);
const _: () = assert!(std::mem::size_of::<Option<Value>>() == 16);

// The sizes alone do not keep a value in two registers: with a `bool` or an
// `f64` in it, it has the same 16 bytes and travels through memory. So a new
// kind, or another payload for one, compiles only with a [`Word`] in it.
const _: fn(&Value) = |value| {
    fn word<T: Word>(_: &T) {}
    match value {
        Value::Null => {}
        Value::Boolean(payload) => word(payload),
        Value::Int(payload) => word(payload),
        Value::Double(payload) => word(payload),
        Value::InternedStr(payload) => word(payload),
        Value::String(payload) => word(payload),
        Value::Array(payload) => word(payload),
        Value::Object(payload) => word(payload),
        Value::Resource(payload) => word(payload),
        Value::Reference(payload) => word(payload),
    }
};

/// What [`Value::deref`] hands out: either the value itself, or the guarded
/// contents of a `Reference` cell.
pub enum ValueRef<'a> {
    Direct(&'a Value),
    Indirect(Ref<'a, Value>),
}

impl std::ops::Deref for ValueRef<'_> {
    type Target = Value;
    fn deref(&self) -> &Value {
        match self {
            ValueRef::Direct(v) => v,
            ValueRef::Indirect(r) => r,
        }
    }
}

#[expect(
    non_snake_case,
    reason = "the constructors read like the kinds beside them"
)]
impl Value {
    /// A copy, the same as `clone` gives. It is written out so that it is
    /// always inlined: the derived `clone` has so many callers that the
    /// compiler leaves it a call in some of the interpreter's own steps.
    #[inline(always)]
    pub fn duplicate(&self) -> Self {
        match self {
            Self::Null => Self::Null,
            Self::Boolean(boolean) => Self::Boolean(*boolean),
            Self::Int(integer) => Self::Int(*integer),
            Self::Double(float) => Self::Double(*float),
            Self::InternedStr(string) => Self::InternedStr(string),
            Self::String(string) => Self::String(string.clone()),
            Self::Array(array) => Self::Array(array.clone()),
            Self::Object(object) => Self::Object(object.clone()),
            Self::Resource(resource) => Self::Resource(resource.clone()),
            Self::Reference(cell) => Self::Reference(cell.clone()),
        }
    }

    #[inline(always)]
    pub const fn Bool(value: bool) -> Self {
        Self::Boolean(Flag::new(value))
    }

    #[inline(always)]
    pub const fn Float(value: f64) -> Self {
        Self::Double(Double::new(value))
    }
}

impl Value {
    #[inline]
    pub fn empty_array() -> Self {
        Self::Array(PhpArray::empty_rc())
    }

    /// Constructs an interned string value when `bytes` fits within the
    /// process-wide interner cap, falling back to an owned `PhpString`.
    #[inline]
    pub fn interned(bytes: &[u8]) -> Self {
        match InternedStr::try_intern(bytes) {
            Some(interned) => Self::InternedStr(interned),
            None => Self::String(PhpString::from(bytes)),
        }
    }

    /// A string value of `bytes`: the empty string and one-byte strings are
    /// the static interned ones (no allocation, nothing to free), others are
    /// copied into a new `PhpString`.
    #[inline]
    pub fn from_bytes(bytes: &[u8]) -> Self {
        match bytes {
            [] => Self::InternedStr(InternedStr::empty()),
            [byte] => Self::InternedStr(InternedStr::byte(*byte)),
            _ => Self::String(PhpString::from(bytes)),
        }
    }

    /// Like [`Value::from_bytes`], taking a buffer that is kept when it is
    /// too long to be stored inline.
    #[inline]
    pub fn from_vec(bytes: Vec<u8>) -> Self {
        match bytes.as_slice() {
            [] => Self::InternedStr(InternedStr::empty()),
            [byte] => Self::InternedStr(InternedStr::byte(*byte)),
            _ => Self::String(PhpString::from(bytes)),
        }
    }

    /// Borrows either an interned or dynamic PHP string without cloning.
    #[inline(always)]
    pub fn str_ref(&self) -> Option<StrRef<'_>> {
        match self {
            Self::InternedStr(s) => Some(StrRef::Interned(s)),
            Self::String(s) => Some(StrRef::Dynamic(s)),
            _ => None,
        }
    }

    /// Borrows the byte slice of a string value without cloning.
    #[inline(always)]
    pub fn as_str_bytes(&self) -> Option<&[u8]> {
        match self {
            Self::InternedStr(s) => Some(s.as_bytes()),
            Self::String(s) => Some(s.as_bytes()),
            _ => None,
        }
    }

    /// Converts a string value into an owned `PhpString`.
    #[inline]
    pub fn to_php_string(&self) -> Option<PhpString> {
        match self {
            Self::InternedStr(s) => Some(s.to_php_string()),
            Self::String(s) => Some(s.clone()),
            _ => None,
        }
    }

    /// Arrays and objects implementing Traversable satisfy PHP's iterable type.
    pub fn is_iterable(&self) -> bool {
        match self {
            Self::Array(_) => true,
            Self::Object(object) => object.class.is_traversable(),
            _ => false,
        }
    }

    /// Follows a `Reference` to the value it points at; non-reference values
    /// return themselves. The borrow is held through a guard because the
    /// referred value lives in a `RefCell`.
    #[inline]
    pub fn deref(&self) -> ValueRef<'_> {
        match self {
            Value::Reference(r) => ValueRef::Indirect(r.borrow()),
            other => ValueRef::Direct(other),
        }
    }

    /// Reads a reference in an operation that can report a borrow conflict to PHP.
    pub fn try_deref(&self) -> Result<ValueRef<'_>, OpError> {
        match self {
            Value::Reference(cell) => cell
                .try_borrow()
                .map(ValueRef::Indirect)
                .map_err(|_| OpError::error("Cannot read a reference while it is being modified")),
            other => Ok(ValueRef::Direct(other)),
        }
    }

    pub fn is_reference(&self) -> bool {
        matches!(self, Value::Reference(_))
    }

    /// `get_debug_type`-style name used in error messages.
    pub fn type_name(&self) -> String {
        match &*self.deref() {
            Value::Object(o) => o.class.display_name().to_string(),
            other => other.plain_type_name().into(),
        }
    }

    /// [`Self::type_name`] of a value whose name does not come from a class.
    pub fn plain_type_name(&self) -> &'static str {
        match self {
            Value::Null => "null",
            Value::Boolean(_) => "bool",
            Value::Int(_) => "int",
            Value::Double(_) => "float",
            Value::InternedStr(_) | Value::String(_) => "string",
            Value::Array(_) => "array",
            Value::Object(_) => "object",
            Value::Resource(_) => "resource",
            // References always point at non-references, so this is
            // unreachable for well-formed values.
            Value::Reference(_) => "reference",
        }
    }

    /// `zend_zval_value_name`: like `type_name()` but booleans are named by
    /// their value (`true`/`false`) rather than `bool`. PHP uses this in
    /// messages that name the value itself, such as
    /// `Call to a member function foo() on false`.
    pub fn value_name(&self) -> String {
        match &*self.deref() {
            Value::Boolean(Flag::True) => "true".into(),
            Value::Boolean(Flag::False) => "false".into(),
            Value::Null => "null".into(),
            Value::Int(_) => "int".into(),
            Value::Double(_) => "float".into(),
            Value::InternedStr(_) | Value::String(_) => "string".into(),
            Value::Array(_) => "array".into(),
            Value::Object(o) => o.class.display_name().to_string(),
            Value::Resource(_) => "resource".into(),
            Value::Reference(_) => "reference".into(),
        }
    }

    /// The name `gettype()` reports.
    pub fn gettype_name(&self) -> &'static str {
        match &*self.deref() {
            Value::Null => "NULL",
            Value::Boolean(_) => "boolean",
            Value::Int(_) => "integer",
            Value::Double(_) => "double",
            Value::InternedStr(_) | Value::String(_) => "string",
            Value::Array(_) => "array",
            Value::Object(_) => "object",
            Value::Resource(r) => {
                if r.is_closed() {
                    "resource (closed)"
                } else {
                    "resource"
                }
            }
            Value::Reference(_) => "reference",
        }
    }

    pub fn is_null(&self) -> bool {
        matches!(&*self.deref(), Value::Null)
    }
    pub fn is_bool(&self) -> bool {
        matches!(&*self.deref(), Value::Boolean(_))
    }
    pub fn is_int(&self) -> bool {
        matches!(&*self.deref(), Value::Int(_))
    }
    pub fn is_float(&self) -> bool {
        matches!(&*self.deref(), Value::Double(_))
    }
    pub fn is_string(&self) -> bool {
        matches!(&*self.deref(), Value::InternedStr(_) | Value::String(_))
    }
    pub fn is_array(&self) -> bool {
        matches!(&*self.deref(), Value::Array(_))
    }
    pub fn is_object(&self) -> bool {
        matches!(&*self.deref(), Value::Object(_))
    }
    pub fn is_resource(&self) -> bool {
        matches!(&*self.deref(), Value::Resource(_))
    }
}

impl Clone for Value {
    #[inline(always)]
    fn clone(&self) -> Self {
        self.duplicate()
    }
}

/// Structural equality with `===` semantics: useful for tests and callers
/// that need strict comparison without operator conversion rules.
impl PartialEq for Value {
    fn eq(&self, other: &Self) -> bool {
        crate::ops::compare::strict_equals(self, other, &mut crate::error::NoDiagnostics)
            .map(|v| matches!(v, Value::Boolean(Flag::True)))
            .unwrap_or(false)
    }
}

impl fmt::Debug for Value {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Value::Null => write!(f, "Null"),
            Value::Boolean(b) => write!(f, "Bool({b:?})"),
            Value::Int(i) => write!(f, "Int({i})"),
            Value::Double(x) => write!(f, "Float({x:?})"),
            Value::InternedStr(s) => write!(f, "String({s:?})"),
            Value::String(s) => write!(f, "String({s:?})"),
            Value::Array(a) => write!(f, "Array({a:?})"),
            Value::Object(o) => write!(f, "{o:?}"),
            Value::Resource(r) => write!(f, "{r:?}"),
            Value::Reference(r) => write!(f, "Reference({:?})", r.borrow()),
        }
    }
}

impl From<bool> for Value {
    fn from(b: bool) -> Self {
        Value::Bool(b)
    }
}
impl From<i64> for Value {
    fn from(i: i64) -> Self {
        Value::Int(i)
    }
}
impl From<f64> for Value {
    fn from(f: f64) -> Self {
        Value::Float(f)
    }
}
impl From<&str> for Value {
    fn from(s: &str) -> Self {
        Value::from_bytes(s.as_bytes())
    }
}
impl From<String> for Value {
    fn from(s: String) -> Self {
        Value::from_vec(s.into_bytes())
    }
}
impl From<Vec<u8>> for Value {
    fn from(b: Vec<u8>) -> Self {
        Value::from_vec(b)
    }
}
impl From<crate::StringBuilder> for Value {
    /// The built string; an empty or one-byte one is the shared interned
    /// string, as [`Value::from_bytes`] gives.
    fn from(builder: crate::StringBuilder) -> Self {
        match builder.as_bytes() {
            [] => Self::InternedStr(InternedStr::empty()),
            [byte] => Self::InternedStr(InternedStr::byte(*byte)),
            _ => Self::String(builder.finish()),
        }
    }
}
impl From<&[u8]> for Value {
    fn from(b: &[u8]) -> Self {
        Value::from_bytes(b)
    }
}
impl From<PhpString> for Value {
    fn from(s: PhpString) -> Self {
        Value::String(s)
    }
}
impl From<PhpArray> for Value {
    fn from(a: PhpArray) -> Self {
        Value::Array(Shared::new(a))
    }
}
impl From<ArrayKey> for Value {
    fn from(k: ArrayKey) -> Self {
        match k {
            ArrayKey::Int(i) => Value::Int(i),
            ArrayKey::Interned(s) => Value::InternedStr(s),
            ArrayKey::String(s) => Value::String(s),
        }
    }
}
