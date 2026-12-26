//! The heap behind [`Val`]: reference counts in tables of their own, and the
//! payloads in one slab per kind.
//!
//! A counted value's tag names its table and its low 32 bits the entry, so
//! counting a reference is one indexed addition, with no branch on the kind
//! and without touching the payload:
//!
//! ```text
//! rcs[0] objects  [1, 3, 1, 0, ...]      objects [ValObject, ...]
//! rcs[1] arrays   [1, 1, 2, ...]         arrays  [ValArray, ...]
//! rcs[2] strings  [4, 1, ...]            strings [64-byte cells, ...]
//! rcs[3] others   [1, 2, ...]            cells   [u64, ...]
//! ```
//!
//! One table per kind rather than one for all: a handle then indexes its
//! payload directly, where a shared handle space would need a second lookup
//! from handle to payload, and the counts of one kind lie closer together.
//!
//! A freed slot keeps its small buffers, and [`ValHeap::reset_request`] keeps
//! all slots, so a running server creates most objects and arrays without
//! calling the allocator.

use std::mem::take;
use std::rc::Rc;

use foldhash::fast::FixedState;
use hashbrown::HashMap;

use super::array::{ArrayKey8, Key, Place, Probe, ValArray, recycle};
use super::object::ValObject;
use super::strings::{InternTable, StrCell, StrTable, StrView};
use super::val::Val;
use crate::convert::float_to_key_int;
use crate::error::{Diagnostics, OpError};
use crate::object::ClassHandle;
use crate::value::Value;

const OBJECTS: usize = 0;
const ARRAYS: usize = 1;
const STRINGS: usize = 2;
const OTHERS: usize = 3;

/// In the queue of due destructors: the end of one release's batch.
const BATCH_END: u32 = u32::MAX;
/// In that queue: the object is gone and only its handle is still taken.
const HANDLE_ONLY: u32 = 1 << 31;

/// What became of a value that gave up a reference.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[must_use = "a destructor may be due"]
pub enum DecRefOutcome {
    /// Something else still refers to it.
    Alive,
    /// It is gone, with everything only it referred to.
    Freed,
    /// As `Freed`, but at least one object in it has a destructor to run:
    /// this one first. They wait in the heap, alive, and
    /// [`ValHeap::take_due_destructor`] hands them out.
    NeedsDtor(u32),
}

/// How many values are alive, by kind.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct LiveHandles {
    pub objects: u32,
    pub arrays: u32,
    pub strings: u32,
    /// Wide integers, references, resources and legacy values.
    pub others: u32,
}

impl LiveHandles {
    pub fn total(&self) -> u64 {
        [self.objects, self.arrays, self.strings, self.others]
            .map(u64::from)
            .iter()
            .sum()
    }
}

/// A class's default property values, with what `new` needs to know about
/// them worked out once.
pub struct ClassTemplate {
    class_id: u32,
    has_dtor: bool,
    defaults: Box<[Val]>,
    /// The counted ones among the first 64 slots.
    rc_mask: u64,
}

impl ClassTemplate {
    /// The template borrows the values: whoever makes it keeps them alive,
    /// for a class of the whole process with [`ValHeap::seal_persistent`].
    pub fn new(class_id: u32, defaults: impl Into<Box<[Val]>>, has_dtor: bool) -> Self {
        let defaults = defaults.into();
        Self {
            class_id,
            has_dtor,
            rc_mask: rc_mask(&defaults),
            defaults,
        }
    }

    pub fn rc_mask(&self) -> u64 {
        self.rc_mask
    }
}

/// Which of the first 64 values are counted.
#[inline]
fn rc_mask(vals: &[Val]) -> u64 {
    vals.iter()
        .take(64)
        .enumerate()
        .fold(0, |mask, (slot, val)| mask | u64::from(val.is_rc()) << slot)
}

/// A container being freed: its values and how far the release has come.
struct Frame {
    vals: Vec<Val>,
    next: usize,
    owner: Val,
}

/// The heap of one thread. See the [module documentation](super) for who
/// owns a reference when.
#[derive(Default)]
pub struct ValHeap {
    /// Reference counts by kind and handle; zero in a free slot.
    rcs: [Vec<u32>; 4],
    /// Free handles below `high`; the last one is used next.
    free: [Vec<u32>; 4],
    /// Handles from here on were never used since the last reset. The slots
    /// behind them may exist already.
    high: [u32; 4],
    /// Handles below this belong to the process, not to the request.
    floor: [u32; 4],
    /// PHP gives every object a new id while it shuts down.
    fresh_ids_only: bool,

    objects: Vec<ValObject>,
    arrays: Vec<ValArray>,
    /// What [`Val::EMPTY_ARR`] reads as.
    empty_array: ValArray,
    strs: StrTable,
    /// The others: a wide integer, the value in a reference, or an index
    /// into `legacy`.
    cells: Vec<u64>,
    legacy: Vec<Option<Value>>,
    legacy_free: Vec<u32>,
    /// As `floor`, for `legacy`.
    legacy_floor: usize,

    /// Objects whose destructor is due, as a stack of batches; see
    /// [`ValHeap::take_due_destructor`].
    due: Vec<u32>,
    // Buffers of `free_container`, kept for their capacity.
    frames: Vec<Frame>,
    batch: Vec<u32>,

    classes: Vec<Rc<dyn ClassHandle>>,
    class_ids: HashMap<usize, u32, FixedState>,
}

#[cold]
fn no_next_key() -> OpError {
    OpError::error("Cannot add element to the array as the next element is already occupied")
}

impl ValHeap {
    pub fn new() -> Self {
        Self::default()
    }

    // ----- Counting references --------------------------------------------

    /// One more reference to a counted value.
    #[inline(always)]
    pub fn inc_ref(&mut self, val: Val) {
        debug_assert!(val.is_rc());
        self.rcs[val.lane()][val.handle() as usize] += 1;
    }

