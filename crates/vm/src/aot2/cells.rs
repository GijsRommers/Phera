//! PHP references in compiled code.
//!
//! ```php
//! function skip(string $text, int &$at) { while ($text[$at] === ' ') { $at++; } }
//! ```
//!
//! A word for `$at` stands for the reference itself, which the caller and
//! this function share. Compiled code reads and writes the value inside it
//! where the program does.

use phera_bytecode::{BinaryOp, Instruction as I, Reg};
use phera_value::Shared;
use phera_value::{PhpArray, Value};
use std::cell::RefCell;

use super::abi::Aot2Val;
use super::arrays::{is_key, removable, remove, storable, store};
use super::heap::Heap;
use crate::Vm;
use crate::code_table::FunctionIndex;

impl Heap {
    /// The reference a word of [`Aot2Val::is_ref`] stands for.
    #[inline(always)]
    fn reference(&self, cell: Aot2Val) -> Option<&Shared<RefCell<Value>>> {
        match self.cell(cell.handle()) {
            Value::Reference(cell) => Some(cell),
            _ => None,
        }
    }

    /// What `test` finds in a reference.
    pub(super) fn within<T>(&self, cell: Aot2Val, test: impl FnOnce(&Value) -> T) -> Option<T> {
        Some(test(&*self.reference(cell)?.try_borrow().ok()?))
    }

    /// A word for a value, or for a reference.
    #[inline]
    pub(super) fn import_any(&mut self, value: Value) -> Aot2Val {
        match value {
            Value::Reference(cell) => self.import_reference(cell),
            value => self.import(value),
        }
    }

    #[inline]
    pub(super) fn load_reference(&mut self, cell: Aot2Val) -> Aot2Val {
        let read = self.reference(cell).map(|cell| {
            let value = cell.borrow();
            Self::read_value(&value)
        });
        match read {
            Some(Ok(word)) => word,
            Some(Err((tag, value))) => self.import_cell(tag, value, false),
            None => Aot2Val::NULL,
        }
    }

    /// Moves a value into a reference.
    #[inline]
    pub(super) fn store_reference(&mut self, cell: Aot2Val, value: Aot2Val) {
        self.settle();
        let value = self.take(value);
        let old = self.reference(cell).map(|cell| cell.replace(value));
        drop(old);
    }

    /// `$reference[k1][k2] = $value`, under the conditions of `write_dims`.
    pub(super) fn write_reference(
        &mut self,
        cell: Aot2Val,
        keys: &[Aot2Val],
        value: Aot2Val,
    ) -> bool {
        self.settle();
        let Some(reference) = self.reference(cell) else {
            return false;
        };
        let Ok(mut content) = reference.try_borrow_mut() else {
            return false;
        };
        let array = match &*content {
            Value::Array(array) => Some(&**array),
            Value::Null => None,
            _ => return false,
        };
        if !storable(self, array, keys) {
            return false;
        }
        // The value may be read through the same reference, and the array then
        // goes in itself, which the interpreter tells from a copy.
        let mut temp = Value::Null;
        match (self.view(value, &mut temp), array) {
            (Value::Array(value), Some(array)) if std::ptr::eq(&**value, array) => return false,
            (Value::Null, None) => return false,
            _ => {}
        }
        if array.is_none() {
            *content = Value::Array(PhpArray::empty_rc());
        }
        let value = self.export(value);
        let old = match &mut *content {
            Value::Array(array) => store(self, array, keys, value),
            _ => None,
        };
        drop(content);
        drop(old);
        true
    }

    pub(super) fn unset_in_reference(&mut self, cell: Aot2Val, keys: &[Aot2Val]) -> bool {
        self.settle();
        let Some(reference) = self.reference(cell) else {
            return false;
        };
        let Ok(mut content) = reference.try_borrow_mut() else {
            return false;
        };
        let removed = match &mut *content {
            Value::Null => return keys.iter().all(|&key| is_key(key)),
            Value::Array(array) if removable(self, array, keys) => remove(self, array, keys),
            _ => return false,
        };
        drop(content);
        drop(removed);
        true
    }

    /// `$reference .= $value`, in place when nobody shares the string.
    pub(super) fn append_reference(&mut self, cell: Aot2Val, value: Aot2Val) -> bool {
        self.settle();
        let mut temp = Value::Null;
        let value = self.view(value, &mut temp);
        let Some(reference) = self.reference(cell) else {
            return false;
        };
        let Ok(mut content) = reference.try_borrow_mut() else {
            return false;
        };
        if crate::fast_values::append_operand(&mut content, value) {
            return true;
        }
        if !matches!(&*content, Value::InternedStr(_) | Value::String(_)) {
            return false;
        }
        let joined = crate::fast_values::plain_binary(BinaryOp::Concat, &content, value);
        joined.map(|joined| *content = joined).is_some()
    }
}

impl Vm {
    /// Whether a typed property shares a reference.
    #[inline]
    pub(super) fn is_constrained(&self, cell: Aot2Val) -> bool {
        let holders = self.property_references.borrow();
        !holders.constraints.is_empty()
            && self.request_heap().reference(cell).is_none_or(|cell| {
                holders
                    .constraints
                    .contains_key(&(Shared::as_ptr(cell) as usize))
            })
    }

    /// The variable argument `index` of the call that `init` begins is.
    pub(super) fn sent_local(
        &self,
        function: FunctionIndex,
        init: usize,
        index: usize,
    ) -> Option<Reg> {
        let (mut inner, mut sent) = (0, 0);
        for instruction in self.code.instructions(function).get(init + 1..)? {
            match *instruction {
                I::InitCall { .. }
                | I::InitMethodCall { .. }
                | I::InitStaticCall { .. }
                | I::InitDynamicCall { .. }
                | I::InitUserCallback { .. }
                | I::DynamicMethodCall { .. }
                | I::StaticCall { .. }
                | I::New { .. }
                | I::NewDynamic { .. } => inner += 1,
                I::Call { .. } | I::MakeCallable { .. } if inner == 0 => return None,
                I::Call { .. } | I::MakeCallable { .. } => inner -= 1,
                I::SendValue { .. }
                | I::SendTake { .. }
                | I::SendConst { .. }
                | I::SendLocal { .. }
                | I::SendPath { .. }
                    if inner == 0 =>
                {
                    if sent == index {
                        return match *instruction {
                            I::SendLocal { local } => Some(local),
                            _ => None,
                        };
                    }
                    sent += 1;
                }
                _ => {}
            }
        }
        None
    }
}
