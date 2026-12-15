//! Request-local disjoint typed slabs (`VmHeap`) backing `VmVal(u64)`.
//!
//! Structure-of-Arrays (`rc: Vec<u32>`, `data: Vec<Option<T>>`, `free: Vec<u32>`)
//! keeps hot refcounts packed 16 per 64-byte cache line and allows Rust's borrow
//! checker to borrow registers, strings, arrays, objects, and refs simultaneously
//! in 100% safe Rust.

use std::cell::RefCell;
use std::rc::Rc;

use phera_bytecode::TypeMask;
use phera_value::{Destruction, InternedStr, Object, PhpArray, PhpString, Resource, Value};

use crate::vm_val::VmVal;

/// Structure-of-Arrays slab with hot `rc: Vec<u32>` separated from cold payloads
/// and an O(1) LIFO free-list for zero-allocator-traffic handle reuse.
pub struct TypedSlab<T> {
    pub rc: Vec<u32>,
    pub data: Vec<Option<T>>,
    pub free: Vec<u32>,
}

impl<T> Default for TypedSlab<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T> TypedSlab<T> {
    #[inline]
    pub fn new() -> Self {
        Self {
            rc: Vec::new(),
            data: Vec::new(),
            free: Vec::new(),
        }
    }

    #[inline(always)]
    pub fn alloc(&mut self, value: T) -> u32 {
        if let Some(idx) = self.free.pop() {
            let i = idx as usize;
            self.rc[i] = 1;
            self.data[i] = Some(value);
            idx
        } else {
            self.alloc_grow(value)
        }
    }

    #[cold]
    #[inline(never)]
    fn alloc_grow(&mut self, value: T) -> u32 {
        let idx = self.data.len() as u32;
        self.rc.push(1);
        self.data.push(Some(value));
        idx
    }

    #[inline(always)]
    pub fn inc_ref(&mut self, idx: u32) {
        self.rc[idx as usize] += 1;
    }

    /// Decrements the handle's refcount, freeing and recycling the slot when it
    /// hits zero. Returns `true` if the slot was freed.
    #[inline(always)]
    pub fn dec_ref(&mut self, idx: u32) -> bool {
        let i = idx as usize;
        let next = self.rc[i] - 1;
        self.rc[i] = next;
        if next == 0 {
            self.free_slot(idx);
            true
        } else {
            false
        }
    }

    #[cold]
    #[inline(never)]
    fn free_slot(&mut self, idx: u32) {
        let i = idx as usize;
        let dropped = self.data[i].take();
        self.free.push(idx);
        drop(dropped);
    }

    #[inline(always)]
    pub fn get(&self, idx: u32) -> &T {
        self.data[idx as usize]
            .as_ref()
            .expect("live VmHeap slab slot")
    }

    #[inline(always)]
    pub fn get_mut(&mut self, idx: u32) -> &mut T {
        self.data[idx as usize]
            .as_mut()
            .expect("live VmHeap slab slot")
    }

    #[inline(always)]
    pub fn refcount(&self, idx: u32) -> u32 {
        self.rc[idx as usize]
    }

    /// Consumes one handle reference: moves `T` directly out of the slab with
    /// zero cloning when `rc == 1`, or clones `T` and decrements `rc` otherwise.
    #[inline(always)]
    pub fn take_or_clone(&mut self, idx: u32) -> T
    where
        T: Clone,
    {
        let i = idx as usize;
        let next = self.rc[i] - 1;
        self.rc[i] = next;
        if next == 0 {
            self.free.push(idx);
            self.data[i].take().expect("live VmHeap slab slot")
        } else {
            self.data[i]
                .as_ref()
                .expect("live VmHeap slab slot")
                .clone()
        }
    }

    /// Number of currently live handles in this slab.
    #[inline]
    pub fn live_count(&self) -> usize {
        self.data.len() - self.free.len()
    }

