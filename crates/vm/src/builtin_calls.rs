//! The slow operands of specialized calls retain the standard native binder.
//!
//! ```php
//! count($countable);  // invokes the object's PHP method
//! strlen($number);    // coerces weakly or throws in a strict calling file
//! ```

use phera_bytecode::{BuiltinFrame, BuiltinUnary, ConstId, Reg};
use phera_extension_api::NativeError;
use phera_value::Value;

use crate::calls::callback_binding::ArgumentBinding;
use crate::{Vm, calls::execution_loop::BatchExit};

impl Vm {
    #[inline(never)]
    pub(crate) fn execute_builtin_frame(
        &mut self,
        operation: BuiltinFrame,
        destination: Reg,
    ) -> Result<(), NativeError> {
        let value = match operation {
            BuiltinFrame::ArgumentCount | BuiltinFrame::ArgumentsFrom(_) => {
                let frame = self
                    .current()
                    .ok_or_else(|| internal_error!("builtin caller frame"))?;
                if let BuiltinFrame::ArgumentsFrom(first) = operation {
                    self.argument_array(frame, first as usize)?
                } else {
                    Value::Int(frame.argument_count() as i64)
                }
            }
            BuiltinFrame::CalledClass => self.called_class_name()?,
            BuiltinFrame::AssertionsDisabled => Value::Bool(self.assertions_disabled()),
        };
        self.set(destination, value);
        Ok(())
    }

    /// A built-in's own instruction. An operand it cannot take as it is goes
    /// to the native function, bound as `binding`: `Frameless` for
    /// `\strlen($x)`, which PHP runs as an operator with no frame, `Caller`
    /// for a namespaced `strlen($x)`, which PHP calls.
    #[cold]
    pub(crate) fn execute_builtin_unary(
        &mut self,
        operation: BuiltinUnary,
        source: Reg,
        destination: Reg,
        binding: ArgumentBinding,
    ) -> Result<Option<BatchExit>, NativeError> {
        let value = self.read_local(source);
        // PHP calls these like any function, so a failure has its frame.
        let binding = if matches!(operation, BuiltinUnary::ObjectId | BuiltinUnary::StrToLower) {
            ArgumentBinding::Caller
        } else {
            binding
        };
        let name = match operation {
            BuiltinUnary::Strlen => "strlen",
            BuiltinUnary::Count => "count",
            BuiltinUnary::Sizeof => "sizeof",
            BuiltinUnary::ObjectId => "spl_object_id",
            BuiltinUnary::StrToLower => "strtolower",
            BuiltinUnary::GetClass => {
                if let Value::Object(object) = &value {
                    self.set(destination, Value::from(object.class.name()));
                    return Ok(None);
                }
                "get_class"
            }
            BuiltinUnary::Defined => {
                let name = match &value {
                    Value::InternedStr(name) => name.to_string_lossy(),
                    Value::String(name) => name.to_string_lossy(),
                    Value::Float(_) => {
                        phera_value::to_php_string(&value, &mut phera_value::NoDiagnostics)?
                            .to_string_lossy()
                    }
                    _ => return Err(internal_error!("defined builtin literal")),
                };
                let exists = ["true", "false", "null"]
                    .iter()
                    .any(|special| special.eq_ignore_ascii_case(&name))
                    || self.constants.contains_key(name.as_ref());
                self.set(destination, Value::Bool(exists));
                return Ok(None);
            }
            _ => {
                let result = builtin_value(operation, &value)
                    .ok_or_else(|| internal_error!("invalid builtin operand"))?;
                self.set(destination, result);
                return Ok(None);
            }
        };
        self.call_builtin_fallback(name, [value], destination, binding)
    }

    /// Numeric string keys go through the same normalization as array lookups.
    #[inline(never)]
    pub(crate) fn execute_array_key_exists(
        &mut self,
        key: Reg,
        array: Reg,
        destination: Reg,
    ) -> Result<Option<BatchExit>, NativeError> {
        let key = self.read_local(key);
        let array = self.read_local(array);
        if let Value::Array(array) = &array {
            let found = match &key {
                Value::Int(key) => Some(array.contains_int(*key)),
                Value::Bool(key) => Some(array.contains_int(i64::from(*key))),
                Value::InternedStr(key) => Some(array.contains_interned(key)),
                Value::String(key) => Some(array.contains_str(key)),
                _ => None,
            };
            if let Some(found) = found {
                self.set(destination, Value::Bool(found));
                return Ok(None);
            }
        }
        self.call_builtin_fallback(
            "array_key_exists",
            [key, array],
            destination,
            ArgumentBinding::Frameless,
        )
    }

    /// String and integer literals compare without allocating a new haystack.
    #[inline(never)]
    pub(crate) fn execute_in_literal_array(
        &mut self,
        needle: Reg,
        haystack: ConstId,
        strict: bool,
        destination: Reg,
    ) -> Result<Option<BatchExit>, NativeError> {
        let needle = self.read_local(needle);
        let frame = self
            .current()
            .ok_or_else(|| internal_error!("literal search frame"))?;
        let Some(Value::Array(values)) = frame.cache().constants.get(haystack.index()) else {
            return Err(internal_error!("literal search haystack"));
        };
        let found = match &needle {
            Value::InternedStr(needle) => values.values().any(|value| match value {
                Value::InternedStr(other) => std::ptr::eq(*other, *needle),
                Value::String(other) => other.as_bytes() == needle.as_bytes(),
                _ => false,
            }),
            Value::String(needle) => values.values().any(|value| {
                value
                    .as_str_bytes()
                    .is_some_and(|bytes| bytes == needle.as_bytes())
            }),
            Value::Int(needle) if strict => values
                .values()
                .any(|value| matches!(value, Value::Int(value) if value == needle)),
            _ if strict => false,
            _ => {
                return self.call_builtin_fallback(
                    "in_array",
                    [needle, Value::Array(values.clone()), Value::Bool(false)],
                    destination,
                    ArgumentBinding::Frameless,
                );
            }
        };
        self.set(destination, Value::Bool(found));
        Ok(None)
    }

