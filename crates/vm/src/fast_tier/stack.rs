//! Zero-drop `Copy` raw `(tags: Vec<u8>, bits: Vec<u64>)` register stack +
//! out-of-line heap side table + reusable raw-`i64` recursion buffers.

use phera_value::Shared;

use phera_value::{Object, Value};

use crate::calls::prepared_call::CallKind;
use crate::calls::registers::Registers;
use crate::code_table::FunctionIndex;
use crate::fast_tier::foreach::{self, Waiting};
use crate::fast_tier::int_rec::{RecFrame, WaitingCall};
use crate::fast_tier::{
    FastFunction, TAG_BOOL, TAG_CONST, TAG_FLOAT, TAG_HEAP, TAG_INT, TAG_NULL, TAG_UNINIT,
};

/// How many registers the loop can index from the base of the running frame
/// without a bounds check: its own (at most 255), and as many above them for
/// the frame of a function that it calls.
pub(crate) const WINDOW: usize = 512;

/// The tags of a [`WINDOW`] of registers.
pub(crate) type Tags = [u8; WINDOW];
/// The bits of a [`WINDOW`] of registers.
pub(crate) type Bits = [u64; WINDOW];

/// How a frame was entered: its [`CallKind`], whether it owns its `$this`,
/// and, while it waits for a call, whether one of its registers may hold a
/// heap value of its own. In the upper byte, one bit per parameter whose heap
/// value is its caller's (see `borrowed.rs`).
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) struct Entered(u16);

impl Entered {
    /// A function: there is no `$this`.
    pub(crate) const FUNCTION: Self = Self(CallKind::Function as u16);
    /// A method whose `$this` stays in the heap slot of a frame below it, or
    /// a static method, whose slot number is `u32::MAX`.
    pub(crate) const METHOD: Self = Self(CallKind::Method as u16);
    const KIND: u16 = 3;
    const OWNS_THIS: u16 = 1 << 2;
    const HAS_HEAP: u16 = 1 << 3;
    const KEEPS_CLOSURE: u16 = 1 << 4;
    const BORROWED: u32 = 8;
    /// A closure without `$this`, or whose body does not ask for it.
    pub(crate) const CLOSURE: Self = Self(CallKind::Closure as u16);

    /// A frame of `kind` that has the only use of the slot of its `$this`.
    #[inline(always)]
    pub(crate) const fn owning_this(kind: CallKind) -> Self {
        Self(kind as u16 | Self::OWNS_THIS)
    }

    /// The frame of a closure that is in [`FastStack::closures`]: the
    /// variable it was called through can get another value while it runs.
    #[inline(always)]
    pub(crate) const fn keeping_closure(self) -> Self {
        Self(self.0 | Self::KEEPS_CLOSURE)
    }

    #[inline(always)]
    pub(crate) fn keeps_closure(self) -> bool {
        self.0 & Self::KEEPS_CLOSURE != 0
    }

    /// Whether a return has more to see to than the values of the registers.
    #[inline(always)]
    pub(crate) fn holds_any(self) -> bool {
        self.0 & !(Self::KIND | Self::HAS_HEAP) != 0
    }

    #[inline(always)]
    pub(crate) fn owns_this(self) -> bool {
        self.0 & Self::OWNS_THIS != 0
    }

    /// The frame of a `new`, which evaluates to `$this`.
    #[inline(always)]
    pub(crate) fn is_constructor(self) -> bool {
        self.0 & Self::KIND == CallKind::Constructor as u16
    }

    pub(crate) fn kind(self) -> CallKind {
        match self.0 & Self::KIND {
            0 => CallKind::Function,
            1 => CallKind::Method,
            2 => CallKind::Constructor,
            _ => CallKind::Closure,
        }
    }

    /// The frame when what its `parameter`, of the first eight, holds is its
    /// caller's.
    #[inline(always)]
    pub(crate) fn borrowing(self, parameter: usize) -> Self {
        debug_assert!(parameter < 8, "only the first eight can be borrowed");
        Self(self.0 | (1 << Self::BORROWED) << parameter)
    }

    /// One bit per parameter whose heap value is the caller's.
    #[inline(always)]
    pub(crate) fn borrowed(self) -> u8 {
        (self.0 >> Self::BORROWED) as u8
    }

