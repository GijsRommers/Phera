//! Register windows (`Vec<VmVal>` + `rc_bits` bitset + request-local `VmHeap`)
//! and write-through PHP reference assignment.

use std::cell::RefCell;
use std::rc::Rc;

use phera_bytecode::Reg;
use phera_extension_api::NativeError;
use phera_value::{Object, PhpArray, Value};

use crate::Vm;
use crate::vm_heap::VmHeap;
use crate::vm_val::VmVal;

impl Vm {
    /// An undefined CV supplies null. The warning handler can still change
    /// the other operand before the operation uses it.
    pub(crate) async fn warn_missing_operand(
        &mut self,
        register: Reg,
    ) -> Result<bool, NativeError> {
        if self
            .current()
            .is_some_and(|frame| frame.val_at(&self.registers, register).is_defined())
        {
            return Ok(false);
        }
        self.read_local(register);
        self.drain_error_handlers().await?;
        Ok(true)
    }

    /// The value of a local variable, or `None` when it was never assigned.
    /// A PHP reference is followed to the value it points at.
    pub(crate) fn read_defined_local(&self, register: Reg) -> Option<Value> {
        let frame = self.current()?;
        let val = frame.val_at(&self.registers, register);
        self.registers.heap.to_value_deref(val)
    }

    /// Like `read_defined_local`, but an unassigned variable warns
    /// ("Undefined variable $name") and reads as null, as in PHP.
    pub(crate) fn read_local(&mut self, register: Reg) -> Value {
        if let Some(value) = self.read_defined_local(register) {
            return value;
        }
        if let Some(name) = self
            .current()
            .and_then(|frame| {
                frame
                    .function()
                    .locals
                    .get(register.index())
                    .and_then(|name| frame.unit().names.get(name.index()))
            })
            .cloned()
        {
            self.warn(format!("Undefined variable ${name}"));
        }
        Value::Null
    }

    /// Only replacing a whole subject restarts foreach; array copy-on-write keeps its cursor.
    pub(crate) fn restart_subject_iterators(&mut self, register: Reg) {
        let Some(frame) = self.current() else {
            return;
        };
        if !frame.frame.has_iterators() {
            return;
        }
        let base = frame.base();
        let count = frame.count();
        let subject = self.registers.val_at(base + register.index());
        if subject.is_defined() {
            let iterators = self.call_stack.current_iterators_mut();
            let (slots, heap) = (
                self.registers.window_vals(base, count),
                &self.registers.heap,
            );
            iterators.restart_for_vm(subject, slots, heap);
        }
    }

    /// Assignment updates the shared cell when a local already holds a PHP reference.
    #[inline]
    pub(crate) fn assign_local(&mut self, register: Reg, value: Value) -> Result<(), NativeError> {
        if let Some(reference) = self.current().and_then(|frame| {
            let val = frame.val_at(&self.registers, register);
            self.registers.heap.as_ref_cell(val).cloned()
        }) {
            let value = self.check_reference_assignment(&reference, value)?;
            *reference
                .try_borrow_mut()
                .map_err(|_| internal_error!("borrowed reference"))? = value;
        } else {
            self.set(register, value);
        }
        Ok(())
    }
}

/// The register stack of a request: every frame's registers, one after the
/// other, with the arguments of calls being prepared on top.
///
/// Each register is an 8-byte `Copy` [`VmVal`] (`VmVal::UNDEF` for an
/// uninitialized variable). `rc_bits` maintains 1 bit per slot (`1` iff the
/// slot holds a refcounted `VmVal` in `heap`) so frame return and truncation
/// only touch live refcounted handles via `tzcnt`/`blsr`.
pub(crate) struct Registers {
    pub(crate) slots: Vec<VmVal>,
    pub(crate) rc_bits: Vec<u64>,
    pub(crate) heap: VmHeap,
    top: usize,
}

impl Registers {
    /// The bytes of the register file and slab heap, for a fork's footprint.
    #[cfg(debug_assertions)]
    pub(crate) fn heap_bytes(&self) -> usize {
        self.slots.capacity() * std::mem::size_of::<VmVal>()
            + self.rc_bits.capacity() * std::mem::size_of::<u64>()
            + self.heap.heap_bytes()
    }

