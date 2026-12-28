//! The contract between AOT 2.0 code and the runtime that hosts it.
//!
//! [`ABI_SOURCE`](super::ABI_SOURCE) supplies the value module when the
//! code-size tests compile the generated host on its own.
//!
//! Three rules keep generated bodies small:
//!
//! 1. Everything is `Copy`. A value is one `u64`, so no body contains a
//!    destructor call or an unwind path. Reference counts are explicit.
//! 2. A helper either does all of its work or declines *before* any effect
//!    ([`Aot2Res::DECLINED`], `false`). On a decline the body leaves at that
//!    instruction and the interpreter repeats it, which is how every warning,
//!    magic method, coercion and destructor keeps PHP's exact behaviour.
//! 3. What an exit needs to rebuild the interpreter's frame is static data
//!    ([`Aot2Site`]), not code. An exit site costs one constant and a jump.

#![allow(dead_code)]

/// The word representation used by the value heap.
pub use phera_value::val8::Val as Aot2Val;

/// What a helper answers: a value, or that it declined without any effect.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(transparent)]
pub struct Aot2Res(Aot2Val);

impl Aot2Res {
    pub const DECLINED: Self = Self(Aot2Val::DECLINED);

    #[inline(always)]
    pub const fn new(value: Aot2Val) -> Self {
        Self(value)
    }
    #[inline(always)]
    pub const fn declined(self) -> bool {
        self.0.0 == Self::DECLINED.0.0
    }
    /// The value; the caller has already tested [`Self::declined`].
    #[inline(always)]
    pub const fn val(self) -> Aot2Val {
        self.0
    }
}

/// What [`Aot2Runtime::compare`] answers when the comparison would warn or
/// call PHP code; 0 and 1 are false and true.
pub const COMPARE_DECLINED: u32 = 2;

/// `this` in a plain function. A static method gets its called class's id
/// instead, with [`ShadowFrame::STATIC_CLASS`] set in its frames.
pub const NO_THIS: u32 = u32::MAX;

/// What [`Aot2Runtime::class_of`] answers for a value that is no object, or
/// an object of a class outside the closed world.
pub const NO_CLASS: u32 = u32::MAX;

/// On a class operand: the rest is a dense class number, of a class that is
/// loaded (`self`, `static`). Without it, the number is a symbol's.
pub const DENSE_CLASS: u32 = 1 << 31;

/// One activation as a trace or the interpreter sees it.
///
/// A body pushes one only around a call that can throw or look at the call
/// stack. Returning normally just pops it: no register window, nothing to
/// release.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(C)]
pub struct ShadowFrame {
    /// Dense program-wide function number.
    pub func_id: u32,
    pub this_handle: u32,
    /// The instruction the frame stands at, as an original bytecode index.
    pub resume_pc: u32,
    pub flags: u32,
}

const _: () = assert!(size_of::<ShadowFrame>() == 16);

impl ShadowFrame {
    /// The call at `resume_pc` was made and has not returned. When it does,
    /// its value goes to that instruction's destination and execution
    /// continues behind the call.
    pub const AWAIT_RESULT: u32 = 1;
    /// An exception is pending and unwinding has reached `resume_pc`.
    pub const PENDING_EXCEPTION: u32 = 1 << 1;
    /// The instruction at `resume_pc` produced [`DeoptFrame::result`] and
    /// still has to store it: a call that returned, or an `IterNext` with its
    /// element. Either the old value it replaces, or a receiver the call was
    /// the last to use, has a destructor to run.
    pub const RESULT_READY: u32 = 1 << 2;
    /// `this_handle` is the called class of a static method.
    pub const STATIC_CLASS: u32 = 1 << 3;
    /// The function of a closure object, which the runtime entered and holds.
    pub const CLOSURE: u32 = 1 << 4;
    /// In the bits from here on: one more than the number of arguments of a
    /// call that spreads an array.
    pub const SENT_SHIFT: u32 = 16;
}

/// The function around a closure expression is a static method.
pub const STATIC_AROUND: u32 = 1;
/// `static function` or `static fn`.
pub const STATIC_CLOSURE: u32 = 2;

/// How a body ends. There is no landing pad: an exception is a return value.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Aot2Exit {
    Return(Aot2Val),
    /// The runtime holds the exception.
    Exception,
    /// The body handed its frame to the interpreter, or, when `pc` is
    /// [`Aot2Exit::NO_EFFECT`], a call was refused before it did anything.
    Deopt {
        pc: u32,
    },
}

const _: () = assert!(size_of::<Aot2Exit>() == 16 && !std::mem::needs_drop::<Aot2Exit>());

impl Aot2Exit {
    pub const NO_EFFECT: u32 = u32::MAX;
    pub const DECLINED: Self = Self::Deopt {
        pc: Self::NO_EFFECT,
    };
}

/// The most slots a function can have.
pub const MAX_SLOTS: usize = 256;

/// The most arguments a call from a body has: [`Aot2Site::take`] has a bit
/// for each.
pub const MAX_ARGUMENTS: usize = u16::BITS as usize;

/// A set of compact slots, one bit for each.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub struct SlotMask([u64; MAX_SLOTS / 64]);

impl SlotMask {
    pub const EMPTY: Self = Self([0; MAX_SLOTS / 64]);

    /// The slots below 64, which is all of them in most functions.
    pub const fn low(bits: u64) -> Self {
        Self([bits, 0, 0, 0])
    }

    pub const fn words(words: [u64; MAX_SLOTS / 64]) -> Self {
        Self(words)
    }

    pub const fn has(&self, slot: usize) -> bool {
        self.0[slot / 64] >> (slot % 64) & 1 != 0
    }

    pub const fn insert(&mut self, slot: usize) {
        self.0[slot / 64] |= 1 << (slot % 64);
    }

    pub fn is_empty(&self) -> bool {
        *self == Self::EMPTY
    }

    pub fn without(self, other: Self) -> Self {
        Self(std::array::from_fn(|word| self.0[word] & !other.0[word]))
    }

    pub fn iter(self) -> impl Iterator<Item = usize> {
        self.0.into_iter().enumerate().flat_map(|(word, bits)| {
            let mut rest = bits;
            std::iter::from_fn(move || {
                let slot = word * 64 + rest.trailing_zeros() as usize;
                let found = rest != 0;
                rest &= rest.wrapping_sub(1);
                found.then_some(slot)
            })
        })
    }

    /// As generated code writes it.
    pub fn text(&self) -> String {
        match self.0 {
            [low, 0, 0, 0] => format!("SlotMask::low({low:#x})"),
            words => format!("SlotMask::words({words:#x?})").replace(['\n', ' '], ""),
        }
    }
}

/// Which compact slots hold which kind of content, one bit per slot. A slot
/// in none of the sets is empty.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub struct RepSet {
    pub boxed: SlotMask,
    pub int: SlotMask,
    pub boolean: SlotMask,
    pub float: SlotMask,
    /// Slots that stand for a string constant, which the body never loaded.
    pub literals: &'static [(u16, u32)],
}

/// A bare register's content, for a trace or a rebuilt frame.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum SlotValue {
    Empty,
    Boxed(Aot2Val),
    Int(i64),
}

