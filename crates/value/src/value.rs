//! PHP value model. See `docs/architecture.md`, section 3.

use std::cell::{Ref, RefCell};
use std::fmt;
use std::rc::Rc;

use crate::array::{ArrayKey, PhpArray};
use crate::error::OpError;
use crate::intern::{InternedStr, StrRef};
use crate::object::{Object, Resource};
use crate::string::PhpString;

#[derive(Clone, Default)]
pub enum Value {
    #[default]
    Null,
    Bool(bool),
    Int(i64),
    Float(f64),
    /// Immortal deduplicated string: `Copy`, zero `Rc`, zero `Drop`, and
    /// pointer equality (`std::ptr::eq`) for exact byte equality.
    InternedStr(&'static InternedStr),
    String(PhpString),
    /// Copy-on-write through `Rc::make_mut`.
    Array(Rc<PhpArray>),
    /// Handle semantics: clones share the object.
    Object(Rc<Object>),
    Resource(Rc<Resource>),
    /// A PHP `&` reference. Only found in variable slots and array slots;
    /// operators see through it. The inner value is never itself a
    /// `Reference` (enforced where references are created).
    Reference(Rc<RefCell<Value>>),
}

const _: () = assert!(std::mem::size_of::<Value>() == 16);
const _: () = assert!(std::mem::size_of::<Option<Value>>() == 16);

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

impl Value {
    /// An inline value has no owner to release. Keep these variants before
    /// the heap variants so this match compiles to a single tag comparison.
    #[inline(always)]
    pub fn is_inline_scalar(&self) -> bool {
        matches!(
            self,
            Self::Null | Self::Bool(_) | Self::Int(_) | Self::Float(_) | Self::InternedStr(_)
        )
    }

    /// Copy an inline value directly and keep reference counting out of the
    /// caller's hot path.
    #[inline(always)]
    pub fn fast_clone(&self) -> Self {
        match self {
            Self::Null => Self::Null,
            Self::Bool(value) => Self::Bool(*value),
            Self::Int(value) => Self::Int(*value),
            Self::Float(value) => Self::Float(*value),
            Self::InternedStr(value) => Self::InternedStr(value),
            _ => self.clone_heap(),
        }
    }

    #[cold]
    #[inline(never)]
    fn clone_heap(&self) -> Self {
        self.clone()
    }

    /// Replace a slot without calling drop glue for the empty and inline cases.
    #[inline(always)]
    pub fn fast_replace(slot: &mut Option<Self>, value: Option<Self>) {
        if slot.as_ref().is_none_or(Self::is_inline_scalar) {
            std::mem::forget(std::mem::replace(slot, value));
        } else {
            Self::replace_heap(slot, value);
        }
    }

    /// Clear a live stack slot. An undefined slot needs no write.
    #[inline(always)]
    pub fn fast_clear(slot: &mut Option<Self>) {
        if let Some(value) = slot.as_ref() {
            if value.is_inline_scalar() {
                std::mem::forget(slot.take());
            } else {
                Self::drop_heap(slot);
            }
        }
    }

    #[cold]
    #[inline(never)]
    fn replace_heap(slot: &mut Option<Self>, value: Option<Self>) {
        *slot = value;
    }

    #[cold]
    #[inline(never)]
    fn drop_heap(slot: &mut Option<Self>) {
        *slot = None;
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
            Value::Null => "null".into(),
            Value::Bool(_) => "bool".into(),
            Value::Int(_) => "int".into(),
            Value::Float(_) => "float".into(),
            Value::InternedStr(_) | Value::String(_) => "string".into(),
            Value::Array(_) => "array".into(),
            Value::Object(o) => o.class.name().to_string(),
            Value::Resource(_) => "resource".into(),
            // References always point at non-references, so this is
            // unreachable for well-formed values.
            Value::Reference(_) => "reference".into(),
        }
    }

    /// The name `gettype()` reports.
    pub fn gettype_name(&self) -> &'static str {
        match &*self.deref() {
            Value::Null => "NULL",
            Value::Bool(_) => "boolean",
            Value::Int(_) => "integer",
            Value::Float(_) => "double",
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
        matches!(&*self.deref(), Value::Bool(_))
    }
    pub fn is_int(&self) -> bool {
        matches!(&*self.deref(), Value::Int(_))
    }
    pub fn is_float(&self) -> bool {
        matches!(&*self.deref(), Value::Float(_))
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

/// Structural equality with `===` semantics: useful for tests and callers
/// that need strict comparison without operator conversion rules.
impl PartialEq for Value {
    fn eq(&self, other: &Self) -> bool {
        crate::ops::compare::strict_equals(self, other, &mut crate::error::NoDiagnostics)
            .map(|v| matches!(v, Value::Bool(true)))
            .unwrap_or(false)
    }
}

impl fmt::Debug for Value {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Value::Null => write!(f, "Null"),
            Value::Bool(b) => write!(f, "Bool({b})"),
            Value::Int(i) => write!(f, "Int({i})"),
            Value::Float(x) => write!(f, "Float({x:?})"),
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
        Value::Array(Rc::new(a))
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