    /// Each request owns a single contiguous value stack.
    pub(crate) fn new() -> Self {
        Self {
            slots: Vec::new(),
            rc_bits: Vec::new(),
            heap: VmHeap::new(),
            top: 0,
        }
    }

    /// The first slot that no frame or prepared call uses.
    #[inline(always)]
    pub(crate) fn len(&self) -> usize {
        self.top
    }

    /// Make the slots below `end` part of the stack. They are `UNDEF` already.
    #[inline(always)]
    pub(crate) fn grow_to(&mut self, end: usize) {
        if self.top < end {
            if self.slots.len() < end {
                self.grow_backing(end);
            }
            self.top = end;
        }
    }

    #[cold]
    #[inline(never)]
    fn grow_backing(&mut self, end: usize) {
        let new_len = end + 64;
        self.slots.resize(new_len, VmVal::UNDEF);
        let words = new_len.div_ceil(64);
        if self.rc_bits.len() < words {
            self.rc_bits.resize(words, 0);
        }
    }

    /// Dynamic variables grow before reserved windows; their bases move with the insertion.
    pub(crate) fn insert_undefined(&mut self, index: usize) {
        self.slots.insert(index, VmVal::UNDEF);
        self.top += 1;
        let words = self.slots.len().div_ceil(64);
        if self.rc_bits.len() < words {
            self.rc_bits.resize(words, 0);
        }
        let w_start = index >> 6;
        let bit_start = index & 63;
        let last_w = (self.top - 1) >> 6;
        for w in (w_start + 1..=last_w).rev() {
            let carry = self.rc_bits[w - 1] >> 63;
            self.rc_bits[w] = (self.rc_bits[w] << 1) | carry;
        }
        let low_mask = (1u64 << bit_start) - 1;
        let cur = self.rc_bits[w_start];
        self.rc_bits[w_start] = (cur & low_mask) | ((cur & !low_mask) << 1);
    }

    /// Included dynamic variables extend the current window.
    pub(crate) fn push_undefined(&mut self) {
        self.grow_to(self.top + 1);
    }

    #[inline(always)]
    pub(crate) fn set_rc_bit(&mut self, index: usize, is_rc: bool) {
        set_rc_bit_slice(&mut self.rc_bits, index, is_rc);
    }

    /// Empty every slot from `base` up, releasing RC handles via `rc_bits` in
    /// rising order, then filling with `VmVal::UNDEF`.
    #[inline(always)]
    pub(crate) fn truncate(&mut self, base: usize) {
        let top = self.top;
        if base < top {
            drain_rc_range(&self.slots, &mut self.rc_bits, &mut self.heap, base, top);
            self.slots[base..top].fill(VmVal::UNDEF);
            self.top = base;
        }
    }

    /// Release a checked native argument window in evaluation order.
    #[inline(always)]
    pub(crate) fn clear_arguments(&mut self, base: usize, count: usize) {
        let end = (base + count).min(self.slots.len());
        if base < end {
            drain_rc_range(&self.slots, &mut self.rc_bits, &mut self.heap, base, end);
            self.slots[base..end].fill(VmVal::UNDEF);
        }
    }

    /// A plain positional call has initialized arguments only up to `end`.
    /// Its remaining reservation is already `UNDEF`. Drop the prefix in order.
    #[inline(always)]
    pub(crate) fn release_prepared(&mut self, start: usize, end: usize) {
        debug_assert!(self.slots[end..self.top].iter().all(|v| v.is_undef()));
        self.top = end;
        self.truncate(start);
    }

