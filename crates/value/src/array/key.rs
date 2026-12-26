//! Array keys: `$a["5"]` and `$a[5]` are the same entry, `$a["05"]` is not.

use std::hash::{Hash, Hasher};

use super::PhpArray;
use crate::error::{Diagnostics, OpError};
use crate::intern::{InternedStr, StrRef};
use crate::string::PhpString;
use crate::value::Value;

/// An array key after PHP's normalisation: integer, or a string (used for
/// strings that are not canonical decimal integers in `i64` range).
#[derive(Clone, Debug)]
pub enum ArrayKey {
    Int(i64),
    Interned(&'static InternedStr),
    String(PhpString),
}

const _: () = assert!(std::mem::size_of::<ArrayKey>() == 16);

/// A value used as an array key, borrowed from where it
/// is: looking an element up takes neither a copy of the string nor an
/// [`ArrayKey`]. A string that is a canonical decimal integer names the
/// integer key, as PHP has it; the lookups see to that.
#[derive(Clone, Copy)]
pub enum KeyRef<'a> {
    Int(i64),
    Interned(&'static InternedStr),
    Str(&'a PhpString),
}

impl<'a> KeyRef<'a> {
    /// The key that an integer or a string is, and a bool: 0 or 1, without a
    /// word (`$array[end($stack)]` of an empty stack). `None` for any other
    /// value, which PHP converts with a message or refuses.
    #[inline(always)]
    pub fn of(value: &'a Value) -> Option<Self> {
        match value {
            Value::Int(integer) => Some(Self::Int(*integer)),
            Value::InternedStr(string) => Some(Self::Interned(string)),
            Value::String(string) => Some(Self::Str(string)),
            Value::Boolean(flag) => Some(Self::Int(i64::from(flag.get()))),
            _ => None,
        }
    }

    /// The element of `array` at this key.
    #[inline]
    pub fn get(self, array: &PhpArray) -> Option<&Value> {
        match self {
            Self::Int(integer) => array.get_int(integer),
            Self::Interned(string) => array.get_interned(string),
            Self::Str(string) => array.get_str(string),
        }
    }

    /// The element of `array` at this key, to change it in place.
    #[inline]
    pub fn get_mut(self, array: &mut PhpArray) -> Option<&mut Value> {
        match self {
            Self::Int(integer) => array.get_mut_int(integer),
            Self::Interned(string) => array.get_mut_interned(string),
            Self::Str(string) => array.get_mut_str(string),
        }
    }

    /// The integer this key names, if it names one.
    #[inline]
    pub fn as_int(self) -> Option<i64> {
        match self {
            Self::Int(integer) => Some(integer),
            Self::Interned(string) => string.numeric_key(),
            Self::Str(string) => numeric_string_key(string.as_bytes()),
        }
    }

    /// The key as an array stores it.
    pub fn to_key(self) -> ArrayKey {
        match self {
            Self::Int(integer) => ArrayKey::Int(integer),
            Self::Interned(string) => string.to_array_key(),
            Self::Str(string) => ArrayKey::from_string(string.clone()),
        }
    }
}

impl PartialEq for ArrayKey {
    #[inline]
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Int(a), Self::Int(b)) => a == b,
            (Self::Interned(a), Self::Interned(b)) => std::ptr::eq(*a, *b),
            (Self::Interned(a), Self::String(b)) | (Self::String(b), Self::Interned(a)) => {
                b.eq_interned(a)
            }
            (Self::String(a), Self::String(b)) => a == b,
            _ => false,
        }
    }
}

impl Eq for ArrayKey {}

impl Hash for ArrayKey {
    #[inline]
    fn hash<H: Hasher>(&self, state: &mut H) {
        match self {
            Self::Int(i) => {
                0u8.hash(state);
                i.hash(state);
            }
            Self::Interned(s) => {
                1u8.hash(state);
                s.as_bytes().hash(state);
            }
            Self::String(s) => {
                1u8.hash(state);
                s.as_bytes().hash(state);
            }
        }
    }
}

impl ArrayKey {
    pub fn int(i: i64) -> Self {
        ArrayKey::Int(i)
    }

    pub fn str(s: impl Into<PhpString>) -> Self {
        ArrayKey::String(s.into())
    }

    /// Normalizes a static/compile-time string into an interned array key (or
    /// an integer key if numeric), avoiding any `Rc` allocation or digit scan
    /// on subsequent lookups.
    #[inline]
    pub fn interned(bytes: &[u8]) -> Self {
        match InternedStr::try_intern(bytes) {
            Some(s) => s.to_array_key(),
            None => Self::from_string(PhpString::from(bytes)),
        }
    }

    /// Creates an interned string key without numeric normalisation (for PHP
    /// property names like `"\0Class\0prop"` or declared property keys).
    #[inline]
    pub fn interned_str(bytes: &[u8]) -> Self {
        match InternedStr::try_intern(bytes) {
            Some(s) => ArrayKey::Interned(s),
            None => ArrayKey::String(PhpString::from(bytes)),
        }
    }

    /// The key as a PHP value, a string kept as it is (no copy for an
    /// interned one): the `$name` that `__get($name)` receives.
    #[inline]
    pub fn to_name_value(&self) -> Value {
        match self {
            Self::Int(index) => Value::from(index.to_string()),
            Self::Interned(name) => Value::InternedStr(name),
            Self::String(name) => Value::String(name.clone()),
        }
    }

