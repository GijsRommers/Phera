//! The request's refcounted register values (`VmHeap`), which `VmVal`
//! handles name.
//!
//! One slab for every kind of value: a dense `rc: Vec<u32>` (16 counts per
//! cache line) next to the cells. A handle's count sits at the same index
//! whatever it names, so copying or releasing a register is one add on one
//! array, with no dispatch on the kind. The tag bits of the [`VmVal`] say
//! which `Value` variant its cell holds.
//!
//! The paths that allocate, free, convert or separate are functions of their
//! own: they are called from hundreds of places in the interpreter loop and
//! in generated code, which must stay dense in the instruction cache.

use std::cell::RefCell;
use std::rc::Rc;

use phera_bytecode::TypeMask;
use phera_value::{Destruction, InternedStr, Object, PhpArray, PhpString, Resource, Value};

use crate::vm_val::VmVal;

/// The slab behind every refcounted `VmVal` handle of a request.
pub struct VmHeap {
    /// Registers (and other owners of a `VmVal`) per handle.
    rc: Vec<u32>,
    /// What each handle names; `Value::Null` in a free cell.
    cells: Vec<Value>,
    /// Free handles, the last one freed first.
    free: Vec<u32>,
    /// Shared pristine empty array (`VmVal::EMPTY_ARR`) for zero-cost borrows.
    empty_array: Rc<PhpArray>,
}

impl Default for VmHeap {
    fn default() -> Self {
        Self::new()
    }
}

/// A cell that does not hold what the tag of its handle says.
#[cold]
#[inline(never)]
fn wrong_cell() -> ! {
    unreachable!("the heap cell does not match its handle's tag")
}

// `from_*` move a value into this heap, so they need it mutably.
#[allow(clippy::wrong_self_convention)]
impl VmHeap {
    pub fn new() -> Self {
        Self {
            rc: Vec::new(),
            cells: Vec::new(),
            free: Vec::new(),
            empty_array: PhpArray::empty_rc(),
        }
    }

    /// How many handles are live (`0` once a request has ended).
    #[inline]
    pub fn live_count(&self) -> usize {
        self.cells.len() - self.free.len()
    }

    #[cfg(debug_assertions)]
    pub fn heap_bytes(&self) -> usize {
        self.rc.capacity() * std::mem::size_of::<u32>()
            + self.cells.capacity() * std::mem::size_of::<Value>()
            + self.free.capacity() * std::mem::size_of::<u32>()
    }

    // -------------------------------------------------------------------------
    // Allocation helpers
    // -------------------------------------------------------------------------

    /// A handle with one owner on `value`, which is of a refcounted kind.
    #[inline(never)]
    fn alloc(&mut self, value: Value) -> u32 {
        let Some(handle) = self.free.pop() else {
            return self.grow(value);
        };
        self.rc[handle as usize] = 1;
        // A free cell holds null: there is nothing to drop.
        std::mem::forget(std::mem::replace(&mut self.cells[handle as usize], value));
        handle
    }

    #[cold]
    #[inline(never)]
    fn grow(&mut self, value: Value) -> u32 {
        let handle = self.cells.len() as u32;
        self.rc.push(1);
        self.cells.push(value);
        handle
    }

    #[inline(always)]
    pub fn alloc_int(&mut self, value: i64) -> VmVal {
        match VmVal::from_i48(value) {
            Some(v) => v,
            None => self.alloc_boxed_int(value),
        }
    }

    #[inline(always)]
    pub fn from_int(&mut self, value: i64) -> VmVal {
        self.alloc_int(value)
    }

    #[cold]
    #[inline(never)]
    pub fn alloc_boxed_int(&mut self, value: i64) -> VmVal {
        VmVal::boxed_int_handle(self.alloc(Value::Int(value)))
    }

    #[inline]
    pub fn alloc_str(&mut self, value: PhpString) -> VmVal {
        match VmVal::from_small_str(value.as_bytes()) {
            Some(small) => small,
            None => VmVal::str_handle(self.alloc(Value::String(value))),
        }
    }