    /// Empty the registers of a frame that the interpreter loop returns from,
    /// its result already taken: its variables from `base` up in rising order
    /// (via `tzcnt`/`blsr` on `rc_bits`), then what it keeps below `base`
    /// (`$this`, the closure). Preserves exact PHP 8.5 `__destruct()` order!
    #[inline(always)]
    pub(crate) fn release_returned(&mut self, start: usize, base: usize) {
        let top = self.top;
        if start >= top {
            return;
        }
        if base < top {
            drain_rc_range(&self.slots, &mut self.rc_bits, &mut self.heap, base, top);
        }
        if start < base {
            let prefix_end = base.min(top);
            drain_rc_range(
                &self.slots,
                &mut self.rc_bits,
                &mut self.heap,
                start,
                prefix_end,
            );
        }
        self.slots[start..top].fill(VmVal::UNDEF);
        self.top = start;
    }

    /// Empty the registers of a frame that ends, from `start` up. PHP releases
    /// a function's variables first, in rising order, and `$this` / closure
    /// after them.
    #[cold]
    #[inline(never)]
    pub(crate) fn release_frame(&mut self, start: usize, base: usize) {
        self.release_returned(start, base);
    }

    /// Move the active tail into a generator without retaining the stack's capacity.
    pub(crate) fn detach(
        &mut self,
        start: usize,
        registers: &mut Vec<Option<Value>>,
    ) -> Result<(), NativeError> {
        let top = self.top;
        if start > top || top > self.slots.len() {
            return Err(internal_error!("generator register window"));
        }
        registers.reserve(top - start);
        for idx in start..top {
            let v = self.slots[idx];
            self.slots[idx] = VmVal::UNDEF;
            registers.push(self.heap.take_value(v));
        }
        clear_rc_range(&mut self.rc_bits, start, top);
        if registers.capacity() > 2 * registers.len().max(1) {
            registers.shrink_to_fit();
        }
        self.top = start;
        Ok(())
    }

    /// Restore a generator's registers above the caller's prepared calls.
    pub(crate) fn attach(&mut self, slots: &mut Vec<Option<Value>>) {
        let start = self.top;
        let len = slots.len();
        self.grow_to(start + len);
        for (i, value) in slots.drain(..).enumerate() {
            if let Some(value) = value {
                let v = self.heap.from_value(value);
                self.write_val_empty(start + i, v);
            }
        }
    }

    /// Move an argument into an empty slot of a newly reserved frame (or swap).
    #[inline(always)]
    pub(crate) fn move_slot(&mut self, from: usize, to: usize) {
        let a = self.slots[from];
        let b = self.slots[to];
        self.slots[from] = b;
        self.slots[to] = a;
        if a.is_rc() != b.is_rc() {
            set_rc_bit_slice(&mut self.rc_bits, from, b.is_rc());
            set_rc_bit_slice(&mut self.rc_bits, to, a.is_rc());
        }
    }

    /// Transfer an already checked argument slice into the new frame. The
    /// argument slots precede the frame and the destination slots are empty.
    #[inline]
    pub(crate) fn transfer_arguments(
        &mut self,
        from: usize,
        base: usize,
        count: usize,
        copy: bool,
    ) {
        if copy {
            for i in 0..count {
                let v = self.slots[from + i];
                if v.is_defined() {
                    self.heap.inc_ref(v);
                    self.write_val(base + i, v);
                }
            }
        } else {
            for i in 0..count {
                self.move_slot(from + i, base + i);
            }
        }
    }

    // -------------------------------------------------------------------------
    // Native `VmVal` operations (hot path — zero `Value` conversion!)
    // -------------------------------------------------------------------------

    #[inline(always)]
    pub(crate) fn val_at(&self, index: usize) -> VmVal {
        self.slots.get(index).copied().unwrap_or(VmVal::UNDEF)
    }

    /// Store a `VmVal` into `index`, updating `rc_bits` and `dec_ref`-ing the
    /// previous occupant if it was refcounted. Returns `true` if a potentially
    /// destructor-bearing handle was freed.
    #[inline(always)]
    pub(crate) fn write_val(&mut self, index: usize, val: VmVal) -> bool {
        let old = self.slots[index];
        self.slots[index] = val;
        if val.is_rc() {
            if !old.is_rc() {
                set_rc_bit_slice(&mut self.rc_bits, index, true);
            }
        } else if old.is_rc() {
            set_rc_bit_slice(&mut self.rc_bits, index, false);
        }
        if old.is_rc() {
            self.heap.dec_ref_rc(old)
        } else {
            false
        }
    }