impl RepSet {
    pub const fn read(&self, slot: usize, raw: Aot2Val) -> SlotValue {
        if self.boxed.has(slot) {
            SlotValue::Boxed(raw)
        } else if self.int.has(slot) {
            SlotValue::Int(raw.to_raw_int())
        } else if self.boolean.has(slot) {
            SlotValue::Boxed(Aot2Val::bool(raw.to_raw_bool()))
        } else if self.float.has(slot) {
            SlotValue::Boxed(Aot2Val::float(raw.to_raw_float()))
        } else {
            SlotValue::Empty
        }
    }
}

/// Where an argument or receiver of a call under construction is kept.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PendingValue {
    None,
    /// Still in this register, which keeps it: the call gets a copy.
    Copy(u16),
    /// Still in this register, which gives it up.
    Move(u16),
    /// In a slot of its own, numbered after the registers and the iterators.
    Slot(u16),
    Constant(u32),
}

/// A call whose `Init...` or `New` ran before an exit and whose `Call` had
/// not finished. The interpreter repeats the lookup at `init_pc` and then the
/// sends that follow it, with these values. The body either proved that the
/// lookup succeeds, or nothing since then had an effect. A register that may
/// be bound to a reference parameter is named as a register, or its slot has
/// the reference.
/// For `New` the object exists already and is the receiver.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct PendingCall {
    pub init_pc: u32,
    pub receiver: PendingValue,
    pub args: &'static [PendingValue],
}

/// Everything an exit or a slow call at one place needs to know.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Aot2Site {
    pub pc: u32,
    /// The symbol, name or function a slow call at this place is for.
    pub callee: u32,
    /// `ShadowFrame` flags that hold here, and [`Self::HANDLED`].
    pub flags: u16,
    /// Bit `i`: argument `i` is moved into the call, not copied.
    pub take: u16,
    /// Index into [`Aot2Fn::reps`].
    pub reps: u16,
    /// Index into [`Aot2Fn::pending`].
    pub pending: u16,
    /// Slots that own a counted value before the instruction runs.
    pub rc_mask: SlotMask,
    /// Slots the instruction empties once it has taken effect.
    pub taken: SlotMask,
}

impl Aot2Site {
    /// An exception thrown here reaches a `finally` of this function, which
    /// the interpreter runs.
    pub const HANDLED: u32 = 1 << 4;

    /// With the number of a function in `callee`: it is a static method, so
    /// its `this` is a class.
    pub const STATIC_CALLEE: u32 = 1 << 31;

    #[allow(clippy::too_many_arguments)]
    pub const fn new(
        pc: u32,
        callee: u32,
        flags: u16,
        take: u16,
        reps: u16,
        pending: u16,
        rc_mask: SlotMask,
        taken: SlotMask,
    ) -> Self {
        Self {
            pc,
            callee,
            flags,
            take,
            reps,
            pending,
            rc_mask,
            taken,
        }
    }
}

/// In [`Aot2Fn::slots`]: the slot has the PHP reference this register is, or
/// nothing when the register has a value of its own.
pub const CELL: u16 = 1 << 15;

/// The static side of one compiled function.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Aot2Fn {
    pub func_id: u32,
    /// `STATIC_CLASS` or zero, for every frame of this function.
    pub frame_flags: u32,
    pub params: u16,
    /// The register (or extra slot) behind each compact slot.
    pub slots: &'static [u16],
    pub sites: &'static [Aot2Site],
    pub reps: &'static [RepSet],
    pub pending: &'static [&'static [PendingCall]],
    /// Registers that hold a copy of a static variable, by its number. The
    /// interpreter gets the variable itself.
    pub statics: &'static [(u16, u16)],
}

/// A frame for the interpreter. Every counted value in it is owned by it.
#[derive(Clone, Copy, Debug)]
pub struct DeoptFrame<'a> {
    pub frame: ShadowFrame,
    /// Register and content; a register that is not listed is empty.
    pub regs: &'a [(u16, Aot2Val)],
    /// With `RESULT_READY`: what the call returned.
    pub result: Aot2Val,
    /// Outermost first. With `AWAIT_RESULT`, a call started by the
    /// instructions before `resume_pc` is still listed, as the last one.
    pub pending: &'static [PendingCall],
    /// See [`Aot2Fn::statics`].
    pub statics: &'static [(u16, u16)],
}

/// The parameters of a waiting frame, as bare registers. A runtime reads
/// them only when a trace is built.
#[derive(Clone, Copy, Debug)]
pub struct ShadowParams<'a> {
    pub regs: &'a [Aot2Val],
    pub reps: &'static RepSet,
}

/// One step from a value to a value inside it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PathStep {
    /// A declared property slot of an object.
    Slot(u32),
    /// The element with a string constant as its key.
    Literal(u32),
    /// The element at an integer.
    Index(i64),
    /// The element with a computed key.
    Key(Aot2Val),
}

/// Each kind of step is a type, so that a path's shape is known where a
/// runtime is compiled: it walks `$this->items['app'][$key]` as one borrow
/// instead of making a value of every step.
pub trait Aot2Step: Copy {
    fn step(self) -> PathStep;
}

macro_rules! steps {
    ($($name:ident($ty:ty) => $kind:ident;)*) => {$(
        #[derive(Clone, Copy, Debug)]
        pub struct $name(pub $ty);
        impl Aot2Step for $name {
            #[inline(always)]
            fn step(self) -> PathStep {
                PathStep::$kind(self.0)
            }
        }
    )*};
}
steps! {
    Slot(u32) => Slot;
    Lit(u32) => Literal;
    At(i64) => Index;
    Key(Aot2Val) => Key;
}

/// Steps in the order they are taken: `(Slot(0), (Lit(3), ()))`.
pub trait Aot2Path: Copy {
    type Rest: Aot2Path;
    fn split(self) -> Option<(PathStep, Self::Rest)>;
}

impl Aot2Path for () {
    type Rest = ();
    #[inline(always)]
    fn split(self) -> Option<(PathStep, ())> {
        None
    }
}

impl<S: Aot2Step, P: Aot2Path> Aot2Path for (S, P) {
    type Rest = P;
    #[inline(always)]
    fn split(self) -> Option<(PathStep, P)> {
        Some((self.0.step(), self.1))
    }
}

/// Takes a path one value at a time. `own`: the answer has a reference.
#[inline(never)]
pub fn walk_steps<R: Aot2Runtime, P: Aot2Path>(
    rt: &mut R,
    base: Aot2Val,
    path: P,
    mode: u32,
    own: bool,
) -> Aot2Res {
    let Some((step, rest)) = path.split() else {
        if own && base.is_rc() {
            rt.inc_ref(base);
        }
        return Aot2Res::new(base);
    };
    let found = match step {
        PathStep::Slot(slot) => rt.peek_prop_slot(base.handle(), slot),
        PathStep::Literal(constant) => {
            let key = rt.constant(constant);
            rt.peek_dim(base, key, mode)
        }
        PathStep::Index(index) => match Aot2Val::int48(index) {
            Some(key) => rt.peek_dim(base, key, mode),
            None => return Aot2Res::DECLINED,
        },
        PathStep::Key(key) => rt.peek_dim(base, key, mode),
    };
    if found.declined() {
        return found;
    }
    walk_steps(rt, found.val(), rest, mode, own)
}