    #[inline(never)]
    pub fn from_bytes(&mut self, bytes: &[u8]) -> VmVal {
        match bytes {
            [] => VmVal::from_interned(InternedStr::empty()),
            [b] => VmVal::from_interned(InternedStr::byte(*b)),
            _ => match VmVal::from_small_str(bytes) {
                Some(small) => small,
                None => VmVal::str_handle(self.alloc(Value::String(PhpString::from(bytes)))),
            },
        }
    }

    #[inline(never)]
    pub fn from_vec(&mut self, bytes: Vec<u8>) -> VmVal {
        if bytes.len() <= 5 {
            return self.from_bytes(&bytes);
        }
        VmVal::str_handle(self.alloc(Value::String(PhpString::from(bytes))))
    }

    #[inline]
    pub fn alloc_arr(&mut self, value: Rc<PhpArray>) -> VmVal {
        if value.is_shared_empty() {
            VmVal::EMPTY_ARR
        } else {
            VmVal::arr_handle(self.alloc(Value::Array(value)))
        }
    }

    #[inline]
    pub fn alloc_obj(&mut self, value: Rc<Object>) -> VmVal {
        let has_dtor = value.destruction() == Destruction::Due;
        VmVal::obj_handle(self.alloc(Value::Object(value)), has_dtor)
    }

    #[inline]
    pub fn alloc_ref(&mut self, value: Rc<RefCell<Value>>) -> VmVal {
        VmVal::ref_handle(self.alloc(Value::Reference(value)))
    }

    #[inline]
    pub fn alloc_res(&mut self, value: Rc<Resource>) -> VmVal {
        VmVal::res_handle(self.alloc(Value::Resource(value)))
    }

    // -------------------------------------------------------------------------
    // Reference counting
    // -------------------------------------------------------------------------

    /// How many owners the handle of refcounted `val` has.
    #[inline(always)]
    pub fn refcount(&self, val: VmVal) -> u32 {
        self.rc[val.handle() as usize]
    }

    #[inline(always)]
    pub fn inc_ref(&mut self, val: VmVal) {
        if val.is_rc() {
            self.inc_ref_rc(val);
        }
    }

    #[inline(always)]
    pub fn inc_ref_rc(&mut self, val: VmVal) {
        self.rc[val.handle() as usize] += 1;
    }

    /// Decrements `val`'s refcount if it is refcounted.
    /// Returns `true` if a potentially destructor-bearing handle (`ARR`, `OBJ`,
    /// `REF`, `RES`) reached `rc == 0` and was dropped.
    #[inline(always)]
    pub fn dec_ref(&mut self, val: VmVal) -> bool {
        val.is_rc() && self.dec_ref_rc(val)
    }

    #[inline(always)]
    pub fn dec_ref_rc(&mut self, val: VmVal) -> bool {
        let count = &mut self.rc[val.handle() as usize];
        *count -= 1;
        if *count == 0 {
            self.free_cell(val);
            return val.may_queue_destructor();
        }
        false
    }

    /// Drops what `val`, which has no owner left, names.
    #[inline(never)]
    fn free_cell(&mut self, val: VmVal) {
        let handle = val.handle();
        let dropped = std::mem::replace(&mut self.cells[handle as usize], Value::Null);
        self.free.push(handle);
        drop(dropped);
    }

    /// Whether dropping this `VmVal` would drop the last owner of an array,
    /// object, resource, or reference (matching `fast::frees_on_drop`).
    #[inline]
    pub fn would_free_on_drop(&self, val: VmVal) -> bool {
        val.may_queue_destructor()
            && self.refcount(val) == 1
            && match self.cell(val) {
                Value::Array(array) => Rc::strong_count(array) == 1,
                Value::Object(object) => Rc::strong_count(object) == 1,
                Value::Reference(cell) => Rc::strong_count(cell) == 1,
                Value::Resource(resource) => Rc::strong_count(resource) == 1,
                _ => false,
            }
    }