    /// Store a `VmVal` into a slot known to be `VmVal::UNDEF` (freshly grown window).
    #[inline(always)]
    pub(crate) fn write_val_empty(&mut self, index: usize, val: VmVal) {
        let old = self.slots[index];
        self.slots[index] = val;
        if val.is_rc() {
            set_rc_bit_slice(&mut self.rc_bits, index, true);
        }
        if old.is_rc() {
            if !val.is_rc() {
                set_rc_bit_slice(&mut self.rc_bits, index, false);
            }
            self.heap.dec_ref_rc(old);
        }
    }

    /// Clear slot `index` to `VmVal::UNDEF`, decrementing any RC occupant.
    /// Returns `true` if a potentially destructor-bearing handle was freed.
    #[inline(always)]
    pub(crate) fn clear_val(&mut self, index: usize) -> bool {
        if let Some(slot) = self.slots.get_mut(index) {
            let old = *slot;
            *slot = VmVal::UNDEF;
            if old.is_rc() {
                set_rc_bit_slice(&mut self.rc_bits, index, false);
                return self.heap.dec_ref_rc(old);
            }
        }
        false
    }

    /// Take the raw `VmVal` out of `index`, leaving `VmVal::UNDEF` and clearing
    /// its RC bit WITHOUT decrementing its refcount (ownership transfers to caller!).
    #[inline(always)]
    pub(crate) fn take_val(&mut self, index: usize) -> VmVal {
        let old = self.slots[index];
        self.slots[index] = VmVal::UNDEF;
        if old.is_rc() {
            set_rc_bit_slice(&mut self.rc_bits, index, false);
        }
        old
    }

    /// Take a defined non-reference `VmVal` out of `index` (ownership transferred,
    /// zero RC traffic!). Returns `None` if `UNDEF`, out of bounds, or a reference.
    #[inline(always)]
    pub(crate) fn take_non_ref_val(&mut self, index: usize) -> Option<VmVal> {
        let val = *self.slots.get(index)?;
        if val.is_undef() || val.is_ref_handle() {
            return None;
        }
        self.slots[index] = VmVal::UNDEF;
        if val.is_rc() {
            set_rc_bit_slice(&mut self.rc_bits, index, false);
        }
        Some(val)
    }

    /// Validate and take a defined non-reference `VmVal` in one lookup.
    #[inline(always)]
    pub(crate) fn take_non_ref_val_if(
        &mut self,
        index: usize,
        accepts: impl FnOnce(VmVal, &VmHeap) -> bool,
    ) -> Option<VmVal> {
        let val = *self.slots.get(index)?;
        if val.is_undef() || val.is_ref_handle() || !accepts(val, &self.heap) {
            return None;
        }
        self.slots[index] = VmVal::UNDEF;
        if val.is_rc() {
            set_rc_bit_slice(&mut self.rc_bits, index, false);
        }
        Some(val)
    }

    /// Zero-copy borrow of an object at `index`.
    #[inline(always)]
    pub(crate) fn object_at(&self, index: usize) -> Option<&Rc<Object>> {
        let val = self.val_at(index);
        self.heap.as_object(val)
    }

    /// Zero-copy borrow of an array at `index`.
    #[inline(always)]
    pub(crate) fn array_at(&self, index: usize) -> Option<&PhpArray> {
        let val = self.val_at(index);
        self.heap.as_array(val)
    }

    /// Zero-copy borrow of an `Rc<PhpArray>` at `index`.
    #[inline(always)]
    pub(crate) fn array_rc_at(&self, index: usize) -> Option<&Rc<PhpArray>> {
        let val = self.val_at(index);
        self.heap.as_array_rc(val)
    }

    /// Zero-copy borrow of a reference cell at `index`.
    #[inline(always)]
    pub(crate) fn ref_cell_at(&self, index: usize) -> Option<&Rc<RefCell<Value>>> {
        let val = self.val_at(index);
        self.heap.as_ref_cell(val)
    }