    /// [`ValHeap::inc_ref`] for a value that may not be counted.
    #[inline(always)]
    pub fn retain(&mut self, val: Val) -> Val {
        if val.is_rc() {
            self.inc_ref(val);
        }
        val
    }

    #[inline(always)]
    pub fn is_unique(&self, val: Val) -> bool {
        debug_assert!(val.is_rc());
        self.rcs[val.lane()][val.handle() as usize] == 1
    }

    /// The number of references to a counted value.
    #[inline(always)]
    pub fn rc(&self, val: Val) -> u32 {
        debug_assert!(val.is_rc());
        self.rcs[val.lane()][val.handle() as usize]
    }

    /// Gives up one reference to a counted value.
    #[inline(always)]
    pub fn dec_ref(&mut self, val: Val) -> DecRefOutcome {
        if self.last_ref_gone(val) {
            self.free_value(val)
        } else {
            DecRefOutcome::Alive
        }
    }

    /// [`ValHeap::dec_ref`] for a value that may not be counted.
    #[inline(always)]
    pub fn release(&mut self, val: Val) -> DecRefOutcome {
        if val.is_rc() {
            self.dec_ref(val)
        } else {
            DecRefOutcome::Alive
        }
    }

    /// Gives up every register whose bit is set, in ascending order. The
    /// destructors that this makes due form one batch.
    #[inline]
    pub fn release_rc_mask(&mut self, regs: &[Val], mask: u64) -> DecRefOutcome {
        let mut left = mask;
        let mut freed = false;
        while left != 0 {
            let val = regs[left.trailing_zeros() as usize];
            left &= left - 1;
            if self.last_ref_gone(val) {
                freed = true;
                if self.free_leaf(val) {
                    self.free_container(val);
                }
            }
        }
        if freed {
            self.end_batch()
        } else {
            DecRefOutcome::Alive
        }
    }

    /// Gives up one reference to each of these, in order. The destructors
    /// that this makes due form one batch.
    pub fn release_all(&mut self, vals: &[Val]) -> DecRefOutcome {
        let mut freed = false;
        for &val in vals {
            if val.is_rc() && self.last_ref_gone(val) {
                freed = true;
                if self.free_leaf(val) {
                    self.free_container(val);
                }
            }
        }
        if freed {
            self.end_batch()
        } else {
            DecRefOutcome::Alive
        }
    }

    #[inline(always)]
    fn last_ref_gone(&mut self, val: Val) -> bool {
        debug_assert!(val.is_rc());
        let rc = &mut self.rcs[val.lane()][val.handle() as usize];
        debug_assert!(*rc != 0, "released once too often: {val:?}");
        *rc -= 1;
        *rc == 0
    }

    #[inline(never)]
    fn free_value(&mut self, val: Val) -> DecRefOutcome {
        if !self.free_leaf(val) {
            return DecRefOutcome::Freed;
        }
        self.free_container(val);
        self.end_batch()
    }

    /// Frees a value without references, or answers `true` when it may hold
    /// others and has to go through [`ValHeap::free_container`].
    #[inline(always)]
    fn free_leaf(&mut self, val: Val) -> bool {
        let handle = val.handle();
        match val.lane() {
            STRINGS => self.strs.cells[handle as usize].clear(),
            OTHERS if val.is_wide_int() => {}
            OTHERS if !val.is_ref() => {
                let entry = self.cells[handle as usize] as u32;
                self.legacy_free.push(entry);
                // Dropping it may free a whole graph of `Value`s, none of
                // which can reach this heap.
                self.legacy[entry as usize] = None;
            }
            _ => return true,
        }
        self.free[val.lane()].push(handle);
        false
    }