/// What a runtime may do with a body that has just handed over its frame.
///
/// ```text
/// body A ──enter, call──> body B ──decline──> deopt(B)
///                                            └─ finish_left: B ends in the
///                                               interpreter, A goes on
/// ```
///
/// A body whose caller announced itself on the shadow stack does not have
/// to take that caller with it: the interpreter can finish the body on top
/// of the caller's frame and hand the caller the result, as it does for a
/// slow call. Only the body that left then runs interpreted.
pub trait Aot2Finish {
    /// Called by [`deopt`] after [`Aot2Runtime::materialize`] handed over
    /// the frame of function `func_id`. `Some`: the runtime ran the rest of
    /// the body, and this is how it ended. `None`: the body leaves, and its
    /// caller hands over its own frame in turn.
    #[inline(always)]
    fn finish_left(&mut self, func_id: u32) -> Option<Aot2Exit> {
        let _ = func_id;
        None
    }
}

/// What generated code asks of the runtime.
///
/// Numbers are dense program-wide indices: constants, names, symbols and
/// types are numbered unit after unit (`ProgramLayout`), functions and
/// classes as in `ProgramFacts`. A `class` operand is a symbol's number, or a
/// class's with [`DENSE_CLASS`]. `func` is the running function, whose class
/// decides what is visible.
///
/// Unless a method says otherwise, arguments are borrowed, a returned
/// counted value is owned by the caller, and `this` is a live object.
///
/// A method that can decline must do so before any effect when the operation
/// would emit a diagnostic, throw, coerce, or run PHP code: a magic method, a
/// property hook, the initializer of a lazy object, a destructor.
pub trait Aot2Runtime: Aot2Finish {
    // Ownership. `value.is_rc()` holds for both of the first two.
    fn inc_ref(&mut self, value: Aot2Val);
    /// Gives up one reference. `false`, with nothing done, when that would
    /// run PHP code.
    #[must_use]
    fn dec_ref(&mut self, value: Aot2Val) -> bool;
    /// Gives up every register whose bit is set, in ascending order, or none
    /// of them when that would run PHP code.
    #[must_use]
    fn release_rc_mask(&mut self, regs: &[Aot2Val], rc_mask: SlotMask) -> bool;
    /// A counted box for an integer outside 48 bits.
    fn box_wide_int(&mut self, value: i64) -> Aot2Val;
    fn wide_int(&mut self, value: Aot2Val) -> i64;
    /// As `wide_int`, giving up the reference.
    fn take_wide_int(&mut self, value: Aot2Val) -> i64;

    /// An unqualified call in a namespace is about to run for the first time,
    /// or again: one of [`crate::aot2::fallback_sites`] by its number.
    fn passes(&mut self, site: u32);

    // Types.
    /// The bits of `phera_bytecode::TypeMask`; zero for a resource.
    fn type_mask(&mut self, value: Aot2Val) -> u32;
    fn class_of(&mut self, value: Aot2Val) -> u32;
    fn instance_of(&mut self, value: Aot2Val, class: u32) -> bool;
    /// `$value instanceof $class`. Declines unless the class is a string or
    /// an object.
    fn instance_of_value(&mut self, value: Aot2Val, class: Aot2Val) -> Aot2Res;
    /// `instance_of` for the pending exception of a `catch`.
    fn catch_matches(&mut self, exception: Aot2Val, class: u32) -> bool {
        self.instance_of(exception, class)
    }
    /// Whether the value satisfies a declared type as it is. The type does not
    /// mention `self`, `parent` or `static`.
    fn type_matches(&mut self, value: Aot2Val, type_id: u32) -> bool;

    // Constants. A string constant is never counted.
    fn constant(&mut self, constant: u32) -> Aot2Val;
    fn named_constant(&mut self, symbol: u32) -> Aot2Res;
    /// The array a variadic parameter gets. The bits of `take` mark the
    /// arguments whose references go into it.
    fn collect(&mut self, args: &[Aot2Val], take: u32) -> Aot2Val;
    /// Whether `assert()` does not even evaluate its condition.
    fn assertions_off(&mut self) -> bool;
    fn class_constant(&mut self, class: u32, name: u32, func: u32) -> Aot2Res;
    /// `$class::NAME` of a class name or an object; not for `class`.
    fn class_constant_of(&mut self, class: Aot2Val, name: u32, func: u32) -> Aot2Res;
    /// `static $x` of the running function, which only ever reads it.
    /// Declines until its initializer has run.
    fn static_variable(&mut self, func: u32, variable: u32) -> Aot2Res;
    /// The string [`Self::join`] kept for this instruction, or `UNDEF`.
    fn joined(&mut self, func: u32, pc: u32) -> Aot2Val;
    /// Keeps a string made of constants for the rest of the request. Takes
    /// the reference; what it answers is not counted.
    fn join(&mut self, func: u32, pc: u32, text: Aot2Val) -> Aot2Val;
    /// `Name::class` of a class the program names, which need not exist.
    fn symbol_name(&mut self, symbol: u32) -> Aot2Val;
    /// `static::class`: the name of a dense class.
    fn class_name(&mut self, class: u32) -> Aot2Val;
    /// `$this` as a value. Borrowed.
    fn this_value(&mut self, this: u32) -> Aot2Val;

    // Declared property slots, in root-first order. All decline on an
    // uninitialized slot, a lazy object and a hooked property.
    fn read_prop_slot(&mut self, this: u32, slot: u32) -> Aot2Res;
    /// As `read_prop_slot`, without a reference of its own.
    fn peek_prop_slot(&mut self, this: u32, slot: u32) -> Aot2Res;
    /// Stores a new reference. The value already has the declared type.
    #[must_use]
    fn write_prop_slot(&mut self, this: u32, slot: u32, value: Aot2Val) -> bool;
    /// `$this->p .= $value`, in place when the string is not shared.
    #[must_use]
    fn append_prop_slot(&mut self, this: u32, slot: u32, value: Aot2Val) -> bool;
    /// `array_pop($this->p)`: a built-in function of
    /// [`crate::aot2::CHANGES_ARRAYS`] on the array in a slot, with the
    /// arguments behind the first. Declines before any effect.
    fn change_prop_slot(
        &mut self,
        symbol: u32,
        this: u32,
        slot: u32,
        args: &[Aot2Val],
        take: u32,
    ) -> Aot2Res;
    /// `$this->p[k1][k2] = $value`. An `UNDEF` key appends. Declines unless
    /// the slot holds an array.
    #[must_use]
    fn write_prop_path(&mut self, this: u32, slot: u32, keys: &[Aot2Val], value: Aot2Val) -> bool;
    #[must_use]
    fn unset_prop_path(&mut self, this: u32, slot: u32, keys: &[Aot2Val]) -> bool;