    /// Integer value at `index` (both inline `INT48` and `BOXED_INT`).
    #[inline(always)]
    pub(crate) fn int_at(&self, index: usize) -> Option<i64> {
        let val = self.val_at(index);
        self.heap.as_int(val)
    }

    /// Bounded slice of raw `VmVal`s.
    #[inline(always)]
    pub(crate) fn window_vals(&self, base: usize, count: usize) -> &[VmVal] {
        self.slots.get(base..base + count).unwrap_or(&[])
    }

    /// The scalar loop borrows the frame's fixed window once per entry, so
    /// register accesses inside it need no bounds check. With it come the
    /// slots below the window, `rc_bits` and the heap.
    #[inline(always)]
    pub(crate) fn window_parts_mut(
        &mut self,
        base: usize,
    ) -> Option<(&[VmVal], &mut Window, &mut [u64], &mut VmHeap)> {
        let end = base + WINDOW;
        if self.slots.len() < end {
            self.grow_backing(end);
        }
        // The receiver, when present, is immediately below the window.
        // Keep it disjoint from all register writes, including r0.
        let (prefix, window) = self
            .slots
            .get_mut(..end)?
            .split_last_chunk_mut::<WINDOW>()?;
        Some((prefix, window, &mut self.rc_bits, &mut self.heap))
    }

    /// Borrow the current frame's tail (`slots[base..]`), `rc_bits`, and `heap`
    /// simultaneously.
    #[inline(always)]
    pub(crate) fn tail_parts_mut(
        &mut self,
        base: usize,
    ) -> (&mut [VmVal], &mut [u64], &mut VmHeap) {
        (&mut self.slots[base..], &mut self.rc_bits, &mut self.heap)
    }

    // -------------------------------------------------------------------------
    // `Value` boundary adapters (for slow paths, extensions, and VM handlers)
    // -------------------------------------------------------------------------

    /// Take the value out of a slot, leaving it empty (`UNDEF`).
    #[inline(always)]
    pub(crate) fn take(&mut self, index: usize) -> Value {
        let val = self.take_val(index);
        self.heap.take_value(val).unwrap_or_default()
    }

    /// Empty a slot, giving back what it held, if anything.
    #[inline(always)]
    pub(crate) fn take_defined(&mut self, index: usize) -> Option<Value> {
        if index >= self.slots.len() {
            return None;
        }
        let val = self.take_val(index);
        self.heap.take_value(val)
    }

    /// Store a `Value` in `index`, releasing what it held.
    #[inline(always)]
    pub(crate) fn put(&mut self, index: usize, value: Value) {
        let v = self.heap.from_value(value);
        self.write_val(index, v);
    }

    /// Store a `Value` in a slot known to be empty.
    #[inline(always)]
    pub(crate) fn put_empty(&mut self, index: usize, value: Value) {
        let v = self.heap.from_value(value);
        self.write_val_empty(index, v);
    }

    /// Store a return `Value` into a caller destination slot.
    #[inline(always)]
    pub(crate) fn put_fast(&mut self, index: usize, value: Value) {
        let v = self.heap.from_value(value);
        self.write_val(index, v);
    }

    /// Read a slot as `Option<Value>` without consuming it.
    #[inline(always)]
    pub(crate) fn read_value(&self, index: usize) -> Option<Value> {
        self.heap.to_value(self.val_at(index))
    }

    /// Read a slot as `Option<Value>`, following a PHP reference.
    #[inline(always)]
    pub(crate) fn read_value_deref(&self, index: usize) -> Option<Value> {
        self.heap.to_value_deref(self.val_at(index))
    }

    /// Another owner of what register `index` holds.
    #[inline(always)]
    pub(crate) fn share(&mut self, index: usize) -> VmVal {
        let val = self.slots[index];
        self.heap.inc_ref(val);
        val
    }

