//! The contract between AOT 2.0 code and the runtime that hosts it.
//!
//! This file has no dependencies and no crate paths on purpose: generated
//! code includes it as text (see [`ABI_SOURCE`](super::ABI_SOURCE)), and the
//! code-size tests compile it on its own.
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

/// A PHP value in one word: a double, or a 16-bit tag and a 48-bit payload.
///
/// ```text
/// 0x0000..=0xFFF8  double (a NaN with another payload is canonicalized)
/// 0xFFF9           undef, null, false, true, the empty array, a decline
/// 0xFFFA           integer of 48 bits
/// 0xFFFB           string without a count: interned (bit 47 clear) or
///                  up to five bytes inline (bit 47 set)
/// 0xFFFC..=0xFFFF  counted: object, array, string, other (wide integer,
///                  resource, iterator)
/// ```
///
/// An integer outside 48 bits is a counted `other` value. Code that knows a
/// register holds an integer keeps it as an `i64`, so only a value that is
/// stored or passed on pays for that range check.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(transparent)]
pub struct Aot2Val(pub u64);

const _: () = assert!(size_of::<Aot2Val>() == 8 && !std::mem::needs_drop::<Aot2Val>());

const PAYLOAD: u64 = (1 << 48) - 1;

impl Aot2Val {
    pub const TAG_SPECIAL: u64 = 0xFFF9 << 48;
    pub const TAG_INT48: u64 = 0xFFFA << 48;
    pub const TAG_INTERNED: u64 = 0xFFFB << 48;
    pub const TAG_SMALLSTR: u64 = Self::TAG_INTERNED | 1 << 47;
    /// Every counted value is at or above this.
    pub const RC_BASE: u64 = 0xFFFC << 48;
    pub const TAG_OBJECT: u64 = Self::RC_BASE;
    pub const TAG_ARRAY: u64 = 0xFFFD << 48;
    pub const TAG_STRING: u64 = 0xFFFE << 48;
    pub const TAG_OTHER: u64 = 0xFFFF << 48;
    /// On an object: its class, or a parent, declares `__destruct`.
    pub const OBJ_HAS_DTOR: u64 = 1 << 47;

    pub const UNDEF: Self = Self(Self::TAG_SPECIAL);
    pub const NULL: Self = Self(Self::TAG_SPECIAL | 1);
    pub const FALSE: Self = Self(Self::TAG_SPECIAL | 2);
    pub const TRUE: Self = Self(Self::TAG_SPECIAL | 3);
    pub const EMPTY_ARR: Self = Self(Self::TAG_SPECIAL | 4);

    #[inline(always)]
    pub const fn bool(value: bool) -> Self {
        Self(Self::FALSE.0 + value as u64)
    }

    /// `value` as a 48-bit integer, or `None` when it needs a counted box.
    #[inline(always)]
    pub const fn int48(value: i64) -> Option<Self> {
        if (value << 16) >> 16 == value {
            Some(Self(Self::TAG_INT48 | (value as u64 & PAYLOAD)))
        } else {
            None
        }
    }

    /// An integer constant of at most 32 bits, which always fits.
    #[inline(always)]
    pub const fn small(value: i32) -> Self {
        Self(Self::TAG_INT48 | (value as i64 as u64 & PAYLOAD))
    }

    #[inline(always)]
    pub const fn float(value: f64) -> Self {
        let bits = value.to_bits();
        if bits < Self::TAG_SPECIAL {
            Self(bits)
        } else {
            Self(0xFFF8 << 48)
        }
    }

    pub const fn object(handle: u32, has_dtor: bool) -> Self {
        let dtor = if has_dtor { Self::OBJ_HAS_DTOR } else { 0 };
        Self(Self::TAG_OBJECT | dtor | handle as u64)
    }