    // Properties found by name, in the scope of the running function. `mode`
    // is a `FetchMode`: with `Quiet`, `Isset` and `Empty` what is missing
    // reads as null, as it does on a null or unassigned base.
    /// Borrowed.
    fn peek_prop(&mut self, object: Aot2Val, name: u32, mode: u32, func: u32) -> Aot2Res;
    #[must_use]
    fn write_prop(&mut self, object: Aot2Val, name: u32, value: Aot2Val, func: u32) -> bool;
    /// `$object->{$name}` with a computed name, as [`Self::peek_prop`].
    fn peek_prop_of(&mut self, object: Aot2Val, name: Aot2Val, mode: u32, func: u32) -> Aot2Res;
    fn static_prop(&mut self, class: u32, name: u32, func: u32) -> Aot2Res;
    /// The value of a static property, borrowed as a `peek_*` answer is.
    fn peek_static_prop(&mut self, class: u32, name: u32, func: u32) -> Aot2Res;
    #[must_use]
    fn write_static_prop(&mut self, class: u32, name: u32, value: Aot2Val, func: u32) -> bool;

    // Arrays. The array passed to a writing method is consumed, and the
    // answer takes its place, unless the method declines.
    fn dim(&mut self, base: Aot2Val, key: Aot2Val, mode: u32) -> Aot2Res;
    /// As `dim`, without a reference of its own.
    fn peek_dim(&mut self, base: Aot2Val, key: Aot2Val, mode: u32) -> Aot2Res;
    /// `$text[$index]` of a string: a string in the word itself.
    fn byte_at(&mut self, text: Aot2Val, index: i64, mode: u32) -> Aot2Res;
    fn strlen(&mut self, text: Aot2Val) -> i64;
    /// `count()` of an array.
    fn count(&mut self, array: Aot2Val) -> i64;
    /// `array_key_exists($key, $array)` of an array and a plain key.
    fn key_exists(&mut self, array: Aot2Val, key: Aot2Val) -> Aot2Res;

    // A path as one operation. Every step reads as the method for it above
    // does, and declines where that does.
    /// The value at the end, with a reference.
    #[inline(always)]
    fn read_path<P: Aot2Path>(&mut self, base: Aot2Val, path: P, mode: u32) -> Aot2Res
    where
        Self: Sized,
    {
        walk_steps(self, base, path, mode, true)
    }
    /// The same, borrowed.
    #[inline(always)]
    fn peek_path<P: Aot2Path>(&mut self, base: Aot2Val, path: P, mode: u32) -> Aot2Res
    where
        Self: Sized,
    {
        walk_steps(self, base, path, mode, false)
    }
    /// Whether it is null: 0, 1 or [`COMPARE_DECLINED`].
    #[inline(always)]
    fn is_null_path<P: Aot2Path>(&mut self, base: Aot2Val, path: P, mode: u32) -> u32
    where
        Self: Sized,
    {
        let found = self.peek_path(base, path, mode);
        if found.declined() {
            return COMPARE_DECLINED;
        }
        found.val().is_null().into()
    }
    /// Whether it is true, answered as above. NaN declines: PHP warns.
    #[inline(always)]
    fn truthy_path<P: Aot2Path>(&mut self, base: Aot2Val, path: P, mode: u32) -> u32
    where
        Self: Sized,
    {
        let found = self.peek_path(base, path, mode);
        if found.declined() || found.val().is_nan() {
            return COMPARE_DECLINED;
        }
        truthy(self, found.val()).into()
    }
    /// Whether it is the string constant `constant`, answered as above.
    #[inline(always)]
    fn is_literal_path<P: Aot2Path>(
        &mut self,
        base: Aot2Val,
        path: P,
        mode: u32,
        constant: u32,
    ) -> u32
    where
        Self: Sized,
    {
        let other = self.constant(constant);
        self.same_path(base, path, mode, other)
    }
    /// Whether it is identical to `other`, answered as above.
    #[inline(always)]
    fn same_path<P: Aot2Path>(&mut self, base: Aot2Val, path: P, mode: u32, other: Aot2Val) -> u32
    where
        Self: Sized,
    {
        let found = self.peek_path(base, path, mode);
        if found.declined() {
            return COMPARE_DECLINED;
        }
        identical(self, found.val(), other).into()
    }
    /// `in_array($needle, [...], $strict)` of a literal array of strings.
    fn in_literal(&mut self, haystack: Aot2Val, needle: Aot2Val, strict: bool) -> Aot2Res;
    fn new_array(&mut self, capacity: u32) -> Aot2Val;
    /// An empty array that is about to get this many elements with keys.
    fn new_map(&mut self, entries: u32) -> Aot2Val;
    fn array_push(&mut self, array: Aot2Val, value: Aot2Val) -> Aot2Res;
    fn array_set(&mut self, array: Aot2Val, key: Aot2Val, value: Aot2Val) -> Aot2Res;
    /// Gives the element at `position` of an array literal its value.
    fn array_fill(&mut self, array: Aot2Val, position: usize, value: Aot2Val) -> Aot2Res;
    /// `$local[k1][k2] = $value`; an `UNDEF` key appends, an `UNDEF` or null
    /// base becomes an array. `value` may be `base` itself.
    fn write_dims(&mut self, base: Aot2Val, keys: &[Aot2Val], value: Aot2Val) -> Aot2Res;
    fn unset_dims(&mut self, base: Aot2Val, keys: &[Aot2Val]) -> Aot2Res;
    /// The object of a closure expression in the function `func`, whose
    /// `this` this is. The captured values are borrowed, `UNDEF` for a
    /// variable without one. `flags`: [`STATIC_AROUND`] and
    /// [`STATIC_CLOSURE`].
    fn make_closure(
        &mut self,
        function: u32,
        place: (u32, u32),
        flags: u32,
        captures: &[Aot2Val],
    ) -> Aot2Res;
    /// A counted iterator over an array. Anything else declines.
    fn iter_start(&mut self, subject: Aot2Val) -> Aot2Res;
    /// The next element, or `UNDEF` at the end.
    fn iter_next(&mut self, iterator: Aot2Val) -> Aot2Val;
    /// The key of the element `iter_next` answered last.
    fn iter_key(&mut self, iterator: Aot2Val) -> Aot2Val;

    // Variables that are PHP references. `cell` is the word of one.
    /// A new reference with this value, which it takes, or null.
    fn new_cell(&mut self, value: Aot2Val) -> Aot2Val;
    /// The value in it, with a reference of its own.
    fn load_cell(&mut self, cell: Aot2Val) -> Aot2Val;
    /// Replaces the value, taking `value`.
    fn store_cell(&mut self, cell: Aot2Val, value: Aot2Val);
    /// Whether [`Self::store_cell`] is not all there is to an assignment: a
    /// typed property shares the reference, or the old value has a
    /// destructor.
    fn guards_cell(&mut self, cell: Aot2Val) -> bool;
    /// `$variable[k1][k2] = $value`, as [`Self::write_dims`].
    #[must_use]
    fn write_cell(&mut self, cell: Aot2Val, keys: &[Aot2Val], value: Aot2Val) -> bool;
    #[must_use]
    fn unset_cell(&mut self, cell: Aot2Val, keys: &[Aot2Val]) -> bool;
    /// `$variable .= $value`.
    #[must_use]
    fn append_cell(&mut self, cell: Aot2Val, value: Aot2Val) -> bool;