    /// The arguments in a register window, for a native function's selector:
    /// the registers keep them.
    #[inline(never)]
    pub(crate) fn copy_operands(&self, base: usize, count: usize, operands: &mut Operands) {
        for &val in self.window_vals(base, count) {
            operands.push(self.heap.to_value(val));
        }
    }

    /// Move the arguments of a native function out of their registers. A
    /// function that declines them gets them back by
    /// [`Self::return_operands`].
    #[inline(never)]
    pub(crate) fn take_operands(&mut self, base: usize, count: usize, operands: &mut Operands) {
        let end = (base + count).min(self.slots.len());
        for slot in &mut self.slots[base..end] {
            let val = std::mem::take(slot);
            operands.push(if val.is_rc() {
                Some(self.heap.take_counted(val))
            } else {
                self.heap.to_value(val)
            });
        }
        clear_rc_range(&mut self.rc_bits, base, end);
    }

    /// Put back what [`Self::take_operands`] moved out of `base`.
    #[cold]
    #[inline(never)]
    pub(crate) fn return_operands(&mut self, base: usize, operands: Operands) {
        for (offset, operand) in operands.into_iter().enumerate() {
            if let Some(value) = operand {
                self.put(base + offset, value);
            }
        }
    }

    /// Take a small register window into a caller-supplied stack array of
    /// `Value`, moving unique RC handles with zero `Rc::clone`, clearing slots.
    #[inline]
    pub(crate) fn take_window_values(&mut self, base: usize, count: usize, out: &mut [Value]) {
        let end = (base + count).min(self.slots.len());
        for (dst, idx) in out.iter_mut().zip(base..end) {
            let v = self.slots[idx];
            self.slots[idx] = VmVal::UNDEF;
            *dst = self.heap.take_value(v).unwrap_or_default();
        }
        clear_rc_range(&mut self.rc_bits, base, end);
    }

    /// Check whether a register window `[base..base+count)` is in bounds.
    #[inline(always)]
    pub(crate) fn has_window(&self, base: usize, count: usize) -> bool {
        base + count <= self.slots.len()
    }

    /// Verify `rc_bits` matches `slots[i].is_rc()` everywhere (for tests / debug).
    #[cfg(test)]
    pub(crate) fn assert_rc_bits_consistent(&self) {
        for (i, &val) in self.slots.iter().enumerate() {
            let bit = (self.rc_bits[i >> 6] >> (i & 63)) & 1 != 0;
            assert_eq!(
                bit,
                val.is_rc(),
                "rc_bits mismatch at slot {i}: val={val:?}, bit={bit}"
            );
        }
    }
}

/// Set or clear bit `index` in `rc_bits`.
#[inline(always)]
pub(crate) fn set_rc_bit_slice(rc_bits: &mut [u64], index: usize, is_rc: bool) {
    let word = &mut rc_bits[index >> 6];
    let bit = 1u64 << (index & 63);
    if is_rc {
        *word |= bit;
    } else {
        *word &= !bit;
    }
}

/// Clear all bits in `[lo..hi)` of `rc_bits` without decrementing heap entries.
#[inline(always)]
fn clear_rc_range(rc_bits: &mut [u64], lo: usize, hi: usize) {
    if lo >= hi {
        return;
    }
    let first_word = lo >> 6;
    let last_word = (hi - 1) >> 6;
    let lo_shift = lo & 63;
    let hi_rem = hi & 63;
    if first_word == last_word {
        let hi_mask = if hi_rem == 0 {
            u64::MAX
        } else {
            (1u64 << hi_rem) - 1
        };
        let range_mask = (!0u64 << lo_shift) & hi_mask;
        rc_bits[first_word] &= !range_mask;
        return;
    }
    rc_bits[first_word] &= !(!0u64 << lo_shift);
    for w in &mut rc_bits[first_word + 1..last_word] {
        *w = 0;
    }
    let hi_mask = if hi_rem == 0 {
        u64::MAX
    } else {
        (1u64 << hi_rem) - 1
    };
    rc_bits[last_word] &= !hi_mask;
}