    // -------------------------------------------------------------------------
    // Value boundary adapters (Phase 1 bridge to phera_value::Value)
    // -------------------------------------------------------------------------

    /// What refcounted `val` names.
    #[inline(always)]
    pub(crate) fn cell(&self, val: VmVal) -> &Value {
        &self.cells[val.handle() as usize]
    }

    #[inline(never)]
    pub fn from_value(&mut self, value: Value) -> VmVal {
        match value {
            Value::Null => VmVal::NULL,
            Value::Bool(b) => VmVal::from_bool(b),
            Value::Int(i) => self.alloc_int(i),
            Value::Float(f) => VmVal::from_f64(f),
            Value::InternedStr(s) => VmVal::from_interned(s),
            counted => self.from_counted(counted),
        }
    }

    /// [`Self::from_value`] of the kinds that need a cell. Apart from it, so
    /// that the other kinds save no registers.
    #[inline(never)]
    fn from_counted(&mut self, value: Value) -> VmVal {
        match &value {
            Value::String(string) => {
                if let Some(small) = VmVal::from_small_str(string.as_bytes()) {
                    return small;
                }
                VmVal::str_handle(self.alloc(value))
            }
            Value::Array(array) => {
                if array.is_shared_empty() {
                    return VmVal::EMPTY_ARR;
                }
                VmVal::arr_handle(self.alloc(value))
            }
            Value::Object(object) => {
                let has_dtor = object.destruction() == Destruction::Due;
                VmVal::obj_handle(self.alloc(value), has_dtor)
            }
            Value::Resource(_) => VmVal::res_handle(self.alloc(value)),
            _ => VmVal::ref_handle(self.alloc(value)),
        }
    }

    #[inline(never)]
    pub fn from_value_ref(&mut self, value: &Value) -> VmVal {
        match value {
            Value::Null => VmVal::NULL,
            Value::Bool(b) => VmVal::from_bool(*b),
            Value::Int(i) => self.alloc_int(*i),
            Value::Float(f) => VmVal::from_f64(*f),
            Value::InternedStr(s) => VmVal::from_interned(s),
            counted => self.from_counted(counted.clone()),
        }
    }

    /// Converts a `VmVal` into an owned `Value` without consuming `val`'s RC.
    /// Returns `None` for `VmVal::UNDEF`.
    #[inline]
    pub fn to_value(&self, val: VmVal) -> Option<Value> {
        if val.is_undef() {
            return None;
        }
        Some(self.to_value_defined(val))
    }

    #[inline(never)]
    pub fn to_value_defined(&self, val: VmVal) -> Value {
        if val.is_rc() {
            return crate::fast::duplicate(self.cell(val));
        }
        self.unboxed_value(val)
    }

    /// Defined `val` as a `Value`, without a second owner of what a cell
    /// holds: a value that has no cell is put in `scratch`.
    #[inline(always)]
    pub fn borrow_value<'a>(&'a self, val: VmVal, scratch: &'a mut Value) -> &'a Value {
        if val.is_rc() {
            return self.cell(val);
        }
        *scratch = self.to_value_defined(val);
        scratch
    }

    /// [`Self::borrow_value`] for an operand an instruction reads through a
    /// PHP reference: `None` if `val` is unset or a reference, which the
    /// caller reads by [`Self::to_value_deref`].
    #[inline(always)]
    pub fn borrow_plain<'a>(&'a self, val: VmVal, scratch: &'a mut Value) -> Option<&'a Value> {
        (val.is_defined() && !val.is_ref_handle()).then(|| self.borrow_value(val, scratch))
    }