    // Operators, with the numbers of `BinaryOp`, `UnaryOp`, `CastKind` and
    // the bits of `WordOp`'s `BuiltinUnary` field. An object as operand of an
    // arithmetic operator declines: an extension may overload it.
    fn binary(&mut self, op: u32, lhs: Aot2Val, rhs: Aot2Val) -> Aot2Res;
    fn unary(&mut self, op: u32, value: Aot2Val) -> Aot2Res;
    fn cast(&mut self, kind: u32, value: Aot2Val) -> Aot2Res;
    /// Declines for anything but an integer or a float.
    fn inc_dec(&mut self, value: Aot2Val, delta: i32) -> Aot2Res;
    /// 0, 1 or [`COMPARE_DECLINED`].
    fn compare(&mut self, op: u32, lhs: Aot2Val, rhs: Aot2Val) -> u32;
    fn identical(&mut self, lhs: Aot2Val, rhs: Aot2Val) -> bool;
    /// Whether a value is the string constant `constant`. `short`: the
    /// constant would fit in a word, whose text the value was compared with.
    #[inline(always)]
    fn is_text(&mut self, value: Aot2Val, constant: u32, short: bool) -> bool {
        let _ = short;
        let constant = self.constant(constant);
        self.identical(value, constant)
    }
    fn truthy(&mut self, value: Aot2Val) -> bool;
    fn concat(&mut self, lhs: Aot2Val, rhs: Aot2Val) -> Aot2Res;
    /// `$target .= $value`: consumes `target` unless it declines.
    fn append(&mut self, target: Aot2Val, value: Aot2Val) -> Aot2Res;
    fn builtin_unary(&mut self, op: u32, value: Aot2Val) -> Aot2Res;

    // Natives from the runtime's dense frameless table. Bit `i` of `take`
    // moves argument `i` into the call. Declines when the native would fail
    // or warn, or when releasing a moved argument would run PHP code.
    fn call_frameless_0(&mut self, native: u32) -> Aot2Res;
    fn call_frameless_1(&mut self, native: u32, a: Aot2Val, take: u32) -> Aot2Res;
    fn call_frameless_2(&mut self, native: u32, a: Aot2Val, b: Aot2Val, take: u32) -> Aot2Res;
    fn call_frameless_3(
        &mut self,
        native: u32,
        a: Aot2Val,
        b: Aot2Val,
        c: Aot2Val,
        take: u32,
    ) -> Aot2Res;

    // Calls through the runtime's own lookup. The caller's frame is on the
    // shadow stack. An argument whose bit in `take` is set is moved unless
    // the answer is `DECLINED`; the others are copied. The answers:
    // `Return`, `Exception`, `DECLINED` before any effect, or `Deopt` with
    // another `pc` when the callee now runs, or waits, in the interpreter.
    // An argument that is a reference is one for a by-reference parameter,
    // which declines anything else.
    fn call_method_slow(
        &mut self,
        receiver: Aot2Val,
        name: u32,
        args: &[Aot2Val],
        take: u32,
    ) -> Aot2Exit;
    /// `$receiver->{$name}(...)`.
    fn call_named_slow(
        &mut self,
        receiver: Aot2Val,
        name: Aot2Val,
        args: &[Aot2Val],
        take: u32,
    ) -> Aot2Exit;
    /// Attempt a native that cannot inspect the caller. A miss leaves
    /// ownership, outputs and diagnostics untouched for the framed call.
    #[inline]
    fn try_quiet_function(
        &mut self,
        _symbol: u32,
        _args: &[Aot2Val],
        _take: u32,
    ) -> Option<Aot2Exit> {
        None
    }
    #[inline]
    fn try_quiet_output(
        &mut self,
        _symbol: u32,
        _args: &mut [Aot2Val],
        _take: u32,
        _refs: u32,
    ) -> Option<Aot2Exit> {
        None
    }
    fn call_function_slow(&mut self, symbol: u32, args: &[Aot2Val], take: u32) -> Aot2Exit;
    /// A PHP function by its dense number, with `this` as for a body.
    fn call_body_slow(&mut self, func_id: u32, this: u32, args: &[Aot2Val], take: u32) -> Aot2Exit;
    fn call_static_slow(
        &mut self,
        class: u32,
        method_symbol: u32,
        this: u32,
        args: &[Aot2Val],
        take: u32,
    ) -> Aot2Exit;
    fn call_value_slow(&mut self, callee: Aot2Val, args: &[Aot2Val], take: u32) -> Aot2Exit;
    /// Runs the constructor, if any, of an object `instantiate` made. The
    /// returned value is null. A constructor that throws keeps the object's
    /// destructor from running.
    fn construct_slow(&mut self, object: Aot2Val, args: &[Aot2Val], take: u32) -> Aot2Exit;
    /// A native with by-reference parameters (`preg_match($p, $s, $m)`). Bit
    /// `i` of `refs`: `args[i]` is a local the native may replace; it is
    /// moved in and its new value moved back, even on an exception or
    /// suspension. Only `DECLINED` leaves the original arguments untouched.
    /// A diagnostic can suspend after the native consumed its arguments.
    fn call_function_refs(
        &mut self,
        symbol: u32,
        args: &mut [Aot2Val],
        take: u32,
        refs: u32,
    ) -> Aot2Exit;
    /// Runs the instructions from the waiting frame's position up to `end` in
    /// the interpreter, with the registers `slots` of that frame. The first
    /// `written` of `regs` are moved in and their new values moved back,
    /// whatever the answer; the rest are borrowed. A register may come back
    /// `UNDEF`. The answers: `Return` of null, `Exception`, or `Deopt` when
    /// the interpreter has to go on from where it stopped.
    fn interpret(
        &mut self,
        end: u32,
        written: usize,
        slots: &[u16],
        regs: &mut [Aot2Val],
    ) -> Aot2Exit;
    /// The lookups PHP does before it evaluates arguments. `false` when one
    /// would fail, autoload, or find a by-reference parameter.
    #[must_use]
    fn can_call_method(&mut self, receiver: Aot2Val, name: u32, func: u32) -> bool;
    #[must_use]
    fn can_call_named(&mut self, receiver: Aot2Val, name: Aot2Val, func: u32) -> bool;
    /// `...$source` as the last arguments of the call that comes next: new
    /// references to the elements, stored from `args[first]` on. The answer is
    /// the number of arguments, or `None` when PHP would do more than that.
    fn spread(&mut self, source: Aot2Val, args: &mut [Aot2Val], first: usize) -> Option<usize>;
    #[must_use]
    fn can_call_function(&mut self, symbol: u32) -> bool;
    #[must_use]
    fn can_call_static(&mut self, class: u32, method_symbol: u32, func: u32) -> bool;
    /// Whether PHP would find a class of the program without its autoloader.
    #[must_use]
    fn class_loaded(&mut self, class: u32) -> bool;
    #[must_use]
    fn can_call_value(&mut self, callee: Aot2Val) -> bool;
    /// Whether an unqualified name still means the built-in function.
    #[must_use]
    fn is_builtin(&mut self, symbol: u32) -> bool;
    /// `clone $object`, with its `__clone`. The caller's frame is on the
    /// shadow stack; the answers are those of the slow calls.
    fn clone_object(&mut self, object: Aot2Val) -> Aot2Exit;
    /// A new object with its declared defaults, when the running function may
    /// call its constructor and that takes no reference. The caller's frame is
    /// on the shadow stack when the class may be a throwable, which keeps a
    /// trace from where it was made.
    fn instantiate(&mut self, class: u32, func: u32) -> Aot2Res;
    /// A compiled constructor threw: the object must not be destructed.
    fn constructor_failed(&mut self, object: Aot2Val);