/// Decrements all RC handles in `slots[lo..hi]` in exact rising index order
/// using `tzcnt`/`blsr` on `rc_bits`, clearing their bits in `rc_bits`.
#[inline(always)]
fn drain_rc_range(slots: &[VmVal], rc_bits: &mut [u64], heap: &mut VmHeap, lo: usize, hi: usize) {
    if lo >= hi {
        return;
    }
    let first_word = lo >> 6;
    let last_word = (hi - 1) >> 6;
    let lo_shift = lo & 63;
    let hi_rem = hi & 63;

    if first_word == last_word {
        let hi_mask = if hi_rem == 0 {
            u64::MAX
        } else {
            (1u64 << hi_rem) - 1
        };
        let range_mask = (!0u64 << lo_shift) & hi_mask;
        let word = &mut rc_bits[first_word];
        let mut active = *word & range_mask;
        if active != 0 {
            *word &= !range_mask;
            let word_base = first_word << 6;
            while active != 0 {
                let bit = active.trailing_zeros() as usize;
                active &= active - 1;
                heap.dec_ref_rc(slots[word_base + bit]);
            }
        }
        return;
    }
    drain_rc_range_multi(
        slots, rc_bits, heap, first_word, last_word, lo_shift, hi_rem,
    );
}

#[cold]
#[inline(never)]
fn drain_rc_range_multi(
    slots: &[VmVal],
    rc_bits: &mut [u64],
    heap: &mut VmHeap,
    first_word: usize,
    last_word: usize,
    lo_shift: usize,
    hi_rem: usize,
) {
    let first_mask = !0u64 << lo_shift;
    let mut active = rc_bits[first_word] & first_mask;
    if active != 0 {
        rc_bits[first_word] &= !first_mask;
        let word_base = first_word << 6;
        while active != 0 {
            let bit = active.trailing_zeros() as usize;
            active &= active - 1;
            heap.dec_ref_rc(slots[word_base + bit]);
        }
    }
    for (offset, word) in rc_bits[first_word + 1..last_word].iter_mut().enumerate() {
        let mut active = std::mem::take(word);
        if active != 0 {
            let word_base = (first_word + 1 + offset) << 6;
            while active != 0 {
                let bit = active.trailing_zeros() as usize;
                active &= active - 1;
                heap.dec_ref_rc(slots[word_base + bit]);
            }
        }
    }
    let last_mask = if hi_rem == 0 {
        u64::MAX
    } else {
        (1u64 << hi_rem) - 1
    };
    let mut active = rc_bits[last_word] & last_mask;
    if active != 0 {
        rc_bits[last_word] &= !last_mask;
        let word_base = last_word << 6;
        while active != 0 {
            let bit = active.trailing_zeros() as usize;
            active &= active - 1;
            heap.dec_ref_rc(slots[word_base + bit]);
        }
    }
}

/// The arguments of one native call as extensions take them. They rarely
/// outgrow the inline buffer.
pub(crate) type Operands = smallvec::SmallVec<[Option<Value>; 8]>;

/// How many registers a frame's window has: a register is named by a `u16`,
/// and code that uses at most this many runs on a window indexed by the
/// low byte, which cannot be out of bounds by type.
pub(crate) const WINDOW: usize = 256;

/// A frame's register window (see [`Registers::window_parts_mut`]).
pub(crate) type Window = [VmVal; WINDOW];

/// The window position of register `register`: its low byte, always below
/// [`WINDOW`], so that indexing the window needs no bounds check.
#[inline(always)]
pub(crate) fn slot(register: phera_bytecode::Reg) -> usize {
    usize::from(register.0 as u8)
}

/// Registers as the scalar steps read and write them: a frame's fixed
/// 256-slot window (no bounds check), or the tail of the register file
/// (checked).
pub(crate) trait Slots {
    const RUNS_CLEAR_SETS: bool = false;
    fn reg_index(&self, register: phera_bytecode::Reg) -> Option<usize>;
    fn get_val(&self, register: phera_bytecode::Reg) -> Option<VmVal>;
    fn get_val_mut(&mut self, register: phera_bytecode::Reg) -> Option<&mut VmVal>;
}