    /// The `Value` of a `val` that names no cell (null for an unset one).
    #[inline(always)]
    fn unboxed_value(&self, val: VmVal) -> Value {
        if val.is_float() {
            return Value::Float(val.f64_unchecked());
        }
        match val.bits() & VmVal::TAG_MASK {
            VmVal::TAG_INT48 => Value::Int(((val.bits() as i64) << 16) >> 16),
            VmVal::TAG_INTERNED => Value::InternedStr(val.intern_id().resolve()),
            VmVal::TAG_SMALLSTR => {
                let (buf, len) = val.small_str_bytes();
                Value::String(PhpString::from(&buf[..len]))
            }
            _ => match val {
                VmVal::FALSE => Value::Bool(false),
                VmVal::TRUE => Value::Bool(true),
                VmVal::EMPTY_ARR => Value::Array(self.empty_array.clone()),
                _ => Value::Null,
            },
        }
    }

    /// Converts a `VmVal` into an owned `Value`, following any PHP reference.
    #[inline]
    pub fn to_value_deref(&self, val: VmVal) -> Option<Value> {
        match self.as_ref_cell(val) {
            Some(cell) => Some(cell.borrow().clone()),
            None => self.to_value(val),
        }
    }

    /// Consumes one RC reference of `val` and returns the owned `Value` (moving
    /// out of the slab with zero `Rc::clone` when `rc == 1`).
    #[inline(never)]
    pub fn take_value(&mut self, val: VmVal) -> Option<Value> {
        if !val.is_rc() {
            return val.is_defined().then(|| self.unboxed_value(val));
        }
        Some(self.take_counted(val))
    }

    /// [`Self::take_value`] of a `val` that names a cell.
    #[inline(never)]
    pub fn take_counted(&mut self, val: VmVal) -> Value {
        let handle = val.handle();
        let count = &mut self.rc[handle as usize];
        *count -= 1;
        if *count == 0 {
            self.free.push(handle);
            std::mem::replace(&mut self.cells[handle as usize], Value::Null)
        } else {
            crate::fast::duplicate(self.cell(val))
        }
    }

    /// Dereferences `val` into a fresh owned `VmVal` (incrementing RC for
    /// non-ref RC values, or cloning the target of a `REF` into a new handle).
    #[inline(always)]
    pub fn duplicate_deref(&mut self, val: VmVal) -> VmVal {
        if !val.is_rc() {
            return val;
        }
        if val.is_ref_handle() {
            return self.duplicate_target(val);
        }
        self.inc_ref_rc(val);
        val
    }

    #[inline(never)]
    fn duplicate_target(&mut self, val: VmVal) -> VmVal {
        let target = self.to_value_deref(val).unwrap_or_default();
        self.from_value(target)
    }

    // -------------------------------------------------------------------------
    // Direct zero-copy inspection helpers
    // -------------------------------------------------------------------------

    #[inline(always)]
    pub fn as_int(&self, val: VmVal) -> Option<i64> {
        if let Some(i) = val.as_i48() {
            Some(i)
        } else if val.is_boxed_int_handle() {
            Some(self.boxed_int(val))
        } else {
            None
        }
    }

    #[cold]
    #[inline(never)]
    fn boxed_int(&self, val: VmVal) -> i64 {
        match self.cell(val) {
            Value::Int(integer) => *integer,
            _ => wrong_cell(),
        }
    }

    #[inline(always)]
    pub fn as_array(&self, val: VmVal) -> Option<&PhpArray> {
        self.as_array_rc(val).map(Rc::as_ref)
    }

    #[inline(always)]
    pub fn as_array_rc(&self, val: VmVal) -> Option<&Rc<PhpArray>> {
        if val.is_arr_handle() {
            match self.cell(val) {
                Value::Array(array) => Some(array),
                _ => wrong_cell(),
            }
        } else if val.is_empty_arr() {
            Some(&self.empty_array)
        } else {
            None
        }
    }

    #[inline(always)]
    pub fn as_object(&self, val: VmVal) -> Option<&Rc<Object>> {
        if !val.is_obj_handle() {
            return None;
        }
        match self.cell(val) {
            Value::Object(object) => Some(object),
            _ => wrong_cell(),
        }
    }