    // Frames and control.
    /// `false` when the native stack is deep enough.
    #[must_use]
    fn push_shadow(&mut self, frame: ShadowFrame, params: ShadowParams<'_>) -> bool;
    fn pop_shadow(&mut self);
    /// Makes a throwable pending. `false` for a value that cannot be thrown.
    #[must_use]
    fn throw(&mut self, value: Aot2Val) -> bool;
    /// The pending exception, which is then no longer pending.
    fn take_exception(&mut self) -> Aot2Val;
    #[must_use]
    fn echo(&mut self, value: Aot2Val) -> bool;
    /// Polled on every loop back edge: a timeout or a task switch.
    #[inline(always)]
    fn interrupted(&mut self) -> bool {
        false
    }
    /// Takes over an activation. Frames arrive innermost first: a body that
    /// sees its callee deoptimize hands over its own frame and returns.
    fn materialize(&mut self, frame: DeoptFrame<'_>);

    /// Counts a call of body `func_id`, whose callers wait on the shadow
    /// stack, and tells whether it was switched off for leaving on nearly
    /// every call. A direct call of it then goes through
    /// [`Self::call_body_slow`], as a call from the interpreter would.
    #[inline(always)]
    fn is_switched_off(&mut self, _func_id: u32) -> bool {
        false
    }
}

/// The arguments a direct call passed: a missing optional one is `UNDEF`,
/// and only trailing ones can be missing.
#[inline(always)]
pub fn passed(args: &[Aot2Val]) -> &[Aot2Val] {
    let count = args
        .iter()
        .rposition(|arg| !arg.is_undef())
        .map_or(0, |at| at + 1);
    &args[..count]
}

/// A switched-off body called directly runs in the interpreter, called by
/// the waiting caller. `None` when the runtime refused before any effect:
/// the body then runs compiled after all. Out of line: the body only tests.
#[cold]
#[inline(never)]
pub fn enter_off<R: Aot2Runtime>(
    rt: &mut R,
    f: &'static Aot2Fn,
    this: u32,
    args: &[Aot2Val],
) -> Option<Aot2Exit> {
    let args = passed(args);
    let callee = match f.frame_flags & ShadowFrame::STATIC_CLASS {
        0 => f.func_id,
        _ => f.func_id | Aot2Site::STATIC_CALLEE,
    };
    let take = (1u32 << args.len()) - 1;
    match rt.call_body_slow(callee, this, args, take) {
        Aot2Exit::DECLINED => None,
        exit => Some(exit),
    }
}

/// A new reference to `value`.
#[inline(always)]
pub fn own<R: Aot2Runtime>(rt: &mut R, value: Aot2Val) -> Aot2Val {
    if value.is_rc() {
        rt.inc_ref(value);
    }
    value
}

/// Gives up a value whose release cannot run PHP code.
#[inline(always)]
pub fn drop_ref<R: Aot2Runtime>(rt: &mut R, value: Aot2Val) {
    if value.is_rc() {
        let _done = rt.dec_ref(value);
        debug_assert!(_done, "a plain value has no destructor");
    }
}

/// Whether a reference could be given up; nothing happened if not.
#[inline(always)]
#[must_use]
pub fn release<R: Aot2Runtime>(rt: &mut R, value: Aot2Val) -> bool {
    !value.is_rc() || rt.dec_ref(value)
}

#[inline(always)]
pub fn box_int<R: Aot2Runtime>(rt: &mut R, value: i64) -> Aot2Val {
    match Aot2Val::int48(value) {
        Some(small) => small,
        None => rt.box_wide_int(value),
    }
}

// A variable that can be a PHP reference: `cell` has the reference, or is
// `UNDEF` while `local` is the variable itself.

/// Gives the register a copy of the value.
#[inline(always)]
pub fn view_cell<R: Aot2Runtime>(rt: &mut R, cell: Aot2Val, local: &mut Aot2Val) {
    if !cell.is_undef() {
        *local = rt.load_cell(cell);
    }
}

/// Gives that copy up. The reference still has the value, or whoever wrote
/// it since let go of it first.
#[inline(always)]
pub fn unview_cell<R: Aot2Runtime>(rt: &mut R, cell: Aot2Val, local: &mut Aot2Val) {
    if !cell.is_undef() {
        let _ = release(rt, std::mem::replace(local, Aot2Val::UNDEF));
    }
}

/// Moves what was assigned to the register into the reference.
#[inline(always)]
pub fn store_cell<R: Aot2Runtime>(rt: &mut R, cell: Aot2Val, local: &mut Aot2Val) {
    if !cell.is_undef() && !local.is_undef() {
        rt.store_cell(cell, std::mem::replace(local, Aot2Val::UNDEF));
    }
}

/// Makes the variable a reference, if it is none yet.
#[inline(always)]
pub fn bind_cell<R: Aot2Runtime>(rt: &mut R, cell: &mut Aot2Val, local: &mut Aot2Val) {
    if cell.is_undef() {
        *cell = rt.new_cell(std::mem::replace(local, Aot2Val::UNDEF));
    }
}

/// Puts the reference in the register, as the interpreter has it.
#[inline(always)]
pub fn merge_cell(cell: &mut Aot2Val, local: &mut Aot2Val) {
    if !cell.is_undef() {
        *local = std::mem::replace(cell, Aot2Val::UNDEF);
    }
}

/// Takes it out again, if the interpreter left one there.
#[inline(always)]
pub fn split_cell(cell: &mut Aot2Val, local: &mut Aot2Val) {
    if local.is_ref() {
        *cell = std::mem::replace(local, Aot2Val::UNDEF);
    }
}

/// The variable for a trace.
#[inline(always)]
pub fn shown_cell(cell: Aot2Val, local: Aot2Val) -> Aot2Val {
    if cell.is_undef() { local } else { cell }
}

/// The integer in a value known to be one.
#[inline(always)]
pub fn as_int<R: Aot2Runtime>(rt: &mut R, value: Aot2Val) -> i64 {
    if value.is_int48() {
        value.small_int()
    } else {
        rt.wide_int(value)
    }
}

/// As [`as_int`], giving up the reference.
#[inline(always)]
pub fn take_int<R: Aot2Runtime>(rt: &mut R, value: Aot2Val) -> i64 {
    if value.is_int48() {
        value.small_int()
    } else {
        rt.take_wide_int(value)
    }
}

// Arithmetic on values whose type nobody declared. Two integers and two floats
// are what a loop has; everything else is the helper's.

macro_rules! arithmetic {
    ($($name:ident, $code:literal, $int:ident, $float:tt;)*) => {$(
        #[inline(always)]
        pub fn $name<R: Aot2Runtime>(rt: &mut R, a: Aot2Val, b: Aot2Val) -> Aot2Res {
            if a.is_int48() && b.is_int48() {
                if let Some(result) = a.small_int().$int(b.small_int())
                    && let Some(result) = Aot2Val::int48(result)
                {
                    return Aot2Res::new(result);
                }
            } else if a.is_float() && b.is_float() {
                return Aot2Res::new(Aot2Val::float(a.as_float() $float b.as_float()));
            }
            rt.binary($code, a, b)
        }
    )*};
}
arithmetic! {
    add, 0, checked_add, +;
    subtract, 1, checked_sub, -;
    multiply, 2, checked_mul, *;
}

macro_rules! comparison {
    ($($name:ident, $code:literal, $sign:tt;)*) => {$(
        /// 0, 1 or [`COMPARE_DECLINED`].
        #[inline(always)]
        pub fn $name<R: Aot2Runtime>(rt: &mut R, a: Aot2Val, b: Aot2Val) -> u32 {
            if a.is_int48() && b.is_int48() {
                return (a.small_int() $sign b.small_int()) as u32;
            }
            if a.is_float() && b.is_float() {
                return (a.as_float() $sign b.as_float()) as u32;
            }
            rt.compare($code, a, b)
        }
    )*};
}
comparison! {
    equal, 13, ==;
    not_equal, 14, !=;
    less, 17, <;
    less_equal, 18, <=;
    greater, 19, >;
    greater_equal, 20, >=;
}

/// `===`. An integer has one form only, and so have null and the booleans.
#[inline(always)]
pub fn identical<R: Aot2Runtime>(rt: &mut R, a: Aot2Val, b: Aot2Val) -> bool {
    if a.is_int48() || b.is_int48() || a.is_bool() || b.is_bool() {
        return a.0 == b.0;
    }
    rt.identical(a, b)
}

/// `$value === 'text'`. `word` is the text as a word of its own, or zero for
/// a text that is too long for one.
#[inline(always)]
pub fn is_literal<R: Aot2Runtime>(rt: &mut R, value: Aot2Val, constant: u32, word: u64) -> bool {
    if word != 0 && value.0 == word {
        return true;
    }
    value.is_string() && rt.is_text(value, constant, word != 0)
}

/// What `ord()` says of a string of one byte in the word itself.
#[inline(always)]
pub fn byte_of(text: Aot2Val) -> i64 {
    i64::from(text.0 as u8)
}

/// Whether such a byte is of one of these classes, see [`byte_class`].
#[inline(always)]
pub fn byte_in(text: Aot2Val, class: u8) -> bool {
    BYTE_CLASSES[usize::from(text.0 as u8)] & class != 0
}

/// The class of bytes a function such as `ctype_digit` asks about.
pub fn byte_class(function: &str) -> Option<u8> {
    let index = CLASS_TESTS.iter().position(|&name| name == function)?;
    Some(1 << index)
}

/// In the order of their bits in [`BYTE_CLASSES`].
const CLASS_TESTS: [&str; 8] = [
    "ctype_alnum",
    "ctype_alpha",
    "ctype_digit",
    "ctype_lower",
    "ctype_punct",
    "ctype_space",
    "ctype_upper",
    "ctype_xdigit",
];

/// By byte: one bit for each of [`CLASS_TESTS`].
static BYTE_CLASSES: [u8; 256] = {
    let mut classes = [0; 256];
    let mut byte = 0;
    while byte < 256 {
        let at = byte as u8;
        let of = [
            at.is_ascii_alphanumeric(),
            at.is_ascii_alphabetic(),
            at.is_ascii_digit(),
            at.is_ascii_lowercase(),
            at.is_ascii_punctuation(),
            matches!(at, 9..=13 | 32),
            at.is_ascii_uppercase(),
            at.is_ascii_hexdigit(),
        ];
        let mut bit = 0;
        while bit < of.len() {
            if of[bit] {
                classes[byte] |= 1 << bit;
            }
            bit += 1;
        }
        byte += 1;
    }
    classes
};

#[inline(always)]
pub fn truthy<R: Aot2Runtime>(rt: &mut R, value: Aot2Val) -> bool {
    if value.is_bool() {
        value.is_true()
    } else if value.is_int48() {
        value.0 != Aot2Val::TAG_INT48
    } else {
        rt.truthy(value)
    }
}

/// `++` and `--`.
#[inline(always)]
pub fn inc_dec<R: Aot2Runtime>(rt: &mut R, value: Aot2Val, delta: i32) -> Aot2Res {
    if value.is_int48()
        && let Some(result) = Aot2Val::int48(value.small_int() + delta as i64)
    {
        return Aot2Res::new(result);
    }
    rt.inc_dec(value, delta)
}

/// Boxes an integer result. Out of line: a tail jump in the body.
#[inline(never)]
pub fn return_int<R: Aot2Runtime>(rt: &mut R, value: i64) -> Aot2Exit {
    Aot2Exit::Return(box_int(rt, value))
}

/// Announces the running body to the call stack before a call at `site`.
#[inline(never)]
#[must_use]
pub fn enter<R: Aot2Runtime>(
    rt: &mut R,
    f: &'static Aot2Fn,
    site: u32,
    this: u32,
    params: &[Aot2Val],
) -> bool {
    let site = &f.sites[site as usize];
    rt.push_shadow(
        ShadowFrame {
            func_id: f.func_id,
            this_handle: this,
            resume_pc: site.pc,
            flags: f.frame_flags,
        },
        ShadowParams {
            regs: params,
            reps: &f.reps[site.reps as usize],
        },
    )
}

macro_rules! slow_call {
    ($(#[$doc:meta])* $name:ident($($arg:ident: $ty:ty),*) |$rt:ident, $site:ident, $this:ident, $args:ident| $call:expr) => {
        $(#[$doc])*
        #[allow(clippy::too_many_arguments)]
        #[inline(never)]
        pub fn $name<R: Aot2Runtime>(
            $rt: &mut R,
            f: &'static Aot2Fn,
            site: u32,
            $this: u32,
            $($arg: $ty,)*
            $args: &[Aot2Val],
            params: &[Aot2Val],
        ) -> Aot2Exit {
            if !enter($rt, f, site, $this, params) {
                return Aot2Exit::DECLINED;
            }
            let $site = &f.sites[site as usize];
            let exit = $call;
            $rt.pop_shadow();
            exit
        }
    };
}
slow_call!(
    /// `$receiver->name(...)` through the runtime, with the frame announced.
    slow_method(receiver: Aot2Val)
    |rt, site, this, args| rt.call_method_slow(receiver, site.callee, args, site.take.into())
);
slow_call!(
    /// `$receiver->{$name}(...)`.
    slow_named(receiver: Aot2Val, name: Aot2Val)
    |rt, site, this, args| rt.call_named_slow(receiver, name, args, site.take.into())
);
/// Try a non-diagnostic native before saving the caller's parameters.
#[inline(never)]
pub fn slow_function<R: Aot2Runtime>(
    rt: &mut R,
    f: &'static Aot2Fn,
    site: u32,
    this: u32,
    args: &[Aot2Val],
    params: &[Aot2Val],
) -> Aot2Exit {
    let call = &f.sites[site as usize];
    if let Some(exit) = rt.try_quiet_function(call.callee, args, call.take.into()) {
        return exit;
    }
    if !enter(rt, f, site, this, params) {
        return Aot2Exit::DECLINED;
    }
    let exit = rt.call_function_slow(call.callee, args, call.take.into());
    rt.pop_shadow();
    exit
}
slow_call!(
    /// `clone $object`.
    slow_clone(object: Aot2Val) |rt, site, this, args| {
        debug_assert!(args.is_empty() && site.take == 0);
        rt.clone_object(object)
    }
);
slow_call!(
    slow_body(callee_this: u32)
    |rt, site, this, args| rt.call_body_slow(site.callee, callee_this, args, site.take.into())
);
slow_call!(
    slow_value(callee: Aot2Val)
    |rt, site, this, args| rt.call_value_slow(callee, args, site.take.into())
);
slow_call!(
    slow_construct(object: Aot2Val)
    |rt, site, this, args| rt.construct_slow(object, args, site.take.into())
);
slow_call!(
    slow_static(class: u32)
    |rt, site, this, args| {
        rt.call_static_slow(class, site.callee, this, args, site.take.into())
    }
);

/// A native call that may replace locals; see
/// [`Aot2Runtime::call_function_refs`].
#[inline(never)]
#[allow(clippy::too_many_arguments)]
pub fn slow_refs<R: Aot2Runtime>(
    rt: &mut R,
    f: &'static Aot2Fn,
    site: u32,
    this: u32,
    refs: u32,
    args: &mut [Aot2Val],
    params: &[Aot2Val],
) -> Aot2Exit {
    let call = &f.sites[site as usize];
    if let Some(exit) = rt.try_quiet_output(call.callee, args, call.take.into(), refs) {
        return exit;
    }
    if !enter(rt, f, site, this, params) {
        return Aot2Exit::DECLINED;
    }
    let site = &f.sites[site as usize];
    let exit = rt.call_function_refs(site.callee, args, site.take.into(), refs);
    rt.pop_shadow();
    exit
}

/// Gives up the arguments [`Aot2Runtime::spread`] made, after a call that
/// declined.
#[cold]
#[inline(never)]
pub fn drop_spread<R: Aot2Runtime>(rt: &mut R, args: &[Aot2Val]) {
    for &arg in args {
        drop_ref(rt, arg);
    }
}

/// Instructions the interpreter runs in the body's frame; see
/// [`Aot2Runtime::interpret`].
#[inline(never)]
#[allow(clippy::too_many_arguments)]
pub fn bridge<R: Aot2Runtime>(
    rt: &mut R,
    f: &'static Aot2Fn,
    site: u32,
    this: u32,
    end: u32,
    written: usize,
    slots: &[u16],
    regs: &mut [Aot2Val],
    params: &[Aot2Val],
) -> Aot2Exit {
    if !enter(rt, f, site, this, params) {
        return Aot2Exit::DECLINED;
    }
    let exit = rt.interpret(end, written, slots, regs);
    rt.pop_shadow();
    exit
}

/// The one way out of a body that still owns something or must hand its
/// frame to the interpreter.
///
/// `Return` and `Exception` release the registers and pass through, unless a
/// destructor would run: then the interpreter performs the return, or
/// continues the unwinding, from the same registers.
#[cold]
#[inline(never)]
pub fn deopt<R: Aot2Runtime>(
    rt: &mut R,
    f: &'static Aot2Fn,
    site: u32,
    this: u32,
    exit: Aot2Exit,
    regs: &[Aot2Val],
) -> Aot2Exit {
    let site = &f.sites[site as usize];
    let reps = &f.reps[site.reps as usize];
    let ready = ShadowFrame::RESULT_READY;
    let fixed = u32::from(site.flags) & !Aot2Site::HANDLED;
    // Whether the instruction at `pc` already had its effect.
    let (flags, acted, result) = match exit {
        Aot2Exit::Return(value) if fixed & ready != 0 => (fixed, true, value),
        Aot2Exit::Return(value) => {
            // A boxed copy made for the return is not in a register.
            if site.taken.is_empty() {
                drop_ref(rt, value);
            }
            (fixed, false, Aot2Val::UNDEF)
        }
        Aot2Exit::Exception => (fixed | ShadowFrame::PENDING_EXCEPTION, true, Aot2Val::UNDEF),
        Aot2Exit::Deopt { pc } if pc == Aot2Exit::NO_EFFECT => (fixed, false, Aot2Val::UNDEF),
        Aot2Exit::Deopt { .. } => (fixed | ShadowFrame::AWAIT_RESULT, true, Aot2Val::UNDEF),
    };
    let gone = if acted { site.taken } else { SlotMask::EMPTY };
    let mut small = [(0, Aot2Val::UNDEF); 32];
    let mut large;
    let out: &mut [(u16, Aot2Val)] = if f.slots.len() <= small.len() {
        &mut small
    } else {
        large = [(0, Aot2Val::UNDEF); MAX_SLOTS];
        &mut large
    };
    let mut count = 0;
    for (slot, (&register, &raw)) in f.slots.iter().zip(regs).enumerate() {
        if gone.has(slot) {
            continue;
        }
        let value = match reps.read(slot, raw) {
            SlotValue::Empty => continue,
            SlotValue::Boxed(value) => value,
            SlotValue::Int(value) => box_int(rt, value),
        };
        out[count] = (register, value);
        count += 1;
    }
    for &(slot, constant) in reps.literals {
        if !gone.has(usize::from(slot)) {
            out[count] = (f.slots[usize::from(slot)], rt.constant(constant));
            count += 1;
        }
    }
    rt.materialize(DeoptFrame {
        frame: ShadowFrame {
            func_id: f.func_id,
            this_handle: this,
            resume_pc: site.pc,
            flags: flags | f.frame_flags,
        },
        regs: &out[..count],
        result,
        pending: f.pending[site.pending as usize],
        statics: f.statics,
    });
    if let Some(exit) = rt.finish_left(f.func_id) {
        return exit;
    }
    Aot2Exit::Deopt { pc: site.pc }
}

/// Releases what the body still owns; see [`deopt`].
#[inline(never)]
pub fn leave<R: Aot2Runtime>(
    rt: &mut R,
    f: &'static Aot2Fn,
    site: u32,
    this: u32,
    exit: Aot2Exit,
    regs: &[Aot2Val],
) -> Aot2Exit {
    let at = &f.sites[site as usize];
    let leaving = match exit {
        Aot2Exit::Return(_) => u32::from(at.flags) & ShadowFrame::RESULT_READY == 0,
        Aot2Exit::Exception => u32::from(at.flags) & Aot2Site::HANDLED == 0,
        Aot2Exit::Deopt { .. } => false,
    };
    if leaving && rt.release_rc_mask(regs, at.rc_mask.without(at.taken)) {
        return exit;
    }
    deopt(rt, f, site, this, exit, regs)
}