    #[cfg(debug_assertions)]
    pub fn heap_bytes(&self) -> usize {
        self.rc.capacity() * std::mem::size_of::<u32>()
            + self.data.capacity() * std::mem::size_of::<Option<T>>()
            + self.free.capacity() * std::mem::size_of::<u32>()
    }
}

/// Request-local disjoint slabs backing all refcounted `VmVal` handles.
pub struct VmHeap {
    pub strings: TypedSlab<PhpString>,
    pub arrays: TypedSlab<Rc<PhpArray>>,
    pub objects: TypedSlab<Rc<Object>>,
    pub refs: TypedSlab<Rc<RefCell<Value>>>,
    pub res: TypedSlab<Rc<Resource>>,
    pub boxed_i: TypedSlab<i64>,
    /// Shared pristine empty array (`VmVal::EMPTY_ARR`) for zero-cost borrows.
    empty_array: Rc<PhpArray>,
}

impl Default for VmHeap {
    fn default() -> Self {
        Self::new()
    }
}

// `from_*` move a value into this heap, so they need it mutably.
#[allow(clippy::wrong_self_convention)]
impl VmHeap {
    pub fn new() -> Self {
        Self {
            strings: TypedSlab::new(),
            arrays: TypedSlab::new(),
            objects: TypedSlab::new(),
            refs: TypedSlab::new(),
            res: TypedSlab::new(),
            boxed_i: TypedSlab::new(),
            empty_array: PhpArray::empty_rc(),
        }
    }

    /// Total live RC handles across all slabs (must be `0` after request teardown).
    #[inline]
    pub fn live_count(&self) -> usize {
        self.strings.live_count()
            + self.arrays.live_count()
            + self.objects.live_count()
            + self.refs.live_count()
            + self.res.live_count()
            + self.boxed_i.live_count()
    }

    #[cfg(debug_assertions)]
    pub fn heap_bytes(&self) -> usize {
        self.strings.heap_bytes()
            + self.arrays.heap_bytes()
            + self.objects.heap_bytes()
            + self.refs.heap_bytes()
            + self.res.heap_bytes()
            + self.boxed_i.heap_bytes()
    }