    /// The key of a property named `bytes` that the class does not
    /// declare: interned when the name is interned already (a name the
    /// code spells out), else an owned string. Never interns, as the name
    /// may come from a request.
    #[inline(never)]
    pub fn property_name(bytes: &[u8]) -> Self {
        match InternedStr::find(bytes) {
            Some(name) => ArrayKey::Interned(name),
            None => ArrayKey::String(PhpString::from(bytes)),
        }
    }

    /// Borrows the string bytes if this key is a string key.
    #[inline(always)]
    pub fn as_str_bytes(&self) -> Option<&[u8]> {
        match self {
            Self::Int(_) => None,
            Self::Interned(s) => Some(s.as_bytes()),
            Self::String(s) => Some(s.as_bytes()),
        }
    }

    /// Borrows this key as a `StrRef` if it is a string key.
    #[inline(always)]
    pub fn str_ref(&self) -> Option<StrRef<'_>> {
        match self {
            Self::Int(_) => None,
            Self::Interned(s) => Some(StrRef::Interned(s)),
            Self::String(s) => Some(StrRef::Dynamic(s)),
        }
    }

    /// Normalize an owned string as PHP does for `$array[$key]`.
    pub fn from_string(string: PhpString) -> Self {
        match numeric_string_key(string.as_bytes()) {
            Some(key) => Self::Int(key),
            None => Self::String(string),
        }
    }

    /// Normalises a PHP value into an array key, reporting deprecations and
    /// warnings to `diag` exactly as PHP 8.5 does.
    ///
    /// * ints stay, floats go through the `(int)` cast (out of range gives 0
    ///   with a warning, precision loss a deprecation);
    /// * `bool` becomes 0/1, `null` becomes `""` with a deprecation;
    /// * strings that are canonical decimal integers in range become ints
    ///   (no leading zeros, at most one leading `-`, no other characters);
    /// * arrays and objects are a TypeError, resources use their id.
    pub fn from_value_diag(value: &Value, diag: &mut dyn Diagnostics) -> Result<ArrayKey, OpError> {
        match &*value.deref() {
            Value::Int(i) => Ok(ArrayKey::Int(*i)),
            Value::Boolean(b) => Ok(ArrayKey::Int(b.get() as i64)),
            Value::Double(f) => Ok(ArrayKey::Int(crate::convert::float_to_key_int(
                f.get(),
                diag,
            ))),
            Value::Null => {
                diag.deprecated(
                    "Using null as an array offset is deprecated, use an empty string instead"
                        .to_string(),
                );
                Ok(ArrayKey::Interned(InternedStr::empty()))
            }
            Value::InternedStr(s) => Ok(s.to_array_key()),
            Value::String(s) => Ok(match numeric_string_key(s.as_bytes()) {
                Some(key) => Self::Int(key),
                None => Self::String(s.clone()),
            }),
            Value::Array(_) => Err(OpError::type_error(
                "Cannot access offset of type array on array".to_string(),
            )),
            Value::Object(o) => Err(OpError::type_error(format!(
                "Cannot access offset of type {} on array",
                o.class.display_name()
            ))),
            Value::Resource(r) => {
                diag.warning(format!(
                    "Resource ID#{} used as offset, casting to integer ({})",
                    r.id, r.id
                ));
                Ok(ArrayKey::Int(r.id))
            }
            Value::Reference(_) => unreachable!("deref returns non-reference values"),
        }
    }

    /// Same as [`ArrayKey::from_value_diag`] with diagnostics discarded.
    pub fn from_value(value: &Value) -> Result<ArrayKey, OpError> {
        let mut n = crate::error::NoDiagnostics;
        Self::from_value_diag(value, &mut n)
    }
}

/// `zend_handle_numeric_str_ex`: canonical decimal integer key. Rejects
/// leading zeros (`"05"`, `"-0"`), `+`, whitespace, and anything that does
/// not fit in `i64` (`"9223372036854775808"` stays a string).
#[inline]
pub(crate) fn numeric_string_key(bytes: &[u8]) -> Option<i64> {
    let (&first, rest) = bytes.split_first()?;
    // Most numeric keys are short positive numbers: at most 18 digits
    // cannot overflow `i64`, so the loop needs no range check.
    if matches!(first, b'1'..=b'9') && rest.len() < 18 {
        let mut acc = i64::from(first - b'0');
        for &b in rest {
            if !b.is_ascii_digit() {
                return None;
            }
            acc = acc * 10 + i64::from(b - b'0');
        }
        return Some(acc);
    }
    if !first.is_ascii_digit() && first != b'-' {
        return None;
    }
    numeric_string_key_long(bytes)
}

/// Keys starting with `0` or `-`, and keys of 19 or more digits.
fn numeric_string_key_long(bytes: &[u8]) -> Option<i64> {
    let (digits, neg) = match bytes.split_first() {
        Some((b'-', rest)) => (rest, true),
        _ => (bytes, false),
    };
    // "0" is the only key that may start with 0: not "00", "05" or "-0".
    if digits.is_empty() || (digits[0] == b'0' && bytes.len() > 1) || digits.len() > 19 {
        return None;
    }
    let mut acc: u64 = 0;
    for &b in digits {
        if !b.is_ascii_digit() {
            return None;
        }
        acc = acc * 10 + u64::from(b - b'0');
    }
    if neg {
        if acc > i64::MIN.unsigned_abs() {
            return None;
        }
        Some((acc as i64).wrapping_neg())
    } else if acc > i64::MAX as u64 {
        None
    } else {
        Some(acc as i64)
    }
}