    #[inline(always)]
    fn waiting(self, has_heap: bool) -> Self {
        Self(self.0 | if has_heap { Self::HAS_HEAP } else { 0 })
    }

    /// The frame as it was before it waited, and whether it has heap values.
    #[inline(always)]
    pub(crate) fn resumed(self) -> (Self, bool) {
        (Self(self.0 & !Self::HAS_HEAP), self.0 & Self::HAS_HEAP != 0)
    }
}

/// A frame as the loop runs it: what a call saves of it and a return restores.
#[derive(Clone, Copy)]
pub(crate) struct Running {
    pub(crate) function: FunctionIndex,
    pub(crate) base: usize,
    /// Heap slot holding `$this` (`u32::MAX` for frames without `$this`).
    pub(crate) this_slot: u32,
    pub(crate) entered: Entered,
    pub(crate) has_heap: bool,
}

/// One frame that waits for the call it made, above the entry frame already on
/// `CallStack`. What the bytecode says of it, such as the instruction it goes
/// on at in the interpreter, is looked up when Tier 2 is left.
#[derive(Clone, Copy)]
pub(crate) struct FastFrame {
    pub(crate) function: FunctionIndex,
    pub(crate) base: u32,
    /// As in [`Running`].
    pub(crate) this_slot: u32,
    /// The op after the call.
    pub(crate) return_fast_ip: u16,
    pub(crate) entered: Entered,
    /// How many arguments the call passed.
    pub(crate) passed: u8,
    pub(crate) return_dst: u8,
}

const _: () = assert!(std::mem::size_of::<FastFrame>() == 20);

impl FastFrame {
    /// `caller`, which waits for the call that its op at `ip` made.
    #[inline(always)]
    pub(crate) fn waiting(caller: Running, ip: usize, passed: usize, return_dst: u8) -> Self {
        Self {
            function: caller.function,
            base: caller.base as u32,
            this_slot: caller.this_slot,
            return_fast_ip: (ip + 1) as u16,
            entered: caller.entered.waiting(caller.has_heap),
            passed: passed as u8,
            return_dst,
        }
    }
}

/// A pending `new Class(...)` expression being constructed inside Tier 2 while
/// its constructor arguments are evaluated.
#[derive(Clone, Copy)]
pub(crate) struct PendingNew {
    pub(crate) class: crate::classes::ClassIndex,
    /// The heap slot of the object, when [`begin_new`] made it before the
    /// arguments, or [`PendingNew::NOT_MADE`].
    ///
    /// [`begin_new`]: crate::fast_tier::oop::begin_new
    pub(crate) made: u32,
    pub(crate) arg_count: u8,
    pub(crate) arg_tags: [u8; 4],
    pub(crate) arg_bits: [u64; 4],
}

impl PendingNew {
    pub(crate) const NOT_MADE: u32 = u32::MAX;

    #[inline(always)]
    pub(crate) fn of(class: crate::classes::ClassIndex) -> Self {
        Self {
            class,
            made: Self::NOT_MADE,
            arg_count: 0,
            arg_tags: [TAG_UNINIT; 4],
            arg_bits: [0; 4],
        }
    }
}

/// Tier 2 runs this many rounds of a loop over numbers before it offers the
/// rest to native code.
pub(crate) const OFFER_AFTER: usize = 64;

/// What native code must run then to be worth it. Going in and out costs about
/// 2,650 cycles, and a round of such a loop saves about 32.
#[cfg(all(
    feature = "runtime-jit",
    target_pointer_width = "64",
    any(target_arch = "x86_64", target_arch = "aarch64")
))]
pub(crate) const WORTH_OFFERING: usize = 96;

/// Which loop of a function: its place in `scalar_loops` or in `loop_offers`.
#[cfg_attr(
    not(all(
        feature = "runtime-jit",
        target_pointer_width = "64",
        any(target_arch = "x86_64", target_arch = "aarch64")
    )),
    allow(dead_code)
)]
#[derive(Clone, Copy)]
pub(crate) enum OfferPlace {
    Numbers(usize),
    Calls(usize),
}