impl Slots for [VmVal] {
    #[inline(always)]
    fn reg_index(&self, register: phera_bytecode::Reg) -> Option<usize> {
        let i = register.index();
        (i < self.len()).then_some(i)
    }
    #[inline(always)]
    fn get_val(&self, register: phera_bytecode::Reg) -> Option<VmVal> {
        self.get(register.index()).copied()
    }
    #[inline(always)]
    fn get_val_mut(&mut self, register: phera_bytecode::Reg) -> Option<&mut VmVal> {
        self.get_mut(register.index())
    }
}

impl Slots for Window {
    const RUNS_CLEAR_SETS: bool = true;
    #[inline(always)]
    fn reg_index(&self, register: phera_bytecode::Reg) -> Option<usize> {
        Some(slot(register))
    }
    #[inline(always)]
    fn get_val(&self, register: phera_bytecode::Reg) -> Option<VmVal> {
        Some(self[slot(register)])
    }
    #[inline(always)]
    fn get_val_mut(&mut self, register: phera_bytecode::Reg) -> Option<&mut VmVal> {
        Some(&mut self[slot(register)])
    }
}

impl crate::snapshot::ForkCopy for Registers {
    fn fork_copy(&self, fork: &mut phera_value::Fork<'_>) -> Self {
        let live = self.top.min(self.slots.len());
        let mut out = Registers::new();
        out.grow_to(live);
        for i in 0..live {
            let v = self.slots[i];
            if v.is_defined() {
                let forked = self.heap.fork_val(v, &mut out.heap, fork);
                out.write_val_empty(i, forked);
            }
        }
        // Trim extra slack above `live` to match snapshot footprint expectations.
        out.slots.truncate(live);
        out.rc_bits.truncate(live.div_ceil(64));
        out
    }
}

#[cfg(test)]
mod tests {
    use std::any::Any;
    use std::rc::Rc;

    use super::Registers;
    use crate::snapshot::ForkCopy;
    use phera_value::{Fork, NativeFork, Object, ObjectIds, PhpArray, Resource, Value};

    struct TestNatives;

    impl NativeFork for TestNatives {
        fn fork_native(
            &self,
            _object: &Object,
            _state: &dyn Any,
            _fork: &mut Fork<'_>,
        ) -> Result<Box<dyn Any>, String> {
            Err("unexpected native".into())
        }

        fn fork_resource(
            &self,
            _resource: &Resource,
            _fork: &mut Fork<'_>,
        ) -> Result<Resource, String> {
            Err("unexpected resource".into())
        }
    }

    #[test]
    fn fork_copy_trims_unused_register_tail() {
        let mut registers = Registers::new();
        registers.grow_to(512);
        registers.put(0, Value::Int(42));
        registers.truncate(1);
        assert!(registers.slots.len() >= 512);

        let ids = Rc::new(ObjectIds::default());
        let mut fork = Fork::new(&ids, &TestNatives);
        let copied = registers.fork_copy(&mut fork);
        assert_eq!(copied.len(), 1);
        assert_eq!(copied.slots.len(), 1);
        assert_eq!(copied.read_value(0), Some(Value::Int(42)));
        assert_eq!(copied.heap.live_count(), 0);
    }

    #[test]
    fn rc_bits_multi_word_and_insert_undefined_zero_leaks() {
        let mut regs = Registers::new();
        regs.grow_to(140);
        for i in [0, 1, 63, 64, 65, 127, 128, 135] {
            regs.put(
                i,
                Value::Array(Rc::new(PhpArray::from_values([Value::Int(i as i64)], 1))),
            );
        }
        regs.assert_rc_bits_consistent();
        assert_eq!(regs.heap.live_count(), 8);

        regs.insert_undefined(63);
        regs.assert_rc_bits_consistent();
        assert_eq!(regs.heap.live_count(), 8);

        regs.release_returned(0, 1);
        regs.assert_rc_bits_consistent();
        assert_eq!(regs.heap.live_count(), 0);
    }
}
