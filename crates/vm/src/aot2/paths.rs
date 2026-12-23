//! `$this->items[$group][$key]` as one borrow.
//!
//! ```text
//! object ─slot 0─> array ─'app'─> array ─$key─> value
//!        borrowed        borrowed       borrowed   the only one that is copied
//! ```
//!
//! Taken step by step, every array on the way would get a cell in the heap
//! and a count on its `Rc`, only to be given up one step later. Here the
//! walk goes from borrow to borrow, and what it was for (a value, or whether
//! there is one) is settled while the last borrow is held.
//!
//! The shape of a path is a type, so each shape is one function that all the
//! places with that shape share. What such a function does not answer (a
//! reference, a lazy object, a base that is no array) it leaves to the
//! single steps, which also decide what declines.

use phera_bytecode::FetchMode;
use phera_value::{InternedStr, Object, PhpArray, Value};

use super::abi::{Aot2Path, Aot2Res, Aot2Val, COMPARE_DECLINED, PathStep, walk_steps};
use super::arrays::{element_at, is_quiet};
use super::heap::Heap;
use crate::Vm;

impl Vm {
    /// Hands the value at the end of `path` to `end`. `None`: not without
    /// more than borrows.
    #[inline(always)]
    fn walk<P: Aot2Path, T>(
        &self,
        at: &Value,
        path: P,
        quiet: bool,
        end: impl FnOnce(&Value) -> T,
    ) -> Option<T> {
        let Some((step, rest)) = path.split() else {
            return (!at.is_reference()).then(|| end(at));
        };
        let found = match step {
            PathStep::Slot(slot) => return self.walk_slot(at, slot, rest, quiet, end),
            PathStep::Literal(constant) => self.literal_of(at, constant)?,
            PathStep::Index(index) => array_of(at)?.get_int(index),
            PathStep::Key(key) if key.is_int48() => array_of(at)?.get_int(key.small_int()),
            PathStep::Key(key) if key.is_string() => {
                element_at(self.request_heap(), array_of(at)?, key)
            }
            PathStep::Key(_) => return None,
        };
        match found {
            Some(found) => self.walk(found, rest, quiet, end),
            // Whatever follows is null as well.
            None if quiet => Some(end(&Value::Null)),
            None => None,
        }
    }

    #[inline(always)]
    fn walk_slot<P: Aot2Path, T>(
        &self,
        at: &Value,
        slot: u32,
        rest: P,
        quiet: bool,
        end: impl FnOnce(&Value) -> T,
    ) -> Option<T> {
        let Value::Object(object) = at else {
            return None;
        };
        if self.is_lazy(object) {
            return None;
        }
        object
            .with_properties(
                |properties| match properties.slot_entry_fast(slot as usize) {
                    Some(Some(found)) => self.walk(found, rest, quiet, end),
                    _ => None,
                },
            )
            .flatten()
    }

    #[inline(always)]
    fn is_lazy(&self, object: &Object) -> bool {
        self.classes.has_lazy_objects && object.lazy().is_some()
    }