    #[inline(always)]
    pub fn as_ref_cell(&self, val: VmVal) -> Option<&Rc<RefCell<Value>>> {
        if !val.is_ref_handle() {
            return None;
        }
        match self.cell(val) {
            Value::Reference(cell) => Some(cell),
            _ => wrong_cell(),
        }
    }

    #[inline(always)]
    pub fn as_resource(&self, val: VmVal) -> Option<&Rc<Resource>> {
        if !val.is_res_handle() {
            return None;
        }
        match self.cell(val) {
            Value::Resource(resource) => Some(resource),
            _ => wrong_cell(),
        }
    }

    #[inline(always)]
    pub fn as_php_string(&self, val: VmVal) -> Option<&PhpString> {
        if !val.is_str_handle() {
            return None;
        }
        match self.cell(val) {
            Value::String(string) => Some(string),
            _ => wrong_cell(),
        }
    }

    /// Borrows the byte slice of any string `VmVal` (`INTERNED`, `SMALLSTR`, or
    /// `STR`) without heap allocation.
    #[inline]
    pub fn str_bytes<'a>(&'a self, val: VmVal, small_buf: &'a mut [u8; 5]) -> Option<&'a [u8]> {
        match val.bits() & VmVal::TAG_MASK {
            VmVal::TAG_INTERNED => Some(val.intern_id().resolve().as_bytes()),
            VmVal::TAG_SMALLSTR => {
                let (buf, len) = val.small_str_bytes();
                *small_buf = buf;
                Some(&small_buf[..len])
            }
            VmVal::TAG_STR => self.as_php_string(val).map(PhpString::as_bytes),
            _ => None,
        }
    }

    /// `left === right` without dereferencing cells or descending into two
    /// different arrays; `None` for those and for an unset register. The
    /// counterpart of [`phera_value::try_identical_leaf`].
    #[inline(never)]
    pub fn identical_leaf(&self, left: VmVal, right: VmVal) -> Option<bool> {
        if left.is_undef() || right.is_undef() || left.is_ref_handle() || right.is_ref_handle() {
            return None;
        }
        if let (Some(left), Some(right)) = (self.as_int(left), self.as_int(right)) {
            return Some(left == right);
        }
        if left.is_float() || right.is_float() {
            return Some(
                left.is_float()
                    && right.is_float()
                    && left.f64_unchecked() == right.f64_unchecked(),
            );
        }
        if left.bits() == right.bits() {
            return Some(true);
        }
        let (mut left_buf, mut right_buf) = ([0; 5], [0; 5]);
        if let (Some(left), Some(right)) = (
            self.str_bytes(left, &mut left_buf),
            self.str_bytes(right, &mut right_buf),
        ) {
            return Some(left == right);
        }
        // One object, array or resource can sit behind several handles.
        if let (Some(left), Some(right)) = (self.as_object(left), self.as_object(right)) {
            return Some(Rc::ptr_eq(left, right));
        }
        if left.is_any_array() && right.is_any_array() {
            return match (self.as_array_rc(left), self.as_array_rc(right)) {
                (Some(left), Some(right)) if Rc::ptr_eq(left, right) => Some(true),
                _ => None,
            };
        }
        if let (Some(left), Some(right)) = (self.as_resource(left), self.as_resource(right)) {
            return Some(Rc::ptr_eq(left, right));
        }
        Some(false)
    }

    /// Gives `*val` a handle of its own when others own its handle too. The
    /// cell of the new handle shares what the old one holds, so a writer
    /// still separates from it (`Rc::make_mut`) only when it writes.
    #[cold]
    #[inline(never)]
    fn separate(&mut self, val: &mut VmVal) {
        let shared = crate::fast::duplicate(self.cell(*val));
        // Not the last owner, so this frees nothing.
        self.rc[val.handle() as usize] -= 1;
        *val = val.with_handle(self.alloc(shared));
    }

