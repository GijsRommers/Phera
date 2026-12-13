//! PHP value model. See `docs/architecture.md`, section 3.

use std::cell::{Ref, RefCell};
use std::fmt;
use std::rc::Rc;

use crate::array::{ArrayKey, PhpArray};
use crate::error::OpError;
use crate::intern::{InternedStr, StrRef};
use crate::object::{Object, Resource};
use crate::string::{InlineStr, PhpString, VALUE_INLINE_STR_CAP};

#[derive(Clone, Default)]
pub enum Value {
    // --- Non-Drop trivial variants (contiguous, single tag threshold for Drop) ---
    #[default]
    Null,
    Bool(bool),
    Int(i64),
    Float(f64),
    /// Immortal deduplicated string: `Copy`, zero `Rc`, zero `Drop`, and
    /// pointer equality (`std::ptr::eq`) for exact byte equality.
    InternedStr(&'static InternedStr),
    /// Pristine empty PHP array (`[]` with no `next_free` history): zero `Rc`,
    /// zero `Drop`, zero TLS/heap allocation.
    EmptyArray,
    /// Dynamic short string (2..=14 bytes) stored inline inside the 16-byte
    /// `Value`: `Copy`, zero `Rc`, zero `Drop`, zero 64-byte `StringData` alloc.
    InlineStr(InlineStr),
    // --- Rc-bearing Drop variants (contiguous) ---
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

/// Borrowed view of an array value (`EmptyArray` or `Array`), dereferencing to
/// `&PhpArray` without heap allocation or reference counting.
pub enum ArrayRef<'a> {
    Empty(PhpArray),
    Borrowed(&'a Rc<PhpArray>),
}

impl std::ops::Deref for ArrayRef<'_> {
    type Target = PhpArray;

    #[inline(always)]
    fn deref(&self) -> &PhpArray {
        match self {
            Self::Empty(empty) => empty,
            Self::Borrowed(array) => array,
        }
    }
}

impl AsRef<PhpArray> for ArrayRef<'_> {
    #[inline(always)]
    fn as_ref(&self) -> &PhpArray {
        self
    }
}

impl<'a> ArrayRef<'a> {
    #[inline(always)]
    pub const fn empty() -> Self {
        Self::Empty(PhpArray::const_empty())
    }