    /// The element under a string constant, and `None` around it when the
    /// constant was not made yet.
    #[inline(always)]
    fn literal_of<'a>(&self, at: &'a Value, constant: u32) -> Option<Option<&'a Value>> {
        let key: &'static InternedStr = self.aot2.literals.get(constant as usize)?.get()?;
        Some(array_of(at)?.get_interned(key))
    }

    /// [`Vm::walk`] from the word a body has.
    #[inline(always)]
    pub(super) fn walk_from<P: Aot2Path, T>(
        &self,
        base: Aot2Val,
        path: P,
        mode: u32,
        end: impl FnOnce(&Value) -> T,
    ) -> Option<T> {
        if !(base.is_heap_array() || base.is_object()) {
            return self.walk_word(base, path, mode, end);
        }
        let at = self.request_heap().cell(base.handle());
        self.walk(at, path, is_quiet(mode), end)
    }

    /// The bases without a cell: null, `[]`, and a string, whose offsets are
    /// strings of one byte.
    #[inline(always)]
    fn walk_word<P: Aot2Path, T>(
        &self,
        base: Aot2Val,
        path: P,
        mode: u32,
        end: impl FnOnce(&Value) -> T,
    ) -> Option<T> {
        let (step, rest) = path.split()?;
        if base.is_string() {
            let index = match step {
                PathStep::Index(index) => index,
                PathStep::Key(key) if key.is_int48() => key.small_int(),
                _ => return None,
            };
            if rest.split().is_some() || mode == FetchMode::Destructure as u32 {
                return None;
            }
            let mut temp = [0; Aot2Val::SMALL_STR_MAX];
            let bytes = self.request_heap().bytes(base, &mut temp);
            let byte = *bytes.get(usize::try_from(index).ok()?)?;
            return Some(end(&Value::InternedStr(InternedStr::byte(byte))));
        }
        let is_key = match step {
            PathStep::Key(key) => key.is_int48() || key.is_string(),
            PathStep::Slot(_) => false,
            _ => true,
        };
        let is_empty = base.is_unset() || base == Aot2Val::EMPTY_ARR && is_key;
        (is_quiet(mode) && is_empty).then(|| end(&Value::Null))
    }

    #[inline(always)]
    pub(super) fn value_at<P: Aot2Path, const OWN: bool>(
        &mut self,
        base: Aot2Val,
        path: P,
        mode: u32,
    ) -> Aot2Res {
        match self.walk_from(base, path, mode, Heap::read_value) {
            Some(Ok(word)) => Aot2Res::new(word),
            Some(Err((tag, value))) => {
                Aot2Res::new(self.request_heap_mut().import_cell(tag, value, !OWN))
            }
            None => walk_steps(self, base, path, mode, OWN),
        }
    }

    #[inline(always)]
    pub(super) fn test_at<P: Aot2Path>(
        &mut self,
        base: Aot2Val,
        path: P,
        mode: u32,
        test: impl FnOnce(&Value) -> u32,
        after: impl FnOnce(&mut Self, Aot2Val) -> u32,
    ) -> u32 {
        if let Some(answer) = self.walk_from(base, path, mode, test) {
            return answer;
        }
        let found = walk_steps(self, base, path, mode, false);
        if found.declined() {
            return COMPARE_DECLINED;
        }
        after(self, found.val())
    }

    /// `===` of a value in place and a word.
    #[inline(always)]
    pub(super) fn is_same(&self, value: &Value, word: Aot2Val) -> bool {
        match value {
            Value::InternedStr(string) => {
                if word.is_interned_str() {
                    return string.id() == word.handle();
                }
                word.is_string() && self.same_text(string.as_bytes(), word)
            }
            Value::String(string) => word.is_string() && self.same_text(string.as_bytes(), word),
            Value::Int(value) if word.is_int48() => *value == word.small_int(),
            Value::Boolean(value) => word == Aot2Val::bool(value.get()),
            Value::Null => word.is_unset(),
            _ => self.same_value(value, word),
        }
    }

    #[inline(never)]
    fn same_text(&self, text: &[u8], word: Aot2Val) -> bool {
        let mut temp = [0; Aot2Val::SMALL_STR_MAX];
        self.request_heap().bytes(word, &mut temp) == text
    }

    #[inline(never)]
    fn same_value(&self, value: &Value, word: Aot2Val) -> bool {
        let mut temp = Value::Null;
        crate::fast_values::identical(value, self.request_heap().view(word, &mut temp))
    }
}

#[inline(always)]
fn array_of(value: &Value) -> Option<&PhpArray> {
    match value {
        Value::Array(array) => Some(array),
        _ => None,
    }
}

/// A test of the value at the end of a path, as [`Aot2Runtime`] answers it.
#[inline(always)]
pub(super) fn truthy(value: &Value) -> u32 {
    match value {
        Value::Boolean(value) => value.get().into(),
        Value::Double(value) if value.get().is_nan() => COMPARE_DECLINED,
        value => phera_value::to_bool(value).into(),
    }
}