    /// Prepares `*val` for mutation through `&mut Rc<PhpArray>` with exact COW
    /// semantics. If the handle is shared, it separates by O(1) `Rc::clone`
    /// (preserving inner `Rc::strong_count` so `Rc::make_mut` performs COW only
    /// when a write actually occurs). Caller must update `rc_bits` if `*val`
    /// transitions from `EMPTY_ARR` to `TAG_ARR`, and must write `*val` back
    /// in any case: it may name another handle now.
    #[inline(never)]
    pub fn make_array_rc_mut(&mut self, val: &mut VmVal) -> Option<&mut Rc<PhpArray>> {
        if val.is_arr_handle() {
            if self.refcount(*val) != 1 {
                self.separate(val);
            }
        } else if val.is_empty_arr() {
            let empty = self.empty_array.clone();
            *val = VmVal::arr_handle(self.alloc(Value::Array(empty)));
        } else {
            return None;
        }
        match &mut self.cells[val.handle() as usize] {
            Value::Array(array) => Some(array),
            _ => wrong_cell(),
        }
    }

    /// Prepares `*val` for in-place array mutation with exact PHP COW semantics
    /// (both the handle's count and inner `Rc::strong_count`).
    ///
    /// NOTE: If `*val` transitions from `EMPTY_ARR` to `TAG_ARR`, the caller
    /// MUST update `rc_bits` for the owning slot, and it must write `*val`
    /// back in any case!
    #[inline]
    pub fn make_array_mut(&mut self, val: &mut VmVal) -> Option<&mut PhpArray> {
        self.make_array_rc_mut(val).map(Rc::make_mut)
    }

    /// Prepares `*val` for in-place `PhpString` mutation with exact PHP COW
    /// semantics. Caller must update `rc_bits` if `*val` becomes `TAG_STR`,
    /// and must write `*val` back in any case.
    #[inline(never)]
    pub fn make_string_mut(&mut self, val: &mut VmVal) -> Option<&mut PhpString> {
        match val.bits() & VmVal::TAG_MASK {
            VmVal::TAG_STR => {
                if self.refcount(*val) != 1 {
                    self.separate(val);
                }
            }
            VmVal::TAG_INTERNED | VmVal::TAG_SMALLSTR => {
                let mut small = [0; 5];
                let string = PhpString::from(self.str_bytes(*val, &mut small)?);
                *val = VmVal::str_handle(self.alloc(Value::String(string)));
            }
            _ => return None,
        }
        match &mut self.cells[val.handle() as usize] {
            Value::String(string) => Some(string),
            _ => wrong_cell(),
        }
    }

    /// Exact PHP truthiness without constructing a temporary `Value`.
    #[inline(always)]
    pub fn is_truthy(&self, val: VmVal) -> bool {
        if let Some(boolean) = val.as_bool() {
            return boolean;
        }
        self.converted_truth(val)
    }

    #[inline(never)]
    fn converted_truth(&self, val: VmVal) -> bool {
        if val.is_rc() {
            return phera_value::to_bool(self.cell(val));
        }
        if val.is_float() {
            return val.f64_unchecked() != 0.0;
        }
        match val.bits() & VmVal::TAG_MASK {
            VmVal::TAG_INT48 => (val.bits() & VmVal::PAYLOAD_MASK) != 0,
            VmVal::TAG_INTERNED => val.intern_id().resolve().is_truthy(),
            VmVal::TAG_SMALLSTR => val.small_str_is_truthy(),
            _ => val == VmVal::TRUE,
        }
    }

    /// Exact PHP `TypeMask` for a non-reference `VmVal`, matching `crate::types::own_type`.
    #[inline]
    pub fn own_type(&self, val: VmVal) -> TypeMask {
        if val.is_float() {
            return TypeMask::FLOAT;
        }
        match val.bits() & VmVal::TAG_MASK {
            VmVal::TAG_INT48 => TypeMask::INT,
            VmVal::TAG_INTERNED | VmVal::TAG_SMALLSTR | VmVal::TAG_STR => TypeMask::STRING,
            VmVal::TAG_ARR => TypeMask::ARRAY,
            VmVal::TAG_OBJ => TypeMask::OBJECT,
            _ => match val {
                VmVal::NULL => TypeMask::NULL,
                VmVal::FALSE => TypeMask::FALSE,
                VmVal::TRUE => TypeMask::TRUE,
                VmVal::EMPTY_ARR => TypeMask::ARRAY,
                _ if val.is_boxed_int_handle() => TypeMask::INT,
                _ => TypeMask::default(),
            },
        }
    }