/// A loop that Tier 2 left for native code.
#[cfg_attr(
    not(all(
        feature = "runtime-jit",
        target_pointer_width = "64",
        any(target_arch = "x86_64", target_arch = "aarch64")
    )),
    allow(dead_code)
)]
#[derive(Clone, Copy)]
pub(crate) struct Offered {
    pub(crate) function: crate::code_table::FunctionIndex,
    pub(crate) place: OfferPlace,
    /// The work done since the last yield.
    pub(crate) work: usize,
    /// Whether Tier 2 stopped at the start of a round of the loop, and not
    /// somewhere after it.
    pub(crate) at_start: bool,
}

/// Cold scratch buffers shared behind one pointer in `run_fast` so list-loop
/// unboxing, pending `new` expressions, and buffered `echo` add zero extra
/// live registers to the hot Tier-2 dispatch loop.
pub(crate) struct FastScratch {
    /// Reusable unboxed `i64` scratch slice for `list_loop::try_run_list_loop`.
    pub(crate) list_buf_i64: Vec<i64>,
    /// Reusable unboxed `f64` scratch slice for `list_loop::try_run_list_loop`.
    pub(crate) list_buf_f64: Vec<f64>,
    /// Reusable stack of waiting frames for the `int_rec` nested-recursion
    /// kernels, which may go as deep as the frame limit.
    pub(crate) rec_stack: Vec<WaitingCall>,
    /// Active in-progress `new Class(...)` argument buffers inside Tier 2.
    pub(crate) pending_news: Vec<PendingNew>,
    /// What `echo` wrote during one run of the interpreter loop, which the
    /// VM sends to the request's output when the loop hands back, before
    /// anything else can write (`Vm::write_fast_echo`).
    pub(crate) echo: Vec<u8>,
    /// Whether `echo` may collect output in this run: the VM sets it when
    /// a later write of the same bytes is the same as writing them now (see
    /// `EchoGate::allows`).
    pub(crate) echo_open: bool,
    /// Whether native code may go on with a loop that runs for longer than
    /// [`OFFER_AFTER`] rounds.
    pub(crate) offers: bool,
    /// Tier 2 stopped for this one.
    pub(crate) offered: Option<Offered>,
    /// The time slice ends early, to offer a loop.
    pub(crate) shortened: Option<crate::fast_tier::offers::Shortened>,
    /// The `foreach` loops that run in the frame Tier 2 is about to enter.
    pub(crate) loops: Vec<Waiting>,
}

/// The vacant slots of [`FastStack::heap`], and whether a release has to be
/// looked at first.
///
/// `DUE`: some live object has its destructor due. Tier 2 makes no such
/// object, so that holds for as long as it runs, and it has a copy for each
/// case, as the interpreter's loop does.
#[derive(Default)]
pub(crate) struct FreeSlots<const DUE: bool> {
    slots: Vec<u32>,
}

impl<const DUE: bool> FreeSlots<DUE> {
    #[inline(always)]
    pub(crate) fn pop(&mut self) -> Option<u32> {
        self.slots.pop()
    }

    #[inline(always)]
    pub(crate) fn push(&mut self, slot: u32) {
        self.slots.push(slot);
    }

    /// Whether releasing `value` would run PHP code: then the op leaves
    /// Tier 2, with nothing done, and the interpreter releases it.
    #[inline(always)]
    pub(crate) fn keeps(&self, value: &Option<Value>) -> bool {
        DUE && value.as_ref().is_some_and(Value::release_runs_code)
    }

    /// The same for a value in the heap.
    #[inline(always)]
    pub(crate) fn keeps_slot(&self, heap: &[Option<Value>], slot: u64) -> bool {
        DUE && heap
            .get(slot as usize)
            .is_some_and(|value| self.keeps(value))
    }
}

