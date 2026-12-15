//! Between [`WordVal`] and the `phera_value::Value` that the extensions and
//! the shared coercion rules use.
//!
//! Only cold paths cross this border: an operator on mixed types, a
//! built-in without a kernel. Strings and arrays are copied.

use std::rc::Rc;

use phera_value::{ArrayKey, CollectDiagnostics, OpError, PhpArray, Value};

use super::array::{WordArray, WordKey};
use super::heap::{Other, Payload};
use super::val::WordVal;
use super::{Res, WordVm};

/// How deep arrays may nest before this VM stops following them.
pub(super) const DEEPEST: u32 = 500;

impl WordVm<'_> {
    /// Whether an array has an element that a variable is a reference to.
    /// The host gets copies, in which that bond is lost.
    pub fn shares_references(&self, value: WordVal) -> bool {
        let Some(array) = self.heap.array_ref(self.heap.deref(value)) else {
            return false;
        };
        array.iter().any(|(_, element)| match element.is_ref() {
            true => self.heap.count(element) > 1 || self.shares_references(element),
            false => element.is_heap_array() && self.shares_references(element),
        })
    }

    /// A copy of a value for the host. `None` for an object of the program,
    /// which the host could not call methods of, and for an array nested so
    /// deep that it probably contains itself.
    pub fn to_value(&self, value: WordVal) -> Option<Value> {
        self.to_value_at(value, 0)
    }

    fn to_value_at(&self, value: WordVal, depth: u32) -> Option<Value> {
        let value = self.heap.deref(value);
        Some(match value {
            WordVal::UNDEF | WordVal::NULL => Value::Null,
            WordVal::FALSE => Value::Bool(false),
            WordVal::TRUE => Value::Bool(true),
            WordVal::EMPTY_ARR => Value::empty_array(),
            _ if value.is_int48() => Value::Int(value.small_int()),
            _ if value.is_float() => Value::Float(value.as_float()),
            _ if value.is_string() => Value::from_bytes(&self.heap.strings.bytes(value)),
            _ if value.is_heap_array() && depth > DEEPEST => return None,
            _ if value.is_heap_array() => {
                let array = self.heap.array_ref(value)?;
                let mut copy = PhpArray::with_capacity(array.len());
                for (key, element) in array.iter() {
                    copy.insert(self.to_key(key), self.to_value_at(element, depth + 1)?);
                }
                if let Some(next) = array.next_key()
                    && copy.next_free_index() != Some(next)
                {
                    // An element that was removed had a larger key.
                    let removed = ArrayKey::int(next - 1);
                    copy.insert(removed.clone(), Value::Null);
                    copy.remove(&removed);
                }
                Value::Array(Rc::new(copy))
            }
            _ if value.is_object() => match &self.heap.object(value).payload {
                Payload::Host(object) => {
                    Value::Object(object.clone().downcast::<phera_value::Object>().ok()?)
                }
                _ => return None,
            },
            _ => match &self.heap.others.data[value.handle() as usize] {
                Other::Int(integer) => Value::Int(*integer),
                Other::Host(resource) => {
                    Value::Resource(resource.clone().downcast::<phera_value::Resource>().ok()?)
                }
                _ => Value::Int(value.small_int()),
            },
        })
    }

    fn to_key(&self, key: WordKey) -> ArrayKey {
        match key.as_string() {
            Some(word) => ArrayKey::str(&*self.heap.strings.bytes(word)),
            None => ArrayKey::int(key.as_int().unwrap_or_default()),
        }
    }

    /// A value the host made, as a value of this VM that the caller owns.
    pub fn from_value(&mut self, value: &Value) -> Res<WordVal> {
        self.word_of(value, 0)
    }

    fn word_of(&mut self, value: &Value, depth: u32) -> Res<WordVal> {
        if depth > DEEPEST {
            return self.unsupported("an array nested this deep");
        }
        Ok(match value {
            Value::Null => WordVal::NULL,
            Value::Bool(value) => WordVal::bool(*value),
            Value::Int(value) => self.heap.int(*value),
            Value::Float(value) => WordVal::float(*value),
            Value::InternedStr(text) => self.heap.strings.create(text.as_bytes()),
            Value::String(text) => self.heap.strings.create(text.as_bytes()),
            Value::Array(array) => {
                let mut copy = WordArray::with_capacity(array.len());
                for (key, element) in array.iter() {
                    let element = self.word_of(element, depth + 1)?;
                    let key = match key {
                        ArrayKey::Int(key) => WordKey::int(key),
                        ArrayKey::Interned(text) => self.owned_key(text.as_bytes()),
                        ArrayKey::String(text) => self.owned_key(text.as_bytes()),
                    };
                    copy.insert_new(key, element);
                }
                copy.remember_next_key(array.next_free_index());
                self.heap.array(copy)
            }
            Value::Reference(cell) if Rc::strong_count(cell) > 1 => {
                return self.unsupported("a reference made by a built-in");
            }
            Value::Reference(cell) => return self.word_of(&cell.borrow(), depth + 1),
            Value::Object(object) => {
                let Some(class) = self.host_class(object.class.name()) else {
                    return self.unsupported("an object made by a built-in");
                };
                return self.host_object(class, object.clone());
            }
            Value::Resource(resource) => self.heap.host_value(resource.clone()),
        })
    }

    /// A key made of bytes the caller has, owned by the array it goes into.
    /// The host already turned integer strings into integers.
    pub(super) fn owned_key(&mut self, bytes: &[u8]) -> WordKey {
        let word = self.heap.strings.create(bytes);
        self.heap.strings.name_key(word)
    }

    /// Runs an operation of `phera_value` on a converted operand, raising
    /// what it reports.
    pub(super) fn with_values<T>(
        &mut self,
        operands: &[WordVal],
        operation: impl FnOnce(&[Value], &mut CollectDiagnostics) -> Result<T, OpError>,
    ) -> Res<T> {
        let mut values = smallvec::SmallVec::<[Value; 2]>::new();
        for &operand in operands {
            match self.to_value(operand) {
                Some(value) => values.push(value),
                None => return self.unsupported("this operator on objects"),
            }
        }
        let mut diagnostics = CollectDiagnostics::default();
        let result = operation(&values, &mut diagnostics);
        if !diagnostics.entries.is_empty() {
            self.report(diagnostics)?;
        }
        match result {
            Ok(result) => Ok(result),
            Err(error) => self.throw_error(error.kind.class_name(), error.message),
        }
    }
}