    #[inline(always)]
    pub const fn is_rc(self) -> bool {
        self.0 >= Self::RC_BASE
    }
    #[inline(always)]
    pub const fn is_undef(self) -> bool {
        self.0 == Self::UNDEF.0
    }
    #[inline(always)]
    pub const fn is_null(self) -> bool {
        self.0 == Self::NULL.0
    }
    /// Null, or a local that was never assigned: what `??` and `isset` test.
    #[inline(always)]
    pub const fn is_unset(self) -> bool {
        self.0.wrapping_sub(Self::UNDEF.0) <= 1
    }
    #[inline(always)]
    pub const fn is_true(self) -> bool {
        self.0 == Self::TRUE.0
    }
    #[inline(always)]
    pub const fn is_bool(self) -> bool {
        self.0 | 1 == Self::TRUE.0
    }
    #[inline(always)]
    pub const fn is_int48(self) -> bool {
        self.0 >> 48 == Self::TAG_INT48 >> 48
    }
    #[inline(always)]
    pub const fn is_float(self) -> bool {
        self.0 < Self::TAG_SPECIAL
    }
    #[inline(always)]
    pub const fn is_string(self) -> bool {
        matches!(self.0 >> 48, 0xFFFB | 0xFFFE)
    }
    #[inline(always)]
    pub const fn is_array(self) -> bool {
        self.0 == Self::EMPTY_ARR.0 || self.0 >> 48 == Self::TAG_ARRAY >> 48
    }
    #[inline(always)]
    pub const fn is_object(self) -> bool {
        self.0 >> 48 == Self::TAG_OBJECT >> 48
    }

    /// The payload of a 48-bit integer, sign-extended.
    #[inline(always)]
    pub const fn small_int(self) -> i64 {
        ((self.0 << 16) as i64) >> 16
    }
    #[inline(always)]
    pub const fn as_float(self) -> f64 {
        f64::from_bits(self.0)
    }
    /// The number of an interned string.
    #[inline(always)]
    pub const fn interned_id(self) -> Option<u32> {
        if self.0 >> 47 == Self::TAG_INTERNED >> 47 {
            Some(self.handle())
        } else {
            None
        }
    }
    /// The slab index of a counted value.
    #[inline(always)]
    #[must_use]
    pub const fn handle(self) -> u32 {
        self.0 as u32
    }
    /// An unassigned local reads as null where PHP does not warn about it.
    #[inline(always)]
    pub const fn or_null(self) -> Self {
        if self.is_undef() { Self::NULL } else { self }
    }

    // A register whose type is proven holds the bare machine value. These
    // only rename the bits; `RepSet` says which registers they apply to.
    #[inline(always)]
    pub const fn raw_int(value: i64) -> Self {
        Self(value as u64)
    }
    #[inline(always)]
    pub const fn raw_bool(value: bool) -> Self {
        Self(value as u64)
    }
    #[inline(always)]
    pub const fn raw_float(value: f64) -> Self {
        Self(value.to_bits())
    }
    #[inline(always)]
    pub const fn to_raw_int(self) -> i64 {
        self.0 as i64
    }
    #[inline(always)]
    pub const fn to_raw_bool(self) -> bool {
        self.0 != 0
    }
    #[inline(always)]
    pub const fn to_raw_float(self) -> f64 {
        f64::from_bits(self.0)
    }
}

/// What a helper answers: a value, or that it declined without any effect.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(transparent)]
pub struct Aot2Res(Aot2Val);

impl Aot2Res {
    pub const DECLINED: Self = Self(Aot2Val(Aot2Val::TAG_SPECIAL | 5));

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
    /// In the bits from here on: one more than the number of arguments of a
    /// call that spreads an array.
    pub const SENT_SHIFT: u32 = 16;
}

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

/// Which compact slots hold which kind of content, one bit per slot. A slot
/// in none of the sets is empty.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub struct RepSet {
    pub boxed: u64,
    pub int: u64,
    pub boolean: u64,
    pub float: u64,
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
        let bit = 1 << slot;
        if self.boxed & bit != 0 {
            SlotValue::Boxed(raw)
        } else if self.int & bit != 0 {
            SlotValue::Int(raw.to_raw_int())
        } else if self.boolean & bit != 0 {
            SlotValue::Boxed(Aot2Val::bool(raw.to_raw_bool()))
        } else if self.float & bit != 0 {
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
/// be bound to a reference parameter is named as a register, never as a slot.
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
    pub rc_mask: u64,
    /// Slots the instruction empties once it has taken effect.
    pub taken: u64,
}

impl Aot2Site {
    /// An exception thrown here reaches a `finally` of this function, which
    /// the interpreter runs.
    pub const HANDLED: u32 = 1 << 4;