    // -------------------------------------------------------------------------
    // Allocation helpers
    // -------------------------------------------------------------------------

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
        VmVal::boxed_int_handle(self.boxed_i.alloc(value))
    }

    #[inline(always)]
    pub fn alloc_str(&mut self, value: PhpString) -> VmVal {
        if let Some(small) = VmVal::from_small_str(value.as_bytes()) {
            return small;
        }
        VmVal::str_handle(self.strings.alloc(value))
    }

    #[inline(always)]
    pub fn from_bytes(&mut self, bytes: &[u8]) -> VmVal {
        match bytes {
            [] => VmVal::from_interned(InternedStr::empty()),
            [b] => VmVal::from_interned(InternedStr::byte(*b)),
            _ => match VmVal::from_small_str(bytes) {
                Some(small) => small,
                None => VmVal::str_handle(self.strings.alloc(PhpString::from(bytes))),
            },
        }
    }

    #[inline(always)]
    pub fn from_vec(&mut self, bytes: Vec<u8>) -> VmVal {
        match bytes.as_slice() {
            [] => VmVal::from_interned(InternedStr::empty()),
            [b] => VmVal::from_interned(InternedStr::byte(*b)),
            slice => match VmVal::from_small_str(slice) {
                Some(small) => small,
                None => VmVal::str_handle(self.strings.alloc(PhpString::from(bytes))),
            },
        }
    }

    #[inline(always)]
    pub fn alloc_arr(&mut self, value: Rc<PhpArray>) -> VmVal {
        if value.is_shared_empty() {
            VmVal::EMPTY_ARR
        } else {
            VmVal::arr_handle(self.arrays.alloc(value))
        }
    }

    #[inline(always)]
    pub fn alloc_array(&mut self, value: Rc<PhpArray>) -> VmVal {
        self.alloc_arr(value)
    }

    #[inline(always)]
    pub fn alloc_obj(&mut self, value: Rc<Object>) -> VmVal {
        let has_dtor = value.destruction() == Destruction::Due;
        VmVal::obj_handle(self.objects.alloc(value), has_dtor)
    }

    #[inline(always)]
    pub fn alloc_ref(&mut self, value: Rc<RefCell<Value>>) -> VmVal {
        VmVal::ref_handle(self.refs.alloc(value))
    }

    #[inline(always)]
    pub fn alloc_res(&mut self, value: Rc<Resource>) -> VmVal {
        VmVal::res_handle(self.res.alloc(value))
    }

    // -------------------------------------------------------------------------
    // Reference counting
    // -------------------------------------------------------------------------

    #[inline(always)]
    pub fn inc_ref(&mut self, val: VmVal) {
        if val.is_rc() {
            self.inc_ref_rc(val);
        }
    }

    #[inline]
    pub fn inc_ref_rc(&mut self, val: VmVal) {
        let handle = val.handle();
        match val.bits() & VmVal::TAG_MASK {
            VmVal::TAG_STR => self.strings.inc_ref(handle),
            VmVal::TAG_ARR => self.arrays.inc_ref(handle),
            VmVal::TAG_OBJ => self.objects.inc_ref(handle),
            _ => match val.bits() & VmVal::SUB_MASK {
                VmVal::TAG_REF => self.refs.inc_ref(handle),
                VmVal::TAG_RES => self.res.inc_ref(handle),
                VmVal::TAG_BOXED_INT => self.boxed_i.inc_ref(handle),
                _ => unreachable!("invalid VmVal RC tag"),
            },
        }
    }

    /// Decrements `val`'s refcount if it is refcounted.
    /// Returns `true` if a potentially destructor-bearing handle (`ARR`, `OBJ`,
    /// `REF`, `RES`) reached `rc == 0` and was dropped.
    #[inline(always)]
    pub fn dec_ref(&mut self, val: VmVal) -> bool {
        if val.is_rc() {
            self.dec_ref_rc(val)
        } else {
            false
        }
    }

    #[inline]
    pub fn dec_ref_rc(&mut self, val: VmVal) -> bool {
        let handle = val.handle();
        match val.bits() & VmVal::TAG_MASK {
            VmVal::TAG_STR => {
                self.strings.dec_ref(handle);
                false
            }
            VmVal::TAG_ARR => self.arrays.dec_ref(handle),
            VmVal::TAG_OBJ => self.objects.dec_ref(handle),
            _ => match val.bits() & VmVal::SUB_MASK {
                VmVal::TAG_REF => self.refs.dec_ref(handle),
                VmVal::TAG_RES => self.res.dec_ref(handle),
                VmVal::TAG_BOXED_INT => {
                    self.boxed_i.dec_ref(handle);
                    false
                }
                _ => unreachable!("invalid VmVal RC tag"),
            },
        }
    }

    /// Whether dropping this `VmVal` would drop the last owner of an array,
    /// object, resource, or reference (matching `fast::frees_on_drop`).
    #[inline]
    pub fn would_free_on_drop(&self, val: VmVal) -> bool {
        if !val.may_queue_destructor() {
            return false;
        }
        let handle = val.handle();
        match val.bits() & VmVal::TAG_MASK {
            VmVal::TAG_ARR => {
                self.arrays.refcount(handle) == 1 && Rc::strong_count(self.arrays.get(handle)) == 1
            }
            VmVal::TAG_OBJ => {
                self.objects.refcount(handle) == 1
                    && Rc::strong_count(self.objects.get(handle)) == 1
            }
            _ => match val.bits() & VmVal::SUB_MASK {
                VmVal::TAG_REF => {
                    self.refs.refcount(handle) == 1 && Rc::strong_count(self.refs.get(handle)) == 1
                }
                VmVal::TAG_RES => {
                    self.res.refcount(handle) == 1 && Rc::strong_count(self.res.get(handle)) == 1
                }
                _ => false,
            },
        }
    }

    // -------------------------------------------------------------------------
    // Value boundary adapters (Phase 1 bridge to phera_value::Value)
    // -------------------------------------------------------------------------

    #[inline(always)]
    pub fn from_value(&mut self, value: Value) -> VmVal {
        match value {
            Value::Null => VmVal::NULL,
            Value::Bool(b) => VmVal::from_bool(b),
            Value::Int(i) => self.alloc_int(i),
            Value::Float(f) => VmVal::from_f64(f),
            Value::InternedStr(s) => VmVal::from_interned(s),
            Value::String(s) => self.alloc_str(s),
            Value::Array(a) => self.alloc_arr(a),
            Value::Object(o) => self.alloc_obj(o),
            Value::Resource(r) => self.alloc_res(r),
            Value::Reference(r) => self.alloc_ref(r),
        }
    }

    #[inline(always)]
    pub fn from_value_ref(&mut self, value: &Value) -> VmVal {
        match value {
            Value::Null => VmVal::NULL,
            Value::Bool(b) => VmVal::from_bool(*b),
            Value::Int(i) => self.alloc_int(*i),
            Value::Float(f) => VmVal::from_f64(*f),
            Value::InternedStr(s) => VmVal::from_interned(s),
            Value::String(s) => {
                if let Some(small) = VmVal::from_small_str(s.as_bytes()) {
                    small
                } else {
                    VmVal::str_handle(self.strings.alloc(s.clone()))
                }
            }
            Value::Array(a) => {
                if a.is_shared_empty() {
                    VmVal::EMPTY_ARR
                } else {
                    VmVal::arr_handle(self.arrays.alloc(a.clone()))
                }
            }
            Value::Object(o) => self.alloc_obj(o.clone()),
            Value::Resource(r) => self.alloc_res(r.clone()),
            Value::Reference(r) => self.alloc_ref(r.clone()),
        }
    }

    /// Converts a `VmVal` into an owned `Value` without consuming `val`'s RC.
    /// Returns `None` for `VmVal::UNDEF`.
    #[inline(always)]
    pub fn to_value(&self, val: VmVal) -> Option<Value> {
        if val.is_undef() {
            return None;
        }
        Some(self.to_value_defined(val))
    }

    #[inline(always)]
    pub fn to_value_defined(&self, val: VmVal) -> Value {
        if val.is_float() {
            return Value::Float(val.f64_unchecked());
        }
        match val.bits() & VmVal::TAG_MASK {
            VmVal::TAG_BASE => match val.bits() {
                x if x == VmVal::NULL.bits() => Value::Null,
                x if x == VmVal::FALSE.bits() => Value::Bool(false),
                x if x == VmVal::TRUE.bits() => Value::Bool(true),
                x if x == VmVal::EMPTY_ARR.bits() => Value::Array(self.empty_array.clone()),
                _ => Value::Null,
            },
            VmVal::TAG_INT48 => Value::Int(((val.bits() as i64) << 16) >> 16),
            VmVal::TAG_INTERNED => Value::InternedStr(val.intern_id().resolve()),
            VmVal::TAG_SMALLSTR => {
                let (buf, len) = val.small_str_bytes();
                Value::String(PhpString::from(&buf[..len]))
            }
            VmVal::TAG_STR => Value::String(self.strings.get(val.handle()).clone()),
            VmVal::TAG_ARR => Value::Array(self.arrays.get(val.handle()).clone()),
            VmVal::TAG_OBJ => Value::Object(self.objects.get(val.handle()).clone()),
            _ => match val.bits() & VmVal::SUB_MASK {
                VmVal::TAG_REF => Value::Reference(self.refs.get(val.handle()).clone()),
                VmVal::TAG_RES => Value::Resource(self.res.get(val.handle()).clone()),
                VmVal::TAG_BOXED_INT => Value::Int(*self.boxed_i.get(val.handle())),
                _ => Value::Null,
            },
        }
    }

    /// Converts a `VmVal` into an owned `Value`, following any PHP reference.
    #[inline(always)]
    pub fn to_value_deref(&self, val: VmVal) -> Option<Value> {
        if val.is_undef() {
            return None;
        }
        if val.is_ref_handle() {
            Some(self.refs.get(val.handle()).borrow().clone())
        } else {
            Some(self.to_value_defined(val))
        }
    }

    /// Consumes one RC reference of `val` and returns the owned `Value` (moving
    /// out of the slab with zero `Rc::clone` when `rc == 1`).
    #[inline(always)]
    pub fn take_value(&mut self, val: VmVal) -> Option<Value> {
        if val.is_undef() {
            return None;
        }
        if !val.is_rc() {
            return Some(self.to_value_defined(val));
        }
        let handle = val.handle();
        Some(match val.bits() & VmVal::TAG_MASK {
            VmVal::TAG_STR => Value::String(self.strings.take_or_clone(handle)),
            VmVal::TAG_ARR => Value::Array(self.arrays.take_or_clone(handle)),
            VmVal::TAG_OBJ => Value::Object(self.objects.take_or_clone(handle)),
            _ => match val.bits() & VmVal::SUB_MASK {
                VmVal::TAG_REF => Value::Reference(self.refs.take_or_clone(handle)),
                VmVal::TAG_RES => Value::Resource(self.res.take_or_clone(handle)),
                VmVal::TAG_BOXED_INT => {
                    let i = *self.boxed_i.get(handle);
                    self.boxed_i.dec_ref(handle);
                    Value::Int(i)
                }
                _ => unreachable!("invalid VmVal RC tag"),
            },
        })
    }

    /// Dereferences `val` into a fresh owned `VmVal` (incrementing RC for
    /// non-ref RC values, or cloning the target of a `REF` into a new handle).
    #[inline(always)]
    pub fn duplicate_deref(&mut self, val: VmVal) -> VmVal {
        if !val.is_rc() {
            return val;
        }
        if val.is_ref_handle() {
            let inner = self.refs.get(val.handle()).borrow().clone();
            self.from_value(inner)
        } else {
            self.inc_ref_rc(val);
            val
        }
    }

    // -------------------------------------------------------------------------
    // Direct zero-copy inspection helpers
    // -------------------------------------------------------------------------

    #[inline(always)]
    pub fn as_int(&self, val: VmVal) -> Option<i64> {
        if let Some(i) = val.as_i48() {
            Some(i)
        } else if val.is_boxed_int_handle() {
            Some(*self.boxed_i.get(val.handle()))
        } else {
            None
        }
    }

    #[inline(always)]
    pub fn as_array(&self, val: VmVal) -> Option<&PhpArray> {
        if val.is_arr_handle() {
            Some(self.arrays.get(val.handle()))
        } else if val.is_empty_arr() {
            Some(&self.empty_array)
        } else {
            None
        }
    }

    #[inline(always)]
    pub fn as_array_rc(&self, val: VmVal) -> Option<&Rc<PhpArray>> {
        if val.is_arr_handle() {
            Some(self.arrays.get(val.handle()))
        } else if val.is_empty_arr() {
            Some(&self.empty_array)
        } else {
            None
        }
    }

    #[inline(always)]
    pub fn as_object(&self, val: VmVal) -> Option<&Rc<Object>> {
        if val.is_obj_handle() {
            Some(self.objects.get(val.handle()))
        } else {
            None
        }
    }

    #[inline(always)]
    pub fn as_ref_cell(&self, val: VmVal) -> Option<&Rc<RefCell<Value>>> {
        if val.is_ref_handle() {
            Some(self.refs.get(val.handle()))
        } else {
            None
        }
    }

    #[inline(always)]
    pub fn as_resource(&self, val: VmVal) -> Option<&Rc<Resource>> {
        if val.is_res_handle() {
            Some(self.res.get(val.handle()))
        } else {
            None
        }
    }

    #[inline(always)]
    pub fn as_php_string(&self, val: VmVal) -> Option<&PhpString> {
        if val.is_str_handle() {
            Some(self.strings.get(val.handle()))
        } else {
            None
        }
    }

    /// Borrows the byte slice of any string `VmVal` (`INTERNED`, `SMALLSTR`, or
    /// `STR`) without heap allocation.
    #[inline(always)]
    pub fn str_bytes<'a>(&'a self, val: VmVal, small_buf: &'a mut [u8; 5]) -> Option<&'a [u8]> {
        match val.bits() & VmVal::TAG_MASK {
            VmVal::TAG_INTERNED => Some(val.intern_id().resolve().as_bytes()),
            VmVal::TAG_SMALLSTR => {
                let (buf, len) = val.small_str_bytes();
                *small_buf = buf;
                Some(&small_buf[..len])
            }
            VmVal::TAG_STR => Some(self.strings.get(val.handle()).as_bytes()),
            _ => None,
        }
    }

    /// `left === right` without dereferencing cells or descending into two
    /// different arrays; `None` for those and for an unset register. The
    /// counterpart of [`phera_value::try_identical_leaf`].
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
        if left.is_res_handle() && right.is_res_handle() {
            return Some(Rc::ptr_eq(
                self.res.get(left.handle()),
                self.res.get(right.handle()),
            ));
        }
        Some(false)
    }

    /// Prepares `*val` for mutation through `&mut Rc<PhpArray>` with exact COW
    /// semantics. If slab `rc > 1`, separates the slab slot by O(1) `Rc::clone`
    /// (preserving inner `Rc::strong_count` so `Rc::make_mut` performs COW only
    /// when a write actually occurs). Caller must update `rc_bits` if `*val`
    /// transitions from `EMPTY_ARR` to `TAG_ARR`.
    #[inline(always)]
    pub fn make_array_rc_mut(&mut self, val: &mut VmVal) -> Option<&mut Rc<PhpArray>> {
        if val.is_arr_handle() {
            let h = val.handle();
            if self.arrays.refcount(h) == 1 {
                Some(self.arrays.get_mut(h))
            } else {
                let rc = self.arrays.get(h).clone();
                let h2 = self.arrays.alloc(rc);
                self.arrays.dec_ref(h);
                *val = VmVal::arr_handle(h2);
                Some(self.arrays.get_mut(h2))
            }
        } else if val.is_empty_arr() {
            let h = self.arrays.alloc(self.empty_array.clone());
            *val = VmVal::arr_handle(h);
            Some(self.arrays.get_mut(h))
        } else {
            None
        }
    }

    /// Prepares `*val` for in-place array mutation with exact PHP COW semantics
    /// (both slab `rc` and inner `Rc::strong_count`).
    ///
    /// NOTE: If `*val` transitions from `EMPTY_ARR` to `TAG_ARR`, the caller
    /// MUST update `rc_bits` for the owning slot!
    #[inline(always)]
    pub fn make_array_mut(&mut self, val: &mut VmVal) -> Option<&mut PhpArray> {
        if val.is_arr_handle() {
            let h = val.handle();
            if self.arrays.refcount(h) == 1 {
                Some(Rc::make_mut(self.arrays.get_mut(h)))
            } else {
                let cloned = (**self.arrays.get(h)).clone();
                let h2 = self.arrays.alloc(Rc::new(cloned));
                self.arrays.dec_ref(h);
                *val = VmVal::arr_handle(h2);
                Some(Rc::make_mut(self.arrays.get_mut(h2)))
            }
        } else if val.is_empty_arr() {
            let h = self.arrays.alloc(Rc::new(PhpArray::new()));
            *val = VmVal::arr_handle(h);
            Some(Rc::make_mut(self.arrays.get_mut(h)))
        } else {
            None
        }
    }

    /// Prepares `*val` for in-place `PhpString` mutation with exact PHP COW
    /// semantics. Caller must update `rc_bits` if `*val` becomes `TAG_STR`.
    #[inline(always)]
    pub fn make_string_mut(&mut self, val: &mut VmVal) -> Option<&mut PhpString> {
        match val.bits() & VmVal::TAG_MASK {
            VmVal::TAG_STR => {
                let h = val.handle();
                if self.strings.refcount(h) == 1 {
                    Some(self.strings.get_mut(h))
                } else {
                    let cloned = self.strings.get(h).clone();
                    let h2 = self.strings.alloc(cloned);
                    self.strings.dec_ref(h);
                    *val = VmVal::str_handle(h2);
                    Some(self.strings.get_mut(h2))
                }
            }
            VmVal::TAG_INTERNED => {
                let s = PhpString::from(val.intern_id().resolve().as_bytes());
                let h = self.strings.alloc(s);
                *val = VmVal::str_handle(h);
                Some(self.strings.get_mut(h))
            }
            VmVal::TAG_SMALLSTR => {
                let (buf, len) = val.small_str_bytes();
                let s = PhpString::from(&buf[..len]);
                let h = self.strings.alloc(s);
                *val = VmVal::str_handle(h);
                Some(self.strings.get_mut(h))
            }
            _ => None,
        }
    }

    /// Exact PHP truthiness without constructing a temporary `Value`.
    #[inline(always)]
    pub fn is_truthy(&self, val: VmVal) -> bool {
        if val.is_float() {
            return val.f64_unchecked() != 0.0;
        }
        match val.bits() & VmVal::TAG_MASK {
            VmVal::TAG_BASE => val.bits() == VmVal::TRUE.bits(),
            VmVal::TAG_INT48 => (val.bits() & VmVal::PAYLOAD_MASK) != 0,
            VmVal::TAG_INTERNED => val.intern_id().resolve().is_truthy(),
            VmVal::TAG_SMALLSTR => val.small_str_is_truthy(),
            VmVal::TAG_STR => {
                let b = self.strings.get(val.handle()).as_bytes();
                !(b.is_empty() || b == b"0")
            }
            VmVal::TAG_ARR => !self.arrays.get(val.handle()).is_empty(),
            VmVal::TAG_OBJ => {
                phera_value::to_bool(&Value::Object(self.objects.get(val.handle()).clone()))
            }
            _ => match val.bits() & VmVal::SUB_MASK {
                VmVal::TAG_REF => phera_value::to_bool(&self.refs.get(val.handle()).borrow()),
                VmVal::TAG_RES => true,
                VmVal::TAG_BOXED_INT => *self.boxed_i.get(val.handle()) != 0,
                _ => false,
            },
        }
    }

    /// Exact PHP `TypeMask` for a non-reference `VmVal`, matching `crate::types::own_type`.
    #[inline(always)]
    pub fn own_type(&self, val: VmVal) -> TypeMask {
        if val.is_float() {
            return TypeMask::FLOAT;
        }
        match val.bits() & VmVal::TAG_MASK {
            VmVal::TAG_BASE => match val.bits() {
                x if x == VmVal::NULL.bits() => TypeMask::NULL,
                x if x == VmVal::FALSE.bits() => TypeMask::FALSE,
                x if x == VmVal::TRUE.bits() => TypeMask::TRUE,
                x if x == VmVal::EMPTY_ARR.bits() => TypeMask::ARRAY,
                _ => TypeMask::default(),
            },
            VmVal::TAG_INT48 => TypeMask::INT,
            VmVal::TAG_INTERNED | VmVal::TAG_SMALLSTR | VmVal::TAG_STR => TypeMask::STRING,
            VmVal::TAG_ARR => TypeMask::ARRAY,
            VmVal::TAG_OBJ => TypeMask::OBJECT,
            _ => match val.bits() & VmVal::SUB_MASK {
                VmVal::TAG_BOXED_INT => TypeMask::INT,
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
        assert_eq!(heap.boxed_i.refcount(v.handle()), 2);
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
        assert_eq!(heap.arrays.refcount(a.handle()), 2);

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