    #[cold]
    fn call_builtin_fallback<const N: usize>(
        &mut self,
        name: &str,
        arguments: [Value; N],
        destination: Reg,
        binding: ArgumentBinding,
    ) -> Result<Option<BatchExit>, NativeError> {
        let mut callee = self.resolve_callee(name)?;
        callee.argument_binding = binding;
        self.prepare_call(callee)?;
        for (index, value) in arguments.into_iter().enumerate() {
            self.store_sent_value(index, value)?;
        }
        self.call_native(destination)
    }
}

/// String length and array size need only the operand's representation.
#[inline]
pub(crate) fn builtin_value(operation: BuiltinUnary, value: &Value) -> Option<Value> {
    use BuiltinUnary as B;
    match (operation, value) {
        (_, Value::Reference(_)) => None,
        (B::Strlen, Value::InternedStr(string)) => Some(Value::Int(string.len() as i64)),
        (B::Strlen, Value::String(string)) => Some(Value::Int(string.len() as i64)),
        (B::Count | B::Sizeof, Value::Array(array)) => Some(Value::Int(array.len() as i64)),
        (B::TypeCheck(mask), value) => {
            Some(Value::Bool(mask.intersects(crate::types::own_type(value))))
        }
        (B::IsResource, value) => Some(Value::Bool(matches!(
            value,
            Value::Resource(resource) if !resource.is_closed()
        ))),
        (B::GetType, value) => Some(Value::from(value.gettype_name())),
        (B::ObjectId, Value::Object(object)) => Some(Value::Int(object.id.into())),
        (B::GetClass, Value::Object(object)) => Some(Value::from(object.class.name())),
        // A string with no capital letter is its own lower case, as in PHP.
        (B::StrToLower, Value::String(string)) => Some(Value::String(
            if string.as_bytes().iter().any(u8::is_ascii_uppercase) {
                string.as_bytes().to_ascii_lowercase().into()
            } else {
                string.clone()
            },
        )),
        (B::StrToLower, Value::InternedStr(string)) => {
            Some(if string.as_bytes().iter().any(u8::is_ascii_uppercase) {
                Value::String(string.as_bytes().to_ascii_lowercase().into())
            } else {
                Value::InternedStr(string)
            })
        }
        _ => None,
    }
}

/// Fast `VmVal`-native unary builtins (`strlen`, `count`, `is_*`, `gettype`,
/// `spl_object_id`, `get_class`, `strtolower`) with zero `Value` conversion.
#[inline]
pub(crate) fn builtin_vm_val(
    operation: BuiltinUnary,
    val: crate::vm_val::VmVal,
    heap: &mut crate::vm_heap::VmHeap,
) -> Option<crate::vm_val::VmVal> {
    use crate::vm_val::VmVal;
    use BuiltinUnary as B;
    if val.is_undef() || val.is_ref_handle() {
        return None;
    }
    match operation {
        B::Strlen => {
            let len = if let Some(s) = val.as_interned() {
                s.len()
            } else if val.is_small_str() {
                val.small_str_len()
            } else if val.is_str_handle() {
                heap.strings.get(val.handle()).len()
            } else {
                return None;
            };
            Some(heap.alloc_int(len as i64))
        }
        B::Count | B::Sizeof => {
            if val.is_empty_arr() {
                Some(VmVal::from_i32(0))
            } else if val.is_arr_handle() {
                let len = heap.arrays.get(val.handle()).len() as i64;
                Some(heap.alloc_int(len))
            } else {
                None
            }
        }
        B::TypeCheck(mask) => Some(VmVal::from_bool(mask.intersects(heap.own_type(val)))),
        B::IsResource => Some(VmVal::from_bool(
            val.is_res_handle() && !heap.res.get(val.handle()).is_closed(),
        )),
        B::GetType => {
            let name: &'static [u8] = if val.is_float() {
                b"double"
            } else if val.is_null() {
                b"NULL"
            } else if val.is_bool() {
                b"boolean"
            } else if val.is_any_int() {
                b"integer"
            } else if val.is_any_string() {
                b"string"
            } else if val.is_any_array() {
                b"array"
            } else if val.is_obj_handle() {
                b"object"
            } else if val.is_res_handle() {
                if heap.res.get(val.handle()).is_closed() {
                    b"resource (closed)"
                } else {
                    b"resource"
                }
            } else {
                return None;
            };
            Some(heap.from_bytes(name))
        }
        B::ObjectId => {
            let obj = heap.as_object(val)?;
            Some(heap.alloc_int(obj.id.into()))
        }
        B::GetClass => {
            let name = heap.as_object(val)?.class.name().as_bytes().to_vec();
            Some(heap.from_vec(name))
        }
        B::StrToLower => {
            let mut small_buf = [0u8; 5];
            let bytes = heap.str_bytes(val, &mut small_buf)?;
            if bytes.iter().any(u8::is_ascii_uppercase) {
                let lower = bytes.to_ascii_lowercase();
                Some(heap.alloc_str(phera_value::PhpString::from(lower)))
            } else {
                heap.inc_ref(val);
                Some(val)
            }
        }
        _ => None,
    }
}