    /// Forks a single `VmVal` into `dst_heap` for `Phera\snapshot()`.
    pub fn fork_val(
        &self,
        val: VmVal,
        dst_heap: &mut VmHeap,
        fork: &mut phera_value::Fork<'_>,
    ) -> VmVal {
        if !val.is_rc() {
            return val;
        }
        let value = self.to_value_defined(val);
        let forked = fork.value(&value);
        dst_heap.from_value(forked)
    }
}

#[cfg(test)]
mod tests {
    use std::rc::Rc;

    use super::VmHeap;
    use crate::vm_val::VmVal;
    use phera_value::{PhpArray, PhpString, Value};

    #[test]
    fn boxed_int_and_rc_teardown_leave_zero_leaks() {
        let mut heap = VmHeap::new();
        let big = i64::MAX;
        let v = heap.alloc_int(big);
        assert!(v.is_boxed_int_handle());
        assert!(v.is_rc());
        assert_eq!(heap.as_int(v), Some(big));
        assert_eq!(heap.live_count(), 1);

        heap.inc_ref(v);
        assert_eq!(heap.refcount(v), 2);
        heap.dec_ref(v);
        assert_eq!(heap.live_count(), 1);
        heap.dec_ref(v);
        assert_eq!(heap.live_count(), 0);
    }

    #[test]
    fn array_cow_respects_slab_rc() {
        let mut heap = VmHeap::new();
        let mut a = VmVal::EMPTY_ARR;
        let arr = heap.make_array_mut(&mut a).unwrap();
        arr.push(Value::Int(1)).unwrap();
        assert!(a.is_arr_handle());

        let b = a;
        heap.inc_ref(b);
        assert_eq!(heap.refcount(a), 2);

        // Mutating `a` must separate from `b` even though inner Rc::strong_count == 1.
        let arr_a = heap.make_array_mut(&mut a).unwrap();
        arr_a.push(Value::Int(2)).unwrap();
        assert_ne!(a.handle(), b.handle());
        assert_eq!(heap.as_array(a).unwrap().len(), 2);
        assert_eq!(heap.as_array(b).unwrap().len(), 1);

        heap.dec_ref(a);
        heap.dec_ref(b);
        assert_eq!(heap.live_count(), 0);
    }

    #[test]
    fn string_cow_and_smallstr_round_trip() {
        let mut heap = VmHeap::new();
        let mut s = heap.alloc_str(PhpString::from("abcdef"));
        assert!(s.is_str_handle());
        let s2 = s;
        heap.inc_ref(s2);

        heap.make_string_mut(&mut s).unwrap().push_bytes(b"!");
        let mut buf = [0u8; 5];
        assert_eq!(heap.str_bytes(s, &mut buf), Some(b"abcdef!".as_slice()));
        assert_eq!(heap.str_bytes(s2, &mut buf), Some(b"abcdef".as_slice()));

        heap.dec_ref(s);
        heap.dec_ref(s2);
        assert_eq!(heap.live_count(), 0);
    }

    #[test]
    fn take_value_moves_without_cloning_unique_rc() {
        let mut heap = VmHeap::new();
        let arr = Rc::new(PhpArray::from_values([Value::Int(9)], 1));
        let ptr = Rc::as_ptr(&arr);
        let v = heap.alloc_arr(arr);
        assert_eq!(heap.live_count(), 1);
        let out = heap.take_value(v).unwrap();
        assert_eq!(heap.live_count(), 0);
        match out {
            Value::Array(rc) => assert_eq!(Rc::as_ptr(&rc), ptr),
            _ => panic!("expected array"),
        }
    }
}