/// Reusable per-VM Tier-2 register and frame storage. Lazily boxed inside
/// `Vm::fast_stack` (`None` on every HTTP request and non-Tier-2 script).
pub(crate) struct FastStack<const DUE: bool = false> {
    pub(crate) tags: Vec<u8>,
    pub(crate) bits: Vec<u64>,
    pub(crate) heap: Vec<Option<Value>>,
    pub(crate) free_heap: FreeSlots<DUE>,
    pub(crate) frames: Vec<FastFrame>,
    /// The closures of the frames that keep theirs, the innermost last.
    pub(crate) closures: Vec<Shared<Object>>,
    /// Reusable flat raw-`i64` register stack for `int_rec::run_int_rec`.
    pub(crate) rec_regs: Vec<i64>,
    /// Reusable compact 8-byte call frames for `int_rec::run_int_rec`.
    pub(crate) rec_frames: Vec<RecFrame>,
    /// Bundled scratch buffers for list loops and buffered `Op::Echo`.
    pub(crate) scratch: FastScratch,
}

impl<const DUE: bool> FastStack<DUE> {
    pub(crate) fn new() -> Self {
        Self {
            tags: Vec::new(),
            bits: Vec::new(),
            heap: Vec::new(),
            free_heap: FreeSlots::default(),
            frames: Vec::new(),
            closures: Vec::new(),
            rec_regs: Vec::new(),
            rec_frames: Vec::new(),
            scratch: FastScratch {
                list_buf_i64: Vec::new(),
                list_buf_f64: Vec::new(),
                rec_stack: Vec::new(),
                pending_news: Vec::new(),
                echo: Vec::new(),
                echo_open: false,
                offers: false,
                offered: None,
                shortened: None,
                loops: Vec::new(),
            },
        }
    }

    /// Ensure `[base..base + WINDOW]` is addressable so fixed-array indexing
    /// needs zero bounds checks inside the hot dispatch loop.
    #[inline(always)]
    pub(crate) fn ensure_window(&mut self, base: usize) {
        let needed = base + WINDOW;
        if self.tags.len() < needed {
            self.grow_regs(needed);
        }
    }

    #[cold]
    #[inline(never)]
    fn grow_regs(&mut self, needed: usize) {
        let new_len = (needed + 1024).max(self.tags.len() * 2).max(4096);
        self.tags.resize(new_len, TAG_UNINIT);
        self.bits.resize(new_len, 0);
    }

    #[inline(always)]
    pub(crate) fn alloc_heap(&mut self, value: Value) -> u32 {
        if let Some(slot) = self.free_heap.pop() {
            self.heap[slot as usize] = Some(value);
            slot
        } else {
            let slot = self.heap.len() as u32;
            self.heap.push(Some(value));
            slot
        }
    }

    #[inline(always)]
    pub(crate) fn free_heap_slot_recycling(
        &mut self,
        idx: u32,
        classes: &mut crate::classes::ClassTable,
    ) {
        if let Some(entry) = self.heap.get_mut(idx as usize) {
            if let Some(old) = entry.take() {
                classes.recycle_object(old);
            }
            self.free_heap.push(idx);
        }
    }

    #[inline(always)]
    pub(crate) fn take_heap_slot(&mut self, idx: u32) -> Option<Value> {
        let val = self.heap.get_mut(idx as usize).and_then(Option::take);
        if val.is_some() {
            self.free_heap.push(idx);
        }
        val
    }

    /// The same storage for the other copy of Tier 2.
    #[inline]
    pub(crate) fn with_due<const NOW: bool>(self) -> FastStack<NOW> {
        FastStack {
            tags: self.tags,
            bits: self.bits,
            heap: self.heap,
            free_heap: FreeSlots {
                slots: self.free_heap.slots,
            },
            frames: self.frames,
            closures: self.closures,
            rec_regs: self.rec_regs,
            rec_frames: self.rec_frames,
            scratch: self.scratch,
        }
    }

    /// Clear all state after leaving `FastVm` (return or deopt).
    #[inline]
    pub(crate) fn reset(&mut self) {
        self.frames.clear();
        if !self.closures.is_empty() {
            self.closures.clear();
        }
        if !self.scratch.pending_news.is_empty() {
            self.scratch.pending_news.clear();
        }
        if !self.heap.is_empty() {
            self.heap.clear();
            self.free_heap.slots.clear();
        }
    }