    #[allow(clippy::too_many_arguments)]
    pub const fn new(
        pc: u32,
        callee: u32,
        flags: u16,
        take: u16,
        reps: u16,
        pending: u16,
        rc_mask: u64,
        taken: u64,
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
}

/// The parameters of a waiting frame, as bare registers. A runtime reads
/// them only when a trace is built.
#[derive(Clone, Copy, Debug)]
pub struct ShadowParams<'a> {
    pub regs: &'a [Aot2Val],
    pub reps: &'static RepSet,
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
pub trait Aot2Runtime {
    // Ownership. `value.is_rc()` holds for both of the first two.
    fn inc_ref(&mut self, value: Aot2Val);
    /// Gives up one reference. `false`, with nothing done, when that would
    /// run PHP code.
    #[must_use]
    fn dec_ref(&mut self, value: Aot2Val) -> bool;
    /// Gives up every register whose bit is set, in ascending order, or none
    /// of them when that would run PHP code.
    #[must_use]
    fn release_rc_mask(&mut self, regs: &[Aot2Val], rc_mask: u64) -> bool;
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
    fn class_constant(&mut self, class: u32, name: u32, func: u32) -> Aot2Res;
    /// `$class::NAME` of a class name or an object; not for `class`.
    fn class_constant_of(&mut self, class: Aot2Val, name: u32, func: u32) -> Aot2Res;
    /// `static $x` of the running function, which only ever reads it.
    /// Declines until its initializer has run.
    fn static_variable(&mut self, func: u32, variable: u32) -> Aot2Res;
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
    /// `array_key_exists($key, $array)` of an array and a plain key.
    fn key_exists(&mut self, array: Aot2Val, key: Aot2Val) -> Aot2Res;
    /// `in_array($needle, [...], $strict)` of a literal array of strings.
    fn in_literal(&mut self, haystack: Aot2Val, needle: Aot2Val, strict: bool) -> Aot2Res;
    fn new_array(&mut self, capacity: u32) -> Aot2Val;
    fn array_push(&mut self, array: Aot2Val, value: Aot2Val) -> Aot2Res;
    fn array_set(&mut self, array: Aot2Val, key: Aot2Val, value: Aot2Val) -> Aot2Res;
    /// `$local[k1][k2] = $value`; an `UNDEF` key appends, an `UNDEF` or null
    /// base becomes an array. `value` may be `base` itself.
    fn write_dims(&mut self, base: Aot2Val, keys: &[Aot2Val], value: Aot2Val) -> Aot2Res;
    fn unset_dims(&mut self, base: Aot2Val, keys: &[Aot2Val]) -> Aot2Res;
    /// A counted iterator over an array. Anything else declines.
    fn iter_start(&mut self, subject: Aot2Val) -> Aot2Res;
    /// The next element, or `UNDEF` at the end.
    fn iter_next(&mut self, iterator: Aot2Val) -> Aot2Val;
    /// The key of the element `iter_next` answered last.
    fn iter_key(&mut self, iterator: Aot2Val) -> Aot2Val;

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
    // A by-reference parameter makes every one of them decline except
    // `call_function_refs`.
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
    /// moved in and its new value moved back, also on `Exception`. Never
    /// answers a `Deopt` other than `DECLINED`.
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
slow_call!(
    slow_function() | rt,
    site,
    this,
    args | rt.call_function_slow(site.callee, args, site.take.into())
);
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
            if site.taken == 0 {
                drop_ref(rt, value);
            }
            (fixed, false, Aot2Val::UNDEF)
        }
        Aot2Exit::Exception => (fixed | ShadowFrame::PENDING_EXCEPTION, true, Aot2Val::UNDEF),
        Aot2Exit::Deopt { pc } if pc == Aot2Exit::NO_EFFECT => (fixed, false, Aot2Val::UNDEF),
        Aot2Exit::Deopt { .. } => (fixed | ShadowFrame::AWAIT_RESULT, true, Aot2Val::UNDEF),
    };
    let gone = if acted { site.taken } else { 0 };
    let mut out = [(0, Aot2Val::UNDEF); 64];
    let mut count = 0;
    for (slot, (&register, &raw)) in f.slots.iter().zip(regs).enumerate() {
        if gone >> slot & 1 != 0 {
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
    });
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
    if leaving && rt.release_rc_mask(regs, at.rc_mask & !at.taken) {
        return exit;
    }
    deopt(rt, f, site, this, exit, regs)
}