    /// Frees a container without references, and what only it refers to, in
    /// PHP's order: depth first, an object's handle after its contents. The
    /// work list replaces recursion, so a list of a million linked objects
    /// is no problem. Objects with a destructor due collect in `batch`.
    fn free_container(&mut self, first: Val) {
        let mut frames = take(&mut self.frames);
        self.open(first, &mut frames);
        'frames: while let Some(mut frame) = frames.pop() {
            while let Some(&val) = frame.vals.get(frame.next) {
                frame.next += 1;
                if val.is_rc() && self.last_ref_gone(val) && self.free_leaf(val) {
                    frames.push(frame);
                    self.open(val, &mut frames);
                    continue 'frames;
                }
            }
            self.close(frame);
        }
        self.frames = frames;
    }

    /// Starts freeing a container whose count is zero.
    fn open(&mut self, container: Val, frames: &mut Vec<Frame>) {
        let mut val = container;
        loop {
            let handle = val.handle();
            let slot = handle as usize;
            let next = match val.lane() {
                OBJECTS => {
                    let object = &mut self.objects[slot];
                    if object.owes_dtor() {
                        // The queue holds the reference from here on.
                        self.rcs[OBJECTS][slot] = 1;
                        self.batch.push(handle);
                        return;
                    }
                    let dynamic = object.dynamic_props.take();
                    frames.push(Frame {
                        vals: take(&mut object.props),
                        next: 0,
                        owner: val,
                    });
                    // PHP frees the undeclared properties first.
                    dynamic.map(Val::array)
                }
                ARRAYS => {
                    let array = &mut self.arrays[slot];
                    for key in array.rc_keys() {
                        let rc = &mut self.rcs[STRINGS][key.handle() as usize];
                        *rc -= 1;
                        if *rc == 0 {
                            self.strs.cells[key.handle() as usize].clear();
                            self.free[STRINGS].push(key.handle());
                        }
                    }
                    if array.has_rc() {
                        frames.push(Frame {
                            vals: take(&mut array.vals),
                            next: 0,
                            owner: val,
                        });
                    } else {
                        array.recycle();
                        self.free[ARRAYS].push(handle);
                    }
                    None
                }
                _ => {
                    self.free[OTHERS].push(handle);
                    Some(Val(self.cells[slot]))
                }
            };
            match next {
                Some(inner)
                    if inner.is_rc() && self.last_ref_gone(inner) && self.free_leaf(inner) =>
                {
                    val = inner;
                }
                _ => return,
            }
        }
    }

    /// Ends a container whose contents are released.
    fn close(&mut self, mut frame: Frame) {
        let handle = frame.owner.handle();
        if frame.owner.lane() == ARRAYS {
            let array = &mut self.arrays[handle as usize];
            array.vals = frame.vals;
            array.recycle();
            self.free[ARRAYS].push(handle);
            return;
        }
        recycle(&mut frame.vals);
        self.objects[handle as usize].props = frame.vals;
        if self.batch.is_empty() {
            self.free[OBJECTS].push(handle);
        } else {
            // PHP ran the destructors in it by now. Here they are still to
            // run, and must not see the object's id come free.
            self.batch.push(handle | HANDLE_ONLY);
        }
    }

    // ----- Destructors ----------------------------------------------------

    /// Queues the destructors that one release made due, before those of
    /// earlier releases.
    fn end_batch(&mut self) -> DecRefOutcome {
        let Some(&first) = self.batch.first() else {
            return DecRefOutcome::Freed;
        };
        self.due.push(BATCH_END);
        self.due.extend(self.batch.drain(..).rev());
        DecRefOutcome::NeedsDtor(first)
    }

    /// Whether some destructor waits. A method that changes an array or a
    /// property releases the old value itself; this tells whether that made
    /// one due.
    #[inline(always)]
    pub fn has_due_destructors(&self) -> bool {
        !self.due.is_empty()
    }

    /// The next object of the latest release whose destructor has to run, or
    /// `None` when that release is done. After running it, call
    /// [`ValHeap::finish_destructor`].
    ///
    /// ```php
    /// $list = [$a, $b];  // both with a destructor, and no other reference
    /// $list = null;      // ~a runs, ~b runs
    /// ```
    ///
    /// Objects that `~a` itself releases come before `~b`, as in PHP: their
    /// release is a newer batch, which ends with its own `None`. So code that
    /// releases inside a destructor drains what it released and no more.
    pub fn take_due_destructor(&mut self) -> Option<u32> {
        loop {
            match self.due.pop()? {
                BATCH_END => return None,
                entry if entry & HANDLE_ONLY != 0 => {
                    self.free[OBJECTS].push(entry & !HANDLE_ONLY);
                }
                handle => {
                    self.mark_destructed(handle);
                    return Some(handle);
                }
            }
        }
    }

    /// Gives up the queue's reference after the destructor ran. The object
    /// is freed, unless the destructor stored `$this` somewhere; then its
    /// next release frees it without calling the destructor again.
    pub fn finish_destructor(&mut self, object: u32) -> DecRefOutcome {
        self.dec_ref(Val::object(object, true))
    }

    /// The object's destructor must not run (any more).
    pub fn mark_destructed(&mut self, object: u32) {
        self.objects[object as usize].flags |= ValObject::DTOR_DONE;
    }

    // ----- Slots ----------------------------------------------------------

    #[inline(always)]
    fn take_handle(&mut self, lane: usize) -> u32 {
        if let Some(handle) = self.free[lane].pop() {
            self.rcs[lane][handle as usize] = 1;
            return handle;
        }
        self.fresh_handle(lane)
    }

    #[inline]
    fn fresh_handle(&mut self, lane: usize) -> u32 {
        let handle = self.high[lane];
        // Bit 31 marks an entry of the destructor queue.
        assert!(handle < HANDLE_ONLY - 1, "too many values of one kind");
        self.high[lane] = handle + 1;
        let rcs = &mut self.rcs[lane];
        if let Some(rc) = rcs.get_mut(handle as usize) {
            *rc = 1;
        } else {
            rcs.push(1);
            match lane {
                OBJECTS => self.objects.push(ValObject::default()),
                ARRAYS => self.arrays.push(ValArray::default()),
                STRINGS => self.strs.cells.push(StrCell::empty()),
                _ => self.cells.push(0),
            }
        }
        handle
    }

    /// How many values are alive, those of the process included.
    pub fn live(&self) -> LiveHandles {
        let live = |lane: usize| self.high[lane] - self.free[lane].len() as u32;
        LiveHandles {
            objects: live(OBJECTS),
            arrays: live(ARRAYS),
            strings: live(STRINGS),
            others: live(OTHERS),
        }
    }

    /// Makes everything that is alive now belong to the process: constants,
    /// and the default values of classes. It is never freed, and a reset
    /// keeps it.
    pub fn seal_persistent(&mut self) {
        for lane in 0..4 {
            for rc in &mut self.rcs[lane][..self.high[lane] as usize] {
                // A reference of the process itself, for free slots too, so
                // that no handle below the floor is ever given out again.
                *rc += 1;
            }
            self.free[lane].clear();
            self.floor[lane] = self.high[lane];
        }
        self.legacy_free.clear();
        self.legacy_floor = self.legacy.len();
    }

    /// Empties the heap for the next request in constant time, if the
    /// request has released all it made. Otherwise changes nothing and
    /// answers what is still alive, not counting what is sealed.
    pub fn reset_request(&mut self) -> Result<(), LiveHandles> {
        let LiveHandles {
            objects,
            arrays,
            strings,
            others,
        } = self.live();
        let left = LiveHandles {
            objects: objects - self.floor[OBJECTS],
            arrays: arrays - self.floor[ARRAYS],
            strings: strings - self.floor[STRINGS],
            others: others - self.floor[OTHERS],
        };
        if left.total() != 0 {
            return Err(left);
        }
        self.rewind();
        Ok(())
    }

    /// Frees all the request made, whatever still refers to it (a cycle, or
    /// what `exit` left behind), without destructors. Values of the request
    /// are invalid after this.
    pub fn purge_request(&mut self) {
        for lane in 0..4 {
            for handle in self.floor[lane]..self.high[lane] {
                let slot = handle as usize;
                if take(&mut self.rcs[lane][slot]) == 0 {
                    continue;
                }
                match lane {
                    OBJECTS => {
                        self.objects[slot].dynamic_props = None;
                        recycle(&mut self.objects[slot].props);
                    }
                    ARRAYS => self.arrays[slot].recycle(),
                    STRINGS => self.strs.cells[slot].clear(),
                    _ => {}
                }
            }
        }
        self.legacy.truncate(self.legacy_floor);
        self.legacy_free.clear();
        self.rewind();
    }

    fn rewind(&mut self) {
        for lane in 0..4 {
            self.free[lane].clear();
        }
        self.high = self.floor;
        self.due.clear();
        self.fresh_ids_only = false;
    }

    /// Returns the memory of unused slots above `slots` per kind, after a
    /// request that needed unusually many.
    pub fn trim(&mut self, slots: usize) {
        let keep = |lane: usize, high: &[u32; 4]| slots.max(high[lane] as usize);
        self.objects.truncate(keep(OBJECTS, &self.high));
        self.objects.shrink_to_fit();
        self.arrays.truncate(keep(ARRAYS, &self.high));
        self.arrays.shrink_to_fit();
        self.strs.cells.truncate(keep(STRINGS, &self.high));
        self.strs.cells.shrink_to_fit();
        self.cells.truncate(keep(OTHERS, &self.high));
        self.cells.shrink_to_fit();
        for lane in 0..4 {
            self.rcs[lane].truncate(keep(lane, &self.high));
            self.rcs[lane].shrink_to_fit();
            self.free[lane].shrink_to_fit();
        }
    }

    // ----- Integers -------------------------------------------------------

    /// An integer of any size.
    #[inline(always)]
    pub fn int(&mut self, value: i64) -> Val {
        match Val::int48(value) {
            Some(val) => val,
            None => self.wide_int(value),
        }
    }

    #[cold]
    #[inline(never)]
    fn wide_int(&mut self, value: i64) -> Val {
        self.new_cell(Val::TAG_WIDE_INT, value as u64)
    }

    /// The integer in a value, if it is one.
    #[inline(always)]
    pub fn as_int(&self, val: Val) -> Option<i64> {
        if val.is_int48() {
            Some(val.small_int())
        } else if val.is_wide_int() {
            Some(self.cells[val.handle() as usize] as i64)
        } else {
            None
        }
    }

    fn new_cell(&mut self, tag: u64, bits: u64) -> Val {
        let handle = self.take_handle(OTHERS);
        self.cells[handle as usize] = bits;
        Val::other(tag, handle)
    }

    // ----- Strings --------------------------------------------------------

    /// A string with a copy of `bytes`.
    #[inline]
    pub fn new_str(&mut self, bytes: &[u8]) -> Val {
        match Val::small_str(bytes) {
            Some(val) => val,
            None => {
                let handle = self.take_handle(STRINGS);
                self.strs.cells[handle as usize].fill(bytes);
                Val::string(handle)
            }
        }
    }

    #[inline]
    pub(super) fn new_str_cell(&mut self, cell: StrCell) -> Val {
        let handle = self.take_handle(STRINGS);
        self.strs.cells[handle as usize] = cell;
        Val::string(handle)
    }

    /// The string of these bytes that is never counted, or a new counted
    /// one when the interner does not take it. For literals and names, not
    /// for text that comes from a request.
    pub fn intern(&mut self, bytes: &[u8]) -> Val {
        if let Some(val) = Val::small_str(bytes) {
            return val;
        }
        match self.strs.interns.intern(bytes) {
            Some(id) => Val::interned_str(id),
            None => self.new_str(bytes),
        }
    }

    pub fn interns(&self) -> &InternTable {
        &self.strs.interns
    }
    pub(super) fn interns_mut(&mut self) -> &mut InternTable {
        &mut self.strs.interns
    }
    /// What [`ValArray::get`] needs to compare string keys.
    #[inline(always)]
    pub fn strs(&self) -> &StrTable {
        &self.strs
    }

    /// The bytes of a string value.
    #[inline]
    pub fn str_bytes(&self, val: Val) -> StrView<'_> {
        self.strs.view(val)
    }

    /// `$left . $right`, both strings, borrowed.
    pub fn concat(&mut self, left: Val, right: Val) -> Val {
        let cell = {
            let (left, right) = (self.strs.view(left), self.strs.view(right));
            let mut short = [0; Val::SMALL_STR_MAX];
            let len = left.len() + right.len();
            if let Some(short) = short.get_mut(..len) {
                short[..left.len()].copy_from_slice(&left);
                short[left.len()..].copy_from_slice(&right);
                if let Some(val) = Val::small_str(short) {
                    return val;
                }
            }
            StrCell::joined(&left, &right)
        };
        self.new_str_cell(cell)
    }

    /// `$base .= $more`: consumes `base` and answers the longer string, in
    /// place when nothing else refers to it.
    pub fn append(&mut self, base: Val, more: &[u8]) -> Val {
        if more.is_empty() {
            return base;
        }
        if base.is_heap_str() && self.is_unique(base) {
            self.strs.cells[base.handle() as usize].append(more);
            return base;
        }
        let mut cell = StrCell::joined(&self.strs.view(base), b"");
        cell.append(more);
        let joined = match Val::small_str(cell.bytes()) {
            Some(val) => val,
            None => self.new_str_cell(cell),
        };
        if base.is_rc() {
            // Shared, so this cannot be the last reference.
            self.rcs[STRINGS][base.handle() as usize] -= 1;
        }
        joined
    }

    // ----- References -----------------------------------------------------

    /// A PHP reference holding `val`, which it consumes.
    pub fn new_ref(&mut self, val: Val) -> Val {
        debug_assert!(!val.is_ref());
        self.new_cell(Val::TAG_REF, val.or_null().0)
    }

    /// The value behind a reference, borrowed.
    #[inline(always)]
    pub fn ref_value(&self, reference: Val) -> Val {
        debug_assert!(reference.is_ref());
        Val(self.cells[reference.handle() as usize])
    }

    /// Assigns through a reference, consuming `val`.
    pub fn set_ref(&mut self, reference: Val, val: Val) -> DecRefOutcome {
        let old = self.replace_ref(reference, val);
        self.release(old)
    }

    /// [`ValHeap::set_ref`] that gives the old value to the caller.
    pub(super) fn replace_ref(&mut self, reference: Val, val: Val) -> Val {
        debug_assert!(reference.is_ref() && !val.is_ref());
        let cell = &mut self.cells[reference.handle() as usize];
        Val(std::mem::replace(cell, val.or_null().0))
    }

    /// The value itself, or what the reference holds. Borrowed.
    #[inline(always)]
    pub fn deref(&self, val: Val) -> Val {
        if val.is_ref() {
            self.ref_value(val)
        } else {
            val
        }
    }

    // ----- Legacy values --------------------------------------------------

    /// Holds a [`Value`] that has no form of its own here.
    pub(super) fn new_legacy(&mut self, value: Value) -> Val {
        let tag = match value {
            Value::Resource(_) => Val::TAG_RESOURCE,
            _ => Val::TAG_LEGACY,
        };
        let entry = match self.legacy_free.pop() {
            Some(entry) => {
                self.legacy[entry as usize] = Some(value);
                entry
            }
            None => {
                self.legacy.push(Some(value));
                (self.legacy.len() - 1) as u32
            }
        };
        self.new_cell(tag, u64::from(entry))
    }

    /// The value behind a resource or a legacy value.
    pub fn legacy_value(&self, val: Val) -> Option<&Value> {
        if !val.is_resource() && !val.is_legacy() {
            return None;
        }
        let entry = self.cells[val.handle() as usize];
        self.legacy[entry as usize].as_ref()
    }

    // ----- Arrays ---------------------------------------------------------
    //
    // A method that writes consumes the array and the value it stores, and
    // answers the array that takes its place: the same one when nothing else
    // refers to it, a copy otherwise. The old value is released here, so
    // check `has_due_destructors` afterwards.

    /// An empty array with room for `capacity` values.
    #[inline]
    pub fn new_array(&mut self, capacity: usize) -> Val {
        let handle = self.take_handle(ARRAYS);
        if capacity != 0 {
            self.arrays[handle as usize].reserve(capacity, false);
        }
        Val::array(handle)
    }

    /// An empty array with room for `capacity` entries with string keys.
    pub fn new_map(&mut self, capacity: usize) -> Val {
        let handle = self.take_handle(ARRAYS);
        self.arrays[handle as usize].reserve(capacity, true);
        Val::array(handle)
    }

    /// A list of these values, which it consumes.
    pub fn new_list(&mut self, vals: &[Val]) -> Val {
        let handle = self.take_handle(ARRAYS);
        let array = &mut self.arrays[handle as usize];
        let mut column = take(&mut array.vals);
        column.extend_from_slice(vals);
        *array = ValArray::from_vals(column);
        Val::array(handle)
    }

    /// The array behind an array value; an empty one for [`Val::EMPTY_ARR`].
    #[inline(always)]
    pub fn array(&self, array: Val) -> &ValArray {
        if array.is_heap_array() {
            &self.arrays[array.handle() as usize]
        } else {
            debug_assert!(array == Val::EMPTY_ARR, "not an array: {array:?}");
            &self.empty_array
        }
    }

    pub(super) fn array_mut(&mut self, handle: u32) -> &mut ValArray {
        &mut self.arrays[handle as usize]
    }

    /// The handle of an array that only the caller refers to: `array`'s own,
    /// or that of a copy.
    #[inline(always)]
    fn writable(&mut self, array: Val) -> usize {
        if array.is_heap_array() {
            let handle = array.handle();
            if self.rcs[ARRAYS][handle as usize] == 1 {
                return handle as usize;
            }
            return self.separate(handle) as usize;
        }
        debug_assert!(array == Val::EMPTY_ARR, "not an array: {array:?}");
        self.take_handle(ARRAYS) as usize
    }

    #[inline(never)]
    fn separate(&mut self, shared: u32) -> u32 {
        let copy = self.cow_clone(shared);
        self.rcs[ARRAYS][shared as usize] -= 1;
        copy
    }

    /// A copy holds one more reference to each element. PHP copies a
    /// reference held only by the array as its value.
    pub fn cow_clone(&mut self, source: u32) -> u32 {
        let copy = self.take_handle(ARRAYS);
        // Moved out, because the two arrays are in one slab.
        let mut array = take(&mut self.arrays[copy as usize]);
        array.copy_from(&self.arrays[source as usize]);
        if array.has_rc() {
            for val in &mut array.vals {
                if !val.is_rc() {
                    continue;
                }
                if val.is_ref() {
                    *val = self.copied_ref(*val, Some(source));
                } else {
                    self.rcs[val.lane()][val.handle() as usize] += 1;
                }
            }
        }
        for key in array.rc_keys() {
            self.rcs[STRINGS][key.handle() as usize] += 1;
        }
        self.arrays[copy as usize] = array;
        copy
    }

    /// What a copy of a container holds for a reference in the original.
    /// `container` is the array being copied, which may hold itself.
    #[cold]
    #[inline(never)]
    fn copied_ref(&mut self, reference: Val, container: Option<u32>) -> Val {
        let inner = self.ref_value(reference);
        if self.is_unique(reference) && container.map(Val::array) != Some(inner) {
            return self.retain(inner);
        }
        self.inc_ref(reference);
        reference
    }

    /// The element under an integer key, borrowed and not dereferenced, or
    /// [`Val::UNDEF`].
    #[inline(always)]
    pub fn array_get_int(&self, array: Val, index: i64) -> Val {
        self.array(array).get_int(index)
    }

    /// `$array[$offset]` in one step: the element, as for
    /// [`ValHeap::array_get_int`], or `None` for an offset that is neither an
    /// integer of 48 bits nor a string; see [`ValHeap::normalize_key`].
    #[inline]
    pub fn array_get_offset(&self, array: Val, offset: Val) -> Option<Val> {
        if offset.is_int48() {
            Some(self.array(array).get_int(offset.small_int()))
        } else if offset.is_string() {
            let probe = self.strs.offset_probe(offset);
            Some(self.array(array).get(&probe, &self.strs))
        } else {
            None
        }
    }

    /// The element under a key; see [`ValHeap::array_get_int`].
    #[inline]
    pub fn array_get(&self, array: Val, key: Key) -> Val {
        match key {
            Key::Int(index) => self.array(array).get_int(index),
            Key::Str(string) => self.array(array).get(&self.strs.probe(string), &self.strs),
        }
    }

    /// The element under the key that a string of these bytes is.
    #[inline]
    pub fn array_get_bytes(&self, array: Val, key: &[u8]) -> Val {
        self.array(array).get(&Probe::of_bytes(key), &self.strs)
    }

    /// `array_key_exists`.
    #[inline]
    pub fn array_key_exists(&self, array: Val, key: Key) -> bool {
        !self.array_get(array, key).is_undef()
    }

    /// `isset($array[$key])`.
    #[inline]
    pub fn array_isset(&self, array: Val, key: Key) -> bool {
        !self.deref(self.array_get(array, key)).is_unset()
    }

    /// Stores over the element at a live position: through the reference if
    /// it is one, as an assignment does.
    #[inline(always)]
    fn assign_at(&mut self, slot: usize, position: usize, val: Val) {
        let old = self.arrays[slot].value_at(position);
        if old.is_ref() {
            let _ = self.set_ref(old, val);
            return;
        }
        self.arrays[slot].replace_at(position, val);
        if old.is_rc() {
            let _ = self.dec_ref(old);
        }
    }

    /// `$array[$index] = $val`.
    #[inline]
    pub fn array_set_int(&mut self, array: Val, index: i64, val: Val) -> Val {
        let slot = self.writable(array);
        match self.arrays[slot].place_int(index) {
            Place::At(position) => self.assign_at(slot, position, val.or_null()),
            vacant => self.arrays[slot].add_int(index, val.or_null(), vacant),
        }
        Val::array(slot as u32)
    }

    /// `$array[$key] = $val`. The key is borrowed.
    #[inline]
    pub fn array_set(&mut self, array: Val, key: Key, val: Val) -> Val {
        let string = match key {
            Key::Int(index) => return self.array_set_int(array, index, val),
            Key::Str(string) => string,
        };
        let slot = self.writable(array);
        let probe = self.strs.probe(string);
        let (key, hash) = (probe.key(), probe.hash());
        match self.arrays[slot].place(&probe, &self.strs) {
            Place::At(position) => self.assign_at(slot, position, val.or_null()),
            vacant => {
                if key.is_rc() {
                    self.inc_ref(string);
                }
                self.arrays[slot].add_str(key, hash, val.or_null(), vacant);
            }
        }
        Val::array(slot as u32)
    }

    /// `$array[$key] =& $reference`: stores the word itself, also over a
    /// reference. Consumes `reference`.
    pub fn array_put_ref(&mut self, array: Val, key: Key, reference: Val) -> Val {
        let slot = self.writable(array);
        let array = Val::array(slot as u32);
        let Some(position) = self.array_position(array, key) else {
            return self.array_set(array, key, reference);
        };
        let old = self.arrays[slot].replace_at(position, reference);
        let _ = self.release(old);
        Val::array(slot as u32)
    }

    /// `$array[$key] = $val` for the key that a string of these bytes is.
    /// Makes a string of them only when the key is new.
    pub fn array_set_bytes(&mut self, array: Val, key: &[u8], val: Val) -> Val {
        let probe = Probe::of_bytes(key);
        if probe.key() == ArrayKey8::BYTES {
            let slot = self.writable(array);
            let hash = probe.hash();
            match self.arrays[slot].place(&probe, &self.strs) {
                Place::At(position) => self.assign_at(slot, position, val.or_null()),
                vacant => {
                    let string = self.new_str(key);
                    let key = ArrayKey8::from_val(string);
                    self.arrays[slot].add_str(key, hash, val.or_null(), vacant);
                }
            }
            return Val::array(slot as u32);
        }
        self.array_set(array, probe.key().with_hash(probe.hash()), val)
    }

    /// `$array[] = $val`. With `Err` there was no next key: the caller still
    /// owns `val`, and gets back the array to store. That may be a copy, as
    /// PHP separates a shared array before it finds out.
    #[inline]
    pub fn array_push(&mut self, array: Val, val: Val) -> Result<Val, (Val, OpError)> {
        let slot = self.writable(array);
        let array = Val::array(slot as u32);
        match self.arrays[slot].push(val.or_null()) {
            Some(_) => Ok(array),
            None => Err((array, no_next_key())),
        }
    }

    /// Look up positions after separating: a copy can compact holes.
    #[inline]
    fn array_position(&self, array: Val, key: Key) -> Option<usize> {
        let array = self.array(array);
        match key {
            Key::Int(index) => array.position_int(index),
            Key::Str(string) => array.position(&self.strs.probe(string), &self.strs),
        }
    }

    /// `unset($array[$key])`.
    pub fn array_unset(&mut self, array: Val, key: Key) -> Val {
        let Some(mut position) = self.array_position(array, key) else {
            return self.separate_if_seen(array);
        };
        let slot = self.writable(array);
        if slot != array.handle() as usize {
            position = self
                .array_position(Val::array(slot as u32), key)
                .expect("copy kept the key");
        }
        let (key, val) = self.arrays[slot].remove_at(position);
        self.release_key(key);
        let _ = self.release(val);
        Val::array(slot as u32)
    }

    /// For a write that has nothing to write: PHP copies a shared array here
    /// too, which is worth doing only when it shows.
    fn separate_if_seen(&mut self, array: Val) -> Val {
        if array.is_heap_array() && !self.is_unique(array) && self.array(array).copy_differs() {
            return Val::array(self.writable(array) as u32);
        }
        array
    }

    fn release_key(&mut self, key: Option<ArrayKey8>) {
        if let Some(key) = key.filter(|key| key.is_rc())
            && let Some(string) = key.as_str()
        {
            let _ = self.dec_ref(string);
        }
    }

    /// `array_pop`: the array, and the value the caller now owns, not
    /// dereferenced, or [`Val::UNDEF`]. As with `PhpArray::pop`, the PHP
    /// wrapper resets the pointer after removing an element.
    pub fn array_pop(&mut self, array: Val) -> (Val, Val) {
        self.take_entry(array, ValArray::pop)
    }

    /// `array_shift`, with the same answer as [`ValHeap::array_pop`].
    pub fn array_shift(&mut self, array: Val) -> (Val, Val) {
        self.take_entry(array, ValArray::shift)
    }

    fn take_entry(
        &mut self,
        array: Val,
        take: impl FnOnce(&mut ValArray) -> Option<(Option<ArrayKey8>, Val)>,
    ) -> (Val, Val) {
        if self.array(array).is_empty() {
            return (self.separate_if_seen(array), Val::UNDEF);
        }
        let slot = self.writable(array);
        let Some((key, val)) = take(&mut self.arrays[slot]) else {
            return (Val::array(slot as u32), Val::UNDEF);
        };
        self.release_key(key);
        (Val::array(slot as u32), val)
    }

    /// `next()`, `prev()`, `reset()` and `end()`, which write the array:
    /// `step` is one of [`ValArray`]'s pointer methods.
    pub fn array_move_pointer(&mut self, array: Val, step: impl FnOnce(&mut ValArray)) -> Val {
        let slot = self.writable(array);
        step(&mut self.arrays[slot]);
        Val::array(slot as u32)
    }

    /// `&$array[$key]`: makes the element a reference, creating it as null,
    /// and answers the array and a reference the caller owns.
    pub fn array_bind_ref(&mut self, array: Val, key: Key) -> (Val, Val) {
        let slot = self.writable(array);
        let array = Val::array(slot as u32);
        let Some(position) = self.array_position(array, key) else {
            let reference = self.new_ref(Val::NULL);
            self.inc_ref(reference);
            return (self.array_set(array, key, reference), reference);
        };
        let held = self.arrays[slot].value_at(position);
        let reference = if held.is_ref() {
            held
        } else {
            self.new_ref(held)
        };
        self.inc_ref(reference);
        self.arrays[slot].replace_at(position, reference);
        (Val::array(slot as u32), reference)
    }

    /// The key for `$array[$offset]`, for the two kinds that need no
    /// diagnostic. `None` sends the caller to [`ValHeap::normalize_key`].
    #[inline(always)]
    pub fn plain_key(&self, offset: Val) -> Option<Key> {
        if offset.is_int48() {
            Some(Key::Int(offset.small_int()))
        } else if offset.is_string() {
            Some(self.strs.key_of(offset))
        } else {
            None
        }
    }

    /// The key for `$array[$offset]` as PHP 8.5 makes it, with its
    /// deprecations, warnings and errors; see
    /// [`ArrayKey::from_value_diag`](crate::ArrayKey::from_value_diag).
    pub fn normalize_key(&self, offset: Val, diag: &mut dyn Diagnostics) -> Result<Key, OpError> {
        let offset = self.deref(offset);
        if let Some(key) = self.plain_key(offset) {
            return Ok(key);
        }
        if let Some(index) = self.as_int(offset) {
            return Ok(Key::Int(index));
        }
        if offset.is_bool() {
            return Ok(Key::Int(i64::from(offset.is_true())));
        }
        if offset.is_float() {
            return Ok(Key::Int(float_to_key_int(offset.as_float(), diag)));
        }
        if offset.is_unset() {
            diag.deprecated(
                "Using null as an array offset is deprecated, use an empty string instead".into(),
            );
            return Ok(Key::Str(Val(Val::TAG_SMALLSTR)));
        }
        if offset.is_array() {
            return Err(OpError::type_error(
                "Cannot access offset of type array on array",
            ));
        }
        if offset.is_object() {
            let class_id = self.object(offset.handle()).class_id;
            let name = self
                .class(class_id)
                .map_or("object", |class| class.display_name());
            return Err(OpError::type_error(format!(
                "Cannot access offset of type {name} on array"
            )));
        }
        let Some(value) = self.legacy_value(offset) else {
            unreachable!("every kind of value is handled: {offset:?}")
        };
        match crate::ArrayKey::from_value_diag(value, diag)? {
            crate::ArrayKey::Int(index) => Ok(Key::Int(index)),
            // Only a resource and an object come here.
            key => unreachable!("not the key of a resource: {key:?}"),
        }
    }

    // ----- Objects --------------------------------------------------------

    /// `new`, before the constructor: an object with the template's values.
    /// Its id is that of the object freed last, or a new one, as in PHP.
    #[inline]
    pub fn instantiate(&mut self, template: &ClassTemplate) -> Val {
        self.instantiate_masked(
            template.class_id,
            &template.defaults,
            template.rc_mask,
            template.has_dtor,
        )
    }

    /// [`ValHeap::instantiate`] without a prepared template.
    pub fn instantiate_from_defaults(
        &mut self,
        class_id: u32,
        defaults: &[Val],
        has_dtor: bool,
    ) -> Val {
        self.instantiate_masked(class_id, defaults, rc_mask(defaults), has_dtor)
    }

    #[inline(always)]
    fn instantiate_masked(
        &mut self,
        class_id: u32,
        defaults: &[Val],
        mask: u64,
        has_dtor: bool,
    ) -> Val {
        let handle = if self.fresh_ids_only {
            self.fresh_handle(OBJECTS)
        } else {
            self.take_handle(OBJECTS)
        };
        let object = &mut self.objects[handle as usize];
        object.class_id = class_id;
        object.object_id = handle + 1;
        object.flags = u32::from(has_dtor) * ValObject::HAS_DTOR;
        debug_assert!(object.props.is_empty() && object.dynamic_props.is_none());
        object.props.extend_from_slice(defaults);
        let mut left = mask;
        while left != 0 {
            self.inc_ref(defaults[left.trailing_zeros() as usize]);
            left &= left - 1;
        }
        for &val in defaults.iter().skip(64) {
            self.retain(val);
        }
        Val::object(handle, has_dtor)
    }

    /// From now on every object gets a new id, as while PHP shuts down.
    pub fn stop_id_reuse(&mut self) {
        self.fresh_ids_only = true;
    }

    #[inline(always)]
    pub fn object(&self, handle: u32) -> &ValObject {
        &self.objects[handle as usize]
    }
    pub(super) fn object_mut(&mut self, handle: u32) -> &mut ValObject {
        &mut self.objects[handle as usize]
    }

    /// Sets or clears [`ValObject::LAZY`].
    pub fn set_lazy(&mut self, handle: u32, lazy: bool) {
        let flags = &mut self.objects[handle as usize].flags;
        *flags = (*flags & !ValObject::LAZY) | (u32::from(lazy) * ValObject::LAZY);
    }

    /// `clone $object`, before `__clone`: every property word for word.
    pub fn clone_object(&mut self, source: u32) -> Val {
        let object = &self.objects[source as usize];
        let (class_id, flags) = (object.class_id, object.flags);
        let dynamic = object.dynamic_props;
        let has_dtor = flags & ValObject::HAS_DTOR != 0;
        let copy = self.instantiate_masked(class_id, &[], 0, has_dtor);
        let mut props = take(&mut self.objects[copy.handle() as usize].props);
        props.extend_from_slice(&self.objects[source as usize].props);
        for val in &mut props {
            if val.is_ref() {
                *val = self.copied_ref(*val, None);
            } else {
                self.retain(*val);
            }
        }
        let dynamic = dynamic.map(|handle| self.cow_clone(handle));
        let object = &mut self.objects[copy.handle() as usize];
        object.props = props;
        object.dynamic_props = dynamic;
        object.flags |= flags & ValObject::LAZY;
        copy
    }

    /// The value in a declared slot, borrowed; what a reference in it holds.
    /// [`Val::UNDEF`] when it is unset, not initialized or not there.
    #[inline(always)]
    pub fn peek_slot(&self, object: u32, slot: usize) -> Val {
        let object = &self.objects[object as usize];
        self.deref(object.props.get(slot).copied().unwrap_or(Val::UNDEF))
    }

    /// [`ValHeap::peek_slot`] with a reference for the caller.
    #[inline(always)]
    pub fn read_slot(&mut self, object: u32, slot: usize) -> Val {
        let val = self.peek_slot(object, slot);
        self.retain(val)
    }

    /// `$object->property = $val` for a declared slot, consuming `val` and
    /// assigning through a reference in it. [`Val::UNDEF`] unsets the
    /// property, which also takes a reference out of the slot.
    #[inline(always)]
    pub fn write_slot(&mut self, object: u32, slot: usize, val: Val) -> DecRefOutcome {
        let held = &mut self.objects[object as usize].props[slot];
        let old = *held;
        if old.is_ref() && !val.is_undef() {
            return self.set_ref(old, val);
        }
        *held = val;
        self.release(old)
    }

    /// `&$object->property` for a declared slot: makes it a reference and
    /// answers one the caller owns.
    pub fn bind_slot_ref(&mut self, object: u32, slot: usize) -> Val {
        let held = self.objects[object as usize].props[slot];
        if held.is_ref() {
            self.inc_ref(held);
            return held;
        }
        let reference = self.new_ref(held);
        self.inc_ref(reference);
        self.objects[object as usize].props[slot] = reference;
        reference
    }

    /// An undeclared property, borrowed and dereferenced, or [`Val::UNDEF`].
    /// Such a property's name is an array key without normalization: `"42"`
    /// stays a string in PHP, so the caller passes the name as it is.
    #[inline]
    pub fn dynamic_prop(&self, object: u32, name: Val) -> Val {
        match self.objects[object as usize].dynamic_props {
            Some(array) => self.deref(self.array_get(Val::array(array), Key::Str(name))),
            None => Val::UNDEF,
        }
    }

    /// Writes an undeclared property, consuming `val` and borrowing `name`.
    pub fn set_dynamic_prop(&mut self, object: u32, name: Val, val: Val) {
        let slot = object as usize;
        let array = match self.objects[slot].dynamic_props.take() {
            Some(array) => Val::array(array),
            None => Val::EMPTY_ARR,
        };
        let array = self.array_set(array, Key::Str(name), val);
        self.objects[slot].dynamic_props = Some(array.handle());
    }

    /// `unset($object->name)` for an undeclared property.
    pub fn unset_dynamic_prop(&mut self, object: u32, name: Val) {
        let slot = object as usize;
        if let Some(array) = self.objects[slot].dynamic_props.take() {
            let array = self.array_unset(Val::array(array), Key::Str(name));
            self.objects[slot].dynamic_props = Some(array.handle());
        }
    }

    // ----- Classes --------------------------------------------------------

    /// The id of a class for [`ValObject::class_id`]. Ids are given out in
    /// the order of registration, so an interpreter that registers its class
    /// table in order gets its own numbers.
    pub fn register_class(&mut self, class: &Rc<dyn ClassHandle>) -> u32 {
        let address = Rc::as_ptr(class).addr();
        if let Some(&id) = self.class_ids.get(&address)
            && Rc::ptr_eq(&self.classes[id as usize], class)
        {
            return id;
        }
        let id = self.classes.len() as u32;
        self.classes.push(class.clone());
        self.class_ids.insert(address, id);
        id
    }

    pub fn class(&self, class_id: u32) -> Option<&Rc<dyn ClassHandle>> {
        self.classes.get(class_id as usize)
    }
}