    /// Load the registers of `function` from `Registers[vm_base..]` into
    /// `FastStack[0..]` by moving ownership out of `Registers`, and its running
    /// loops from [`FastScratch::loops`]. Returns whether any register holds a
    /// heap value. The other tags up to `clean` are made empty.
    #[inline]
    pub(crate) fn load_entry_from_vm(
        &mut self,
        registers: &mut Registers,
        vm_base: usize,
        function: &FastFunction,
    ) -> bool {
        self.ensure_window(0);
        let reg_count = function.bytecode_registers();
        self.tags[reg_count..function.clean as usize].fill(TAG_UNINIT);
        let mut has_heap = false;
        for r in 0..reg_count {
            match registers.take_defined(vm_base + r) {
                None => {
                    self.tags[r] = TAG_UNINIT;
                }
                Some(Value::Null) => {
                    self.tags[r] = TAG_NULL;
                    self.bits[r] = 0;
                }
                Some(Value::Boolean(b)) => {
                    self.tags[r] = TAG_BOOL;
                    self.bits[r] = u64::from(b.get());
                }
                Some(Value::Int(i)) => {
                    self.tags[r] = TAG_INT;
                    self.bits[r] = i as u64;
                }
                Some(Value::Double(f)) => {
                    self.tags[r] = TAG_FLOAT;
                    self.bits[r] = f.get().to_bits();
                }
                Some(other) => {
                    let idx = self.alloc_heap(other);
                    has_heap = true;
                    self.tags[r] = TAG_HEAP;
                    self.bits[r] = u64::from(idx);
                }
            }
        }
        has_heap | foreach::load_loops(self, function)
    }

    /// Write `reg_count` registers from `FastStack[fast_base..]` back into
    /// `Registers[vm_base..]`, consuming any heap handles.
    #[inline]
    pub(crate) fn store_frame_to_vm(
        &mut self,
        registers: &mut Registers,
        constants: &[Value],
        fast_base: usize,
        vm_base: usize,
        reg_count: usize,
    ) {
        for r in 0..reg_count {
            let tag = self.tags[fast_base + r];
            self.tags[fast_base + r] = TAG_UNINIT;
            match tag {
                TAG_UNINIT => {}
                TAG_NULL => registers.put(vm_base + r, Value::Null),
                TAG_BOOL => registers.put(vm_base + r, Value::Bool(self.bits[fast_base + r] != 0)),
                TAG_INT => registers.put(vm_base + r, Value::Int(self.bits[fast_base + r] as i64)),
                TAG_FLOAT => registers.put(
                    vm_base + r,
                    Value::Float(f64::from_bits(self.bits[fast_base + r])),
                ),
                TAG_CONST => {
                    if let Some(val) = constants.get(self.bits[fast_base + r] as usize) {
                        registers.put(vm_base + r, val.clone());
                    }
                }
                TAG_HEAP => {
                    let idx = self.bits[fast_base + r] as u32;
                    if let Some(value) = self.take_heap_slot(idx) {
                        registers.put(vm_base + r, value);
                    }
                }
                _ => {}
            }
        }
    }

    /// Release any remaining heap slots owned by `[fast_base..fast_base + reg_count]`,
    /// recycling dead plain objects back into `classes`.
    #[inline]
    pub(crate) fn release_frame_heap_recycling(
        &mut self,
        fast_base: usize,
        reg_count: usize,
        classes: &mut crate::classes::ClassTable,
    ) {
        for r in 0..reg_count {
            if self.tags[fast_base + r] == TAG_HEAP {
                let idx = self.bits[fast_base + r] as u32;
                self.free_heap_slot_recycling(idx, classes);
                self.tags[fast_base + r] = TAG_UNINIT;
            }
        }
    }

    /// Materialize one `(tag, bit)` into an owned `Value`, taking from `heap`
    /// when `TAG_HEAP` (for frame returns).
    #[inline]
    pub(crate) fn take_value(&mut self, tag: u8, bit: u64, constants: &[Value]) -> Option<Value> {
        match tag {
            TAG_NULL => Some(Value::Null),
            TAG_BOOL => Some(Value::Bool(bit != 0)),
            TAG_INT => Some(Value::Int(bit as i64)),
            TAG_FLOAT => Some(Value::Float(f64::from_bits(bit))),
            TAG_CONST => constants.get(bit as usize).cloned(),
            TAG_HEAP => self.take_heap_slot(bit as u32),
            _ => None,
        }
    }
}