    #[inline(always)]
    pub fn as_rc(&self) -> Option<&'a Rc<PhpArray>> {
        match self {
            Self::Empty(_) => None,
            Self::Borrowed(array) => Some(array),
        }
    }

    #[inline(always)]
    pub fn is_empty(&self) -> bool {
        match self {
            Self::Empty(_) => true,
            Self::Borrowed(array) => array.is_empty(),
        }
    }

    #[inline(always)]
    pub fn len(&self) -> usize {
        match self {
            Self::Empty(_) => 0,
            Self::Borrowed(array) => array.len(),
        }
    }

    #[inline]
    pub fn to_rc(&self) -> Rc<PhpArray> {
        match self {
            Self::Empty(_) => PhpArray::empty_rc(),
            Self::Borrowed(array) => (*array).clone(),
        }
    }

    #[inline]
    pub fn to_value(&self) -> Value {
        match self {
            Self::Empty(_) => Value::EmptyArray,
            Self::Borrowed(array) => Value::Array((*array).clone()),
        }
    }
}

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
    #[inline(always)]
    pub const fn empty_array() -> Self {
        Self::EmptyArray
    }

    /// Constructs an interned string value when `bytes` fits within the
    /// process-wide interner cap, falling back to an inline or owned string.
    #[inline]
    pub fn interned(bytes: &[u8]) -> Self {
        match InternedStr::try_intern(bytes) {
            Some(interned) => Self::InternedStr(interned),
            None => Self::from_bytes(bytes),
        }
    }

    /// A string value of `bytes`: empty and one-byte strings use the static
    /// interned ones, 2..=14 bytes live inline inside `Value` (zero alloc,
    /// zero `Rc`, zero `Drop`), longer strings are copied into a `PhpString`.
    #[inline]
    pub fn from_bytes(bytes: &[u8]) -> Self {
        match bytes {
            [] => Self::InternedStr(InternedStr::empty()),
            [byte] => Self::InternedStr(InternedStr::byte(*byte)),
            _ => match InlineStr::try_from_bytes(bytes) {
                Some(inline) => Self::InlineStr(inline),
                None => Self::String(PhpString::from(bytes)),
            },
        }
    }

    /// Like [`Value::from_bytes`], taking a buffer that is kept when it is
    /// too long to be stored inline.
    #[inline]
    pub fn from_vec(bytes: Vec<u8>) -> Self {
        match bytes.as_slice() {
            [] => Self::InternedStr(InternedStr::empty()),
            [byte] => Self::InternedStr(InternedStr::byte(*byte)),
            slice => match InlineStr::try_from_bytes(slice) {
                Some(inline) => Self::InlineStr(inline),
                None => Self::String(PhpString::from(bytes)),
            },
        }
    }

    /// Concatenates two byte slices into a string `Value`, keeping 0..=14 byte
    /// results allocation-free (`InternedStr` or `InlineStr`).
    #[inline]
    pub fn concat_bytes(left: &[u8], right: &[u8]) -> Self {
        let total = left.len().saturating_add(right.len());
        if total == 0 {
            return Self::InternedStr(InternedStr::empty());
        }
        if total == 1 {
            let byte = if left.len() == 1 { left[0] } else { right[0] };
            return Self::InternedStr(InternedStr::byte(byte));
        }
        if let Some(inline) = InlineStr::try_concat(left, right) {
            return Self::InlineStr(inline);
        }
        Self::String(PhpString::concat(left, right))
    }

    /// Borrows an interned, inline, or dynamic PHP string without cloning.
    #[inline(always)]
    pub fn str_ref(&self) -> Option<StrRef<'_>> {
        match self {
            Self::InternedStr(s) => Some(StrRef::Interned(s)),
            Self::InlineStr(s) => Some(StrRef::Inline(s)),
            Self::String(s) => Some(StrRef::Dynamic(s)),
            _ => None,
        }
    }

    /// Borrows the byte slice of a string value without cloning.
    #[inline(always)]
    pub fn as_str_bytes(&self) -> Option<&[u8]> {
        match self {
            Self::InternedStr(s) => Some(s.as_bytes()),
            Self::InlineStr(s) => Some(s.as_bytes()),
            Self::String(s) => Some(s.as_bytes()),
            _ => None,
        }
    }

    /// Borrows a UTF-8 string view without scanning pre-validated interned strings.
    #[inline(always)]
    pub fn as_str(&self) -> Option<&str> {
        match self {
            Self::InternedStr(s) => s.as_str(),
            Self::InlineStr(s) => s.as_str(),
            Self::String(s) => std::str::from_utf8(s.as_bytes()).ok(),
            _ => None,
        }
    }

    /// Converts a string value into an owned `PhpString`.
    #[inline]
    pub fn to_php_string(&self) -> Option<PhpString> {
        match self {
            Self::InternedStr(s) => Some(s.to_php_string()),
            Self::InlineStr(s) => Some(s.to_php_string()),
            Self::String(s) => Some(s.clone()),
            _ => None,
        }
    }

    /// Whether this value is a non-Drop trivial variant (no `Rc` / heap).
    #[inline(always)]
    pub fn is_plain_no_drop(&self) -> bool {
        matches!(
            self,
            Self::Null
                | Self::Bool(_)
                | Self::Int(_)
                | Self::Float(_)
                | Self::InternedStr(_)
                | Self::EmptyArray
                | Self::InlineStr(_)
        )
    }

    /// Number of elements if this value is an array (`EmptyArray` or `Array`).
    #[inline(always)]
    pub fn array_len(&self) -> Option<usize> {
        match self {
            Self::EmptyArray => Some(0),
            Self::Array(a) => Some(a.len()),
            _ => None,
        }
    }

    /// Borrows this array value (`EmptyArray` or `Array`) as an [`ArrayRef`].
    #[inline]
    pub fn as_array_ref(&self) -> Option<ArrayRef<'_>> {
        match self {
            Self::EmptyArray => Some(ArrayRef::Empty(PhpArray::const_empty())),
            Self::Array(array) => Some(ArrayRef::Borrowed(array)),
            _ => None,
        }
    }

    /// Runs `f` on a borrowed `&PhpArray` for either `EmptyArray` or `Array`.
    #[inline]
    pub fn with_array<R>(&self, f: impl FnOnce(&PhpArray) -> R) -> Option<R> {
        match self {
            Self::Array(a) => Some(f(a)),
            Self::EmptyArray => {
                let empty = PhpArray::const_empty();
                Some(f(&empty))
            }
            _ => None,
        }
    }

    /// Returns an `Rc<PhpArray>` handle for either `EmptyArray` or `Array`.
    #[inline]
    pub fn to_array_rc(&self) -> Option<Rc<PhpArray>> {
        match self {
            Self::Array(a) => Some(a.clone()),
            Self::EmptyArray => Some(PhpArray::empty_rc()),
            _ => None,
        }
    }

    /// Converts an owned array value into `Rc<PhpArray>`, returning `Err(self)` otherwise.
    #[inline]
    pub fn into_array_rc(self) -> Result<Rc<PhpArray>, Self> {
        match self {
            Self::Array(a) => Ok(a),
            Self::EmptyArray => Ok(PhpArray::empty_rc()),
            other => Err(other),
        }
    }

    /// Ensures this array value is backed by a uniquely-owned `PhpArray`,
    /// promoting `EmptyArray` to a fresh `Rc<PhpArray>` on first mutation.
    #[inline(always)]
    pub fn array_make_mut(&mut self) -> Option<&mut PhpArray> {
        match self {
            Self::Array(rc) => Some(Rc::make_mut(rc)),
            Self::EmptyArray => Some(Rc::make_mut(self.promote_empty_array())),
            _ => None,
        }
    }

    /// Ensures this array value is backed by an `Rc<PhpArray>`, promoting
    /// `EmptyArray` to a fresh `Rc<PhpArray>`.
    #[inline(always)]
    pub fn array_rc_mut(&mut self) -> Option<&mut Rc<PhpArray>> {
        match self {
            Self::Array(rc) => Some(rc),
            Self::EmptyArray => Some(self.promote_empty_array()),
            _ => None,
        }
    }

    /// Cold path of the array mutators: replaces `EmptyArray` with a fresh,
    /// uniquely owned table. Kept out of line so callers stay compact.
    #[cold]
    #[inline(never)]
    fn promote_empty_array(&mut self) -> &mut Rc<PhpArray> {
        *self = Self::Array(Rc::new(PhpArray::new()));
        match self {
            Self::Array(rc) => rc,
            _ => unreachable!(),
        }
    }

    /// Arrays and objects implementing Traversable satisfy PHP's iterable type.
    pub fn is_iterable(&self) -> bool {
        match self {
            Self::EmptyArray | Self::Array(_) => true,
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
            Value::InternedStr(_) | Value::InlineStr(_) | Value::String(_) => "string".into(),
            Value::EmptyArray | Value::Array(_) => "array".into(),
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
            Value::InternedStr(_) | Value::InlineStr(_) | Value::String(_) => "string",
            Value::EmptyArray | Value::Array(_) => "array",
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
        matches!(
            &*self.deref(),
            Value::InternedStr(_) | Value::InlineStr(_) | Value::String(_)
        )
    }
    pub fn is_array(&self) -> bool {
        matches!(&*self.deref(), Value::EmptyArray | Value::Array(_))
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
            Value::EmptyArray => write!(f, "Array({{}})"),
            Value::InlineStr(s) => write!(f, "String({s:?})"),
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
    /// The built string; empty/1-byte strings use static interned storage and
    /// 2..=14 byte strings stay inline inside `Value`.
    fn from(builder: crate::StringBuilder) -> Self {
        let bytes = builder.as_bytes();
        if bytes.len() <= VALUE_INLINE_STR_CAP {
            Self::from_bytes(bytes)
        } else {
            Self::String(builder.finish())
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
    #[inline]
    fn from(a: PhpArray) -> Self {
        if a.is_pristine_empty() {
            Value::EmptyArray
        } else {
            Value::Array(Rc::new(a))
        }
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
