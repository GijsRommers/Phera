//! The hot loop.
//!
//! [`WordVm::run`] holds what it needs of a frame in local variables: the
//! registers as an array of 256 words, the instruction pointer and the mask
//! of counted registers. An arm does the common case of its instruction in
//! place and goes on; for anything else it leaves the inner loop with an
//! [`Exit`], which is handled once, below, with the whole VM at hand. So the
//! loop itself stays small enough for the instruction cache, and because
//! every value in it is a `Copy` word it contains no drop code.

#[cfg(feature = "word-vm")]
mod hosted;

use phera_bytecode::{
    BinaryOp, FetchMode, IncDec, Instruction as I, NameId, Path, PathBase, PathId, Reg, Step,
    TypeId, TypeMask, UnaryOp, Visibility, WordOpcode as W,
};

use super::calls::{Callee, Flow, Pending};
use super::classes::ConstantState;
use super::frame::{
    FRAME_CONSTRUCTS, FRAME_DISCARDS, FRAME_EXTRA_ARGUMENTS, FRAME_OWNS_THIS, FRAME_STOP,
    FRAME_WIDE, NONE, WINDOW, WordFrame, window,
};
use super::program::{ANY, Body, LinkedFunction};
use super::properties::Found;
use super::quick::{HOLDS, arithmetic, order_small};
use super::sites::{GENERAL, NATIVE, NO_CONSTRUCTOR, PASSES_THIS};
use super::val::WordVal;
use super::{Res, WordVm};

/// Why the inner loop was left.
enum Exit {
    /// The general code runs this word.
    Slow,
    /// A register lost the last reference to this value, which has parts.
    Dead(WordVal),
    /// The same, with more registers to empty: the first, and the set of
    /// those after it.
    DeadInSet(WordVal, u16, u32),
    /// The function returns this value, which has the declared type.
    Return(WordVal),
    Call(Entry),
    /// The prepared call, which needs the general way: where its result
    /// goes, and whether that is used.
    Prepared(u8, bool),
    /// A destructor failed while the word went on; see `WordVm::deferred`.
    Deferred,
    /// `$object->method(` at a site that has not seen the class.
    UnknownMethod(u32, NameId),
    /// A property site that has not seen the class.
    UnknownProperty {
        class: u32,
        path: PathId,
        write: bool,
    },
}

/// A call whose arguments are in place from `WordVm::top` on.
#[derive(Clone, Copy)]
struct Entry {
    function: u32,
    argc: u32,
    /// The receiver's handle, or [`NONE`].
    this: u32,
    class: u32,
    dst: u16,
    flags: u16,
}

/// A property a site may write: its slot and the types it takes.
const fn pack_slot(slot: u32, mask: TypeMask) -> u32 {
    slot | (mask.0 as u32) << 16
}
const fn slot_of(packed: u32) -> usize {
    (packed & 0xFFFF) as usize
}
const fn mask_of(packed: u32) -> TypeMask {
    TypeMask((packed >> 16) as u16)
}

/// Names the opcodes as `u8` constants, to match on.
macro_rules! opcodes {
    ($($constant:ident = $name:ident,)*) => { $(const $constant: u8 = W::$name as u8;)* };
}
opcodes! {
    NOP = Nop,
    LOAD_INT = LoadInt,
    LOAD_NULL = LoadNull,
    LOAD_BOOL = LoadBool,
    LOAD_CONST = LoadConst,
    MOVE = Move,
    MOVE_CONST = MoveConst,
    ASSIGN = Assign,
    ASSIGN_TAKE = AssignTake,
    ASSIGN_CONST = AssignConst,
    ASSIGN_INT = AssignInt,
    CLEAR = Clear,
    CLEAR_SET = ClearSet,
    UNSET_LOCAL = UnsetLocal,
    APPEND_LOCAL = AppendLocal,
    BUILTIN_UNARY = BuiltinUnary,
    NAMESPACED_BUILTIN = NamespacedBuiltin,
    UNARY = Unary,
    BINARY = Binary,
    BINARY_INT = BinaryInt,
    BINARY_TAKE = BinaryTake,
    CONCAT_CONST = ConcatConst,
    CONCAT_CONST_LEFT = ConcatConstLeft,
    ASSIGN_CONCAT_CONST = AssignConcatConst,
    ASSIGN_OP = AssignOp,
    ASSIGN_OP_TAKE = AssignOpTake,
    BINARY_BRANCH = BinaryBranch,
    BINARY_BRANCH_IF = BinaryBranchIf,
    CMP_INT_BRANCH = CmpIntBranch,
    IDENT_CONST_BRANCH = IdentConstBranch,
    NOT_IDENT_CONST_BRANCH = NotIdentConstBranch,
    INC_DEC_LOCAL = IncDecLocal,
    INC_LOCAL_JUMP = IncLocalJump,
    JUMP = Jump,
    JUMP_IF = JumpIf,
    JUMP_IF_NOT = JumpIfNot,
    JUMP_IF_NULL = JumpIfNull,
    JUMP_IF_NOT_NULL = JumpIfNotNull,
    FETCH_THIS = FetchThis,
    FETCH_PROP = FetchProp,
    FETCH_PROP_THIS = FetchPropThis,
    ASSIGN_PROP = AssignProp,
    ASSIGN_PROP_THIS = AssignPropThis,
    INC_DEC_PROP = IncDecProp,
    ASSIGN_OP_PATH = AssignOpPath,
    ASSIGN_PATH = AssignPath,
    FETCH = Fetch,
    FETCH_BRANCH_NULL = FetchBranchNull,
    FETCH_BRANCH_NOT_NULL = FetchBranchNotNull,
    ISSET_PATH = IssetPath,
    ISSET_LOCAL = IssetLocal,
    FETCH_INDEX = FetchIndex,
    FETCH_DIM_CONST = FetchDimConst,
    NEW_ARRAY = NewArray,
    ARRAY_PUSH = ArrayPush,
    ARRAY_SET = ArraySet,
    ITER_NEXT = IterNext,
    ITER_NEXT_KEYED = IterNextKeyed,
    ECHO = Echo,
    ECHO_TAKE = EchoTake,
    RECEIVE_DEFAULT = ReceiveDefault,
    SEND_VALUE = SendValue,
    SEND_TAKE = SendTake,
    SEND_CONST = SendConst,
    SEND_LOCAL = SendLocal,
    SEND_CALL = SendCall,
    CALL = Call,
    CALL_DIRECT = CallDirect,
    CALL_THIS_METHOD_0 = CallThisMethod0,
    CALL_THIS_METHOD_2 = CallThisMethod2,
    CALL_METHOD_0 = CallMethod0,
    CALL_METHOD_3 = CallMethod3,
    CALL_FRAMELESS_0 = CallFramelessNative0,
    CALL_FRAMELESS_3 = CallFramelessNative3,
    RETURN = Return,
    RETURN_LOCAL = ReturnLocal,
    RETURN_NULL = ReturnNull,
    RETURN_INT = ReturnInt,
    RETURN_BOOL = ReturnBool,
    RETURN_CONST = ReturnConst,
    WIDE = Wide,
    BINARY_INT_BRANCH = BinaryIntBranch,
    BINARY_INT_BRANCH_IF = BinaryIntBranchIf,
    CAST = Cast,
    ITER_START = IterStart,
    ITER_END = IterEnd,
    INSTANCE_OF = InstanceOf,
    INSTANCE_OF_BRANCH = InstanceOfBranch,
    INSTANCE_OF_BRANCH_IF = InstanceOfBranchIf,
    FETCH_CLASS_CONSTANT = FetchNamedClassConstant,
    NEW = New,
    INIT_CALL = InitCall,
    INIT_STATIC_CALL = InitStaticCall,
    INIT_METHOD_CALL = InitMethodCall,
    INIT_DYNAMIC_CALL = InitDynamicCall,
    SEND_PATH = SendPath,
}

const CONCAT: u8 = BinaryOp::Concat as u8;

// The modes of `++` and `--`: bit 0 is set to decrement, bit 1 when the
// expression is worth the old value.
const _: () = assert!(IncDec::PreDecrement as u8 == 1 && IncDec::PostIncrement as u8 == 2);

// The numbers `WordOp` gives the operations of `BuiltinUnary`.
const STRLEN: i32 = 0;
const COUNT: i32 = 1;
const TYPE_CHECK: i32 = 9;

impl<'p> WordVm<'p> {
    /// Runs from the frame on top until a frame entered from Rust returns.
    pub(super) fn run(&mut self) -> Res<WordVal> {
        let program = self.program;
        'frame: loop {
            let frame = self.frames.last_mut().expect("a frame was entered");
            frame.step = 0;
            let function = &program.functions[frame.func_id as usize];
            let base = frame.base as usize;
            let this = frame.this_handle;
            // The file's own variables outlive its `return`, which the
            // general code knows.
            let returns = if frame.func_id == 0 {
                TypeMask(0)
            } else {
                function.returns
            };
            let frame_returns_class = frame.func_id != 0;
            let called_class = frame.called_class;
            let code = &*function.word.ops;
            let sites = function.first_cache as usize;
            let mut ip = frame.ip as usize;
            let mut mask = frame.rc_mask;
            let mut regs = window(&mut self.stack, base);
            let mut op;

            /// Leaves the inner loop.
            macro_rules! leave {
                ($exit:expr) => {
                    break $exit
                };
            }
            /// Takes the general way when a condition does not hold.
            macro_rules! need {
                ($condition:expr) => {
                    if !$condition {
                        break Exit::Slow;
                    }
                };
            }
            /// The value of a register, through a reference. A variable
            /// without a value takes the general way, which warns.
            macro_rules! read {
                ($register:expr) => {{
                    let value = regs[usize::from($register)];
                    if value.is_ref() || value.is_undef() {
                        let value = self.heap.deref(value);
                        need!(!value.is_undef());
                        value
                    } else {
                        value
                    }
                }};
            }
            /// Gives up a reference a register had.
            macro_rules! release {
                ($value:expr) => {
                    let old: WordVal = $value;
                    if old.is_rc() && !self.heap.let_go(old) {
                        leave!(Exit::Dead(old));
                    }
                };
            }
            /// Moves an owned value into a register.
            macro_rules! set {
                ($register:expr, $value:expr) => {{
                    let register = $register;
                    let value: WordVal = $value;
                    mask |= u64::from(value.is_rc()) << (register & 63);
                    let old = std::mem::replace(&mut regs[usize::from(register)], value);
                    release!(old);
                }};
            }
            /// After a call that had the whole VM.
            macro_rules! reload {
                () => {
                    regs = window(&mut self.stack, base);
                };
            }
            /// What a function without arguments gives when it only names a
            /// constant or a property, which needs no frame. `UNDEF` when the
            /// function has to run.
            macro_rules! leaf {
                ($function:expr, $class:expr, $this:expr) => {{
                    let callee = &program.functions[$function as usize];
                    let value = match callee.body {
                        Body::Code => WordVal::UNDEF,
                        Body::Word(value) => value,
                        Body::Constant(constant) => self.constants[constant as usize],
                        Body::Property => {
                            match self.caches[callee.first_cache as usize].get($class) {
                                Some(slot) => {
                                    let object = &self.heap.objects.data[$this as usize];
                                    object.slots.get(slot as usize).copied().unwrap_or_default()
                                }
                                None => WordVal::UNDEF,
                            }
                        }
                    };
                    if callee.returns.intersects(value.type_bit()) {
                        value
                    } else {
                        WordVal::UNDEF
                    }
                }};
            }
            /// Frees a value with parts in the middle of a word.
            macro_rules! release_now {
                ($value:expr) => {
                    let old: WordVal = $value;
                    if old.is_rc() && !self.heap.let_go(old) {
                        if let Some(frame) = self.frames.last_mut() {
                            frame.ip = ip as u32;
                        }
                        self.release_dead(old);
                        reload!();
                    }
                };
            }
            macro_rules! jump {
                ($target:expr) => {
                    ip = $target as usize
                };
            }

            let exit = loop {
                op = code[ip];
                ip += 1;
                match op.op {
                    NOP => {}
                    LOAD_INT => set!(op.a, WordVal::small(op.imm)),
                    LOAD_NULL => set!(op.a, WordVal::NULL),
                    LOAD_BOOL => set!(op.a, WordVal::bool(op.b != 0)),
                    LOAD_CONST => {
                        let value = self.constants[op.imm as usize];
                        set!(op.a, self.heap.own(value));
                    }
                    MOVE => {
                        let value = read!(op.b);
                        set!(op.a, self.heap.own(value));
                    }
                    MOVE_CONST => {
                        need!(!regs[usize::from(op.b)].is_rc());
                        let value = self.constants[op.imm as usize];
                        need!(!value.is_rc());
                        regs[usize::from(op.b)] = value;
                        set!(op.a, value);
                    }
                    ASSIGN => {
                        need!(!regs[usize::from(op.a)].is_ref());
                        let value = read!(op.b);
                        set!(op.a, self.heap.own(value));
                    }
                    ASSIGN_TAKE => {
                        let value = regs[usize::from(op.b)];
                        need!(!regs[usize::from(op.a)].is_ref() && !value.is_ref());
                        regs[usize::from(op.b)] = WordVal::UNDEF;
                        set!(op.a, value);
                    }
                    ASSIGN_CONST => {
                        need!(!regs[usize::from(op.a)].is_ref());
                        let value = self.constants[op.imm as usize];
                        set!(op.a, self.heap.own(value));
                    }
                    ASSIGN_INT => {
                        need!(
                            !regs[usize::from(op.a)].is_ref() && !regs[usize::from(op.b)].is_rc()
                        );
                        let value = WordVal::small(op.imm);
                        regs[usize::from(op.b)] = value;
                        set!(op.a, value);
                    }
                    CLEAR | UNSET_LOCAL | ITER_END => set!(op.a, WordVal::UNDEF),
                    CLEAR_SET => {
                        let mut register = ((op.imm >> 8) & 0xFF) as u16;
                        let mut others = u32::from_le_bytes([op.a, op.b, op.c, op.imm as u8]);
                        let first = register;
                        let dead = loop {
                            let old = std::mem::replace(
                                &mut regs[usize::from(register as u8)],
                                WordVal::UNDEF,
                            );
                            if old.is_rc() && !self.heap.let_go(old) {
                                break old;
                            }
                            if others == 0 {
                                break WordVal::UNDEF;
                            }
                            register = first + 1 + others.trailing_zeros() as u16;
                            others &= others - 1;
                        };
                        if !dead.is_undef() {
                            leave!(Exit::DeadInSet(dead, first, others));
                        }
                    }
                    APPEND_LOCAL | ARRAY_PUSH => {
                        // The array is the destination of one and the source
                        // of the other.
                        let (array, src) = if op.op == ARRAY_PUSH {
                            (op.b, op.a)
                        } else {
                            (op.a, op.b)
                        };
                        let held = regs[usize::from(array)];
                        need!(held.is_array());
                        let value = read!(src);
                        let own = self.heap.separate(held);
                        regs[usize::from(array)] = own;
                        mask |= 1 << (array & 63);
                        let value = self.heap.own(value);
                        let target = &mut self.heap.arrays.data[own.handle() as usize];
                        if target.append(value).is_none() {
                            // Not the last reference: the register has one.
                            let _ = self.heap.disown(value);
                            leave!(Exit::Slow);
                        }
                    }
                    ARRAY_SET => {
                        let held = regs[usize::from(op.b)];
                        need!(held.is_array());
                        let (key, value) = (read!(op.c), read!(op.a));
                        let own = self.heap.separate(held);
                        regs[usize::from(op.b)] = own;
                        mask |= 1 << (op.b & 63);
                        let value = self.heap.own(value);
                        let mut old = WordVal::UNDEF;
                        if !self.heap.set_element(own, key, value, &mut old) {
                            // Not the last reference: the register has one.
                            let _ = self.heap.disown(value);
                            leave!(Exit::Slow);
                        }
                        release!(old);
                    }
                    BUILTIN_UNARY | NAMESPACED_BUILTIN => {
                        let value = read!(op.b);
                        let result = match op.imm {
                            STRLEN if value.is_string() => {
                                WordVal::small(self.heap.strings.len(value) as i32)
                            }
                            COUNT if value.is_array() => {
                                WordVal::small(self.heap.array_len(value) as i32)
                            }
                            check if check >= TYPE_CHECK => {
                                let mask = TypeMask((check - TYPE_CHECK) as u16);
                                need!(!mask.intersects(TypeMask::CALLABLE));
                                WordVal::bool(mask.intersects(value.type_bit()))
                            }
                            _ => leave!(Exit::Slow),
                        };
                        set!(op.a, result);
                    }
                    UNARY => {
                        let value = read!(op.b);
                        need!(op.c == UnaryOp::Not as u8 && !value.is_object() && !value.is_nan());
                        let result = !self.is_truthy(value);
                        reload!();
                        set!(op.a, WordVal::bool(result));
                    }
                    BINARY => {
                        let (left, right) = (read!(op.b), read!(op.c));
                        let quick = arithmetic(op.imm as u8, left, right);
                        if !quick.is_undef() {
                            set!(op.a, quick);
                            continue;
                        }
                        if op.imm as u8 == CONCAT
                            && op.a == op.b
                            && !regs[usize::from(op.a)].is_ref()
                        {
                            // `$t = $t . $more` in a temporary.
                            let result = self.heap.extend(left, right);
                            need!(!result.is_undef());
                            regs[usize::from(op.a)] = result;
                            mask |= u64::from(result.is_rc()) << (op.a & 63);
                            continue;
                        }
                        let result = self.heap.operate(op.imm as u8, left, right);
                        need!(!result.is_undef());
                        set!(op.a, result);
                    }
                    BINARY_INT => {
                        let left = read!(op.b);
                        let right = WordVal::small(op.imm);
                        let quick = arithmetic(op.c, left, right);
                        if !quick.is_undef() {
                            set!(op.a, quick);
                            continue;
                        }
                        let result = self.heap.operate(op.c, left, right);
                        need!(!result.is_undef());
                        set!(op.a, result);
                    }
                    BINARY_TAKE => {
                        let (left, right) = (read!(op.b), read!(op.c));
                        let takes_left = op.imm & phera_bytecode::word_op::TAKE_B != 0;
                        let result = if takes_left
                            && op.imm as u8 == CONCAT
                            && !regs[usize::from(op.b)].is_ref()
                        {
                            let result = self.heap.extend(left, right);
                            need!(!result.is_undef());
                            regs[usize::from(op.b)] = WordVal::UNDEF;
                            result
                        } else {
                            let result = self.heap.operate(op.imm as u8, left, right);
                            need!(!result.is_undef());
                            result
                        };
                        mask |= u64::from(result.is_rc()) << (op.a & 63);
                        let old = std::mem::replace(&mut regs[usize::from(op.a)], result);
                        for (takes, register) in [
                            (takes_left, op.b),
                            (op.imm & phera_bytecode::word_op::TAKE_C != 0, op.c),
                        ] {
                            if takes {
                                let operand = std::mem::replace(
                                    &mut regs[usize::from(register)],
                                    WordVal::UNDEF,
                                );
                                release_now!(operand);
                            }
                        }
                        release_now!(old);
                        if self.deferred.is_some() {
                            leave!(Exit::Deferred);
                        }
                    }
                    CONCAT_CONST | CONCAT_CONST_LEFT => {
                        let other = read!(op.b);
                        let constant = self.constants[op.imm as usize];
                        let result = if op.op == CONCAT_CONST {
                            self.heap.join(other, constant)
                        } else {
                            self.heap.join(constant, other)
                        };
                        need!(!result.is_undef());
                        let old = std::mem::replace(&mut regs[usize::from(op.c)], constant);
                        release_now!(old);
                        set!(op.a, result);
                    }
                    ASSIGN_CONCAT_CONST => {
                        let held = regs[usize::from(op.a)];
                        need!(held.is_string() && !regs[usize::from(op.c)].is_rc());
                        let constant = self.constants[op.imm as usize];
                        let result = self.heap.extend(held, constant);
                        need!(!result.is_undef());
                        regs[usize::from(op.c)] = constant;
                        regs[usize::from(op.a)] = result;
                        mask |= u64::from(result.is_rc()) << (op.a & 63);
                    }
                    ASSIGN_OP | ASSIGN_OP_TAKE => {
                        let held = regs[usize::from(op.a)];
                        let right = read!(op.b);
                        need!(!held.is_ref() && !held.is_undef());
                        let quick = arithmetic(op.c, held, right);
                        if !quick.is_undef() {
                            regs[usize::from(op.a)] = quick;
                            if op.op == ASSIGN_OP_TAKE {
                                set!(op.b, WordVal::UNDEF);
                            }
                            continue;
                        }
                        let result = if op.c == CONCAT {
                            self.heap.extend(held, right)
                        } else {
                            let result = self.heap.operate(op.c, held, right);
                            // A number at most: it frees without any code.
                            if !result.is_undef() {
                                self.heap.let_go(held);
                            }
                            result
                        };
                        need!(!result.is_undef());
                        regs[usize::from(op.a)] = result;
                        mask |= u64::from(result.is_rc()) << (op.a & 63);
                        if op.op == ASSIGN_OP_TAKE {
                            set!(op.b, WordVal::UNDEF);
                        }
                    }
                    BINARY_BRANCH | BINARY_BRANCH_IF => {
                        let (left, right) = (read!(op.a), read!(op.b));
                        let holds = if left.both_int48(right) {
                            HOLDS[usize::from(op.c & 31)] & order_small(left, right) != 0
                        } else {
                            match self.heap.holds(op.c, left, right) {
                                Some(holds) => holds,
                                None => leave!(Exit::Slow),
                            }
                        };
                        if holds == (op.op == BINARY_BRANCH_IF) {
                            jump!(op.imm);
                        }
                    }
                    BINARY_INT_BRANCH | BINARY_INT_BRANCH_IF => {
                        // `op: 5, rhs: 22, target: 21` bits from `b` on.
                        let fields = op.imm as u32;
                        let right = fields << 11 | u32::from(op.c) << 3 | u32::from(op.b) >> 5;
                        let right = WordVal::small((right & 0x3F_FFFF) as i32);
                        let left = read!(op.a);
                        need!(left.is_int48());
                        let holds = HOLDS[usize::from(op.b & 31)] & order_small(left, right) != 0;
                        if holds == (op.op == BINARY_INT_BRANCH_IF) {
                            jump!(fields >> 11);
                        }
                    }
                    // Instructions whose operands do not fit a word.
                    WIDE => match function.word.aux[op.imm as usize] {
                        I::BinaryIntBranch {
                            op: test,
                            lhs,
                            rhs,
                            target,
                        }
                        | I::BinaryIntBranchIf {
                            op: test,
                            lhs,
                            rhs,
                            target,
                        } => {
                            let left = regs[lhs.index() & (WINDOW - 1)];
                            need!(left.is_int48());
                            let order = order_small(left, WordVal::small(rhs));
                            let holds = HOLDS[test as usize & 31] & order != 0;
                            let wide = function.word.aux[op.imm as usize];
                            if holds == matches!(wide, I::BinaryIntBranchIf { .. }) {
                                jump!(target.0);
                            }
                        }
                        I::FinallyCall { state, target, .. } => {
                            // The block returns to the word behind this one.
                            let state = state.index() & (WINDOW - 1);
                            need!(!regs[state].is_rc());
                            regs[state] = WordVal::small(ip as i32);
                            jump!(target.0);
                        }
                        I::FinallyReturn { state } => {
                            let state = state.index() & (WINDOW - 1);
                            let saved = regs[state];
                            need!(saved.is_int48());
                            regs[state] = WordVal::UNDEF;
                            jump!(saved.small_int());
                        }
                        _ => leave!(Exit::Slow),
                    },
                    CAST => {
                        let value = read!(op.b);
                        let result = self.heap.cast_plain(op.c, value);
                        need!(!result.is_undef());
                        set!(op.a, result);
                    }
                    INSTANCE_OF | INSTANCE_OF_BRANCH | INSTANCE_OF_BRANCH_IF => {
                        let value = read!(if op.op == INSTANCE_OF { op.b } else { op.a });
                        need!(value.is_object());
                        let class = self.heap.objects.data[value.handle() as usize].class;
                        let Some(answer) = self.caches[sites + ip - 1].get(class) else {
                            leave!(Exit::Slow);
                        };
                        if op.op == INSTANCE_OF {
                            set!(op.a, WordVal::bool(answer != 0));
                        } else if (answer != 0) == (op.op == INSTANCE_OF_BRANCH_IF) {
                            jump!(op.imm);
                        }
                    }
                    FETCH_CLASS_CONSTANT => {
                        let (constant, _) = self.caches[sites + ip - 1].found(called_class);
                        need!(constant != GENERAL);
                        let ConstantState::Value(value) =
                            self.class_constants[constant as usize].value
                        else {
                            leave!(Exit::Slow);
                        };
                        set!(op.a, self.heap.own(value));
                    }
                    CMP_INT_BRANCH | IDENT_CONST_BRANCH | NOT_IDENT_CONST_BRANCH => {
                        let left = read!(op.a);
                        let right = if op.op == CMP_INT_BRANCH {
                            WordVal::small(i32::from(op.imm as i16))
                        } else {
                            self.constants[usize::from(op.imm as u16)]
                        };
                        let holds = if left.both_int48(right) {
                            HOLDS[usize::from(op.c & 31)] & order_small(left, right) != 0
                        } else {
                            match self.heap.holds(op.c & 31, left, right) {
                                Some(holds) => holds,
                                None => leave!(Exit::Slow),
                            }
                        };
                        if holds == (op.c & 32 != 0) {
                            let target = (op.imm as u32) >> 16;
                            // The form with a condition register, which is
                            // not read again, has a short target.
                            jump!(if op.c & 128 != 0 {
                                target & 0xFF
                            } else {
                                target
                            });
                        }
                    }
                    INC_DEC_LOCAL => {
                        let before = regs[usize::from(op.b)];
                        need!(before.is_int48());
                        let delta = if op.c & 1 == 0 { 1 } else { -1 };
                        let Some(after) = WordVal::int48(before.small_int() + delta) else {
                            leave!(Exit::Slow);
                        };
                        regs[usize::from(op.b)] = after;
                        set!(op.a, if op.c & 2 != 0 { before } else { after });
                    }
                    INC_LOCAL_JUMP => {
                        let before = regs[usize::from(op.a)];
                        need!(before.is_int48());
                        let delta = i64::from(op.b as i8);
                        let Some(after) = WordVal::int48(before.small_int() + delta) else {
                            leave!(Exit::Slow);
                        };
                        regs[usize::from(op.a)] = after;
                        jump!(op.imm);
                    }
                    JUMP => jump!(op.imm),
                    JUMP_IF | JUMP_IF_NOT => {
                        let value = regs[usize::from(op.a)];
                        let truth = if value == WordVal::TRUE {
                            true
                        } else if value == WordVal::FALSE {
                            false
                        } else {
                            need!(!value.is_undef() && !value.is_ref() && !value.is_object());
                            need!(!value.is_nan());
                            let truth = self.is_truthy(value);
                            reload!();
                            truth
                        };
                        if truth == (op.op == JUMP_IF) {
                            jump!(op.imm);
                        }
                    }
                    JUMP_IF_NULL | JUMP_IF_NOT_NULL => {
                        if read!(op.a).is_null() == (op.op == JUMP_IF_NULL) {
                            jump!(op.imm);
                        }
                    }
                    FETCH_THIS => {
                        need!(this != NONE);
                        let value = self.object_word(this);
                        let value = self.heap.own(value);
                        reload!();
                        set!(op.a, value);
                    }
                    FETCH_PROP | FETCH_PROP_THIS => {
                        let through_this = op.c & 8 != 0;
                        // `FetchThis` into a temporary that is cleared again.
                        need!(op.c & 48 == 0 || op.c & 32 != 0 && !regs[usize::from(op.b)].is_rc());
                        let handle = if through_this || op.c & 16 != 0 {
                            this
                        } else {
                            let object = read!(op.b);
                            need!(object.is_object());
                            object.handle()
                        };
                        need!(handle != NONE);
                        let object = &self.heap.objects.data[handle as usize];
                        let Some(slot) = self.caches[sites + ip - 1].get(object.class) else {
                            leave!(Exit::UnknownProperty {
                                class: object.class,
                                path: PathId(op.imm as u32),
                                write: false,
                            });
                        };
                        let value = object.slots.get(slot as usize).copied().unwrap_or_default();
                        let value = self.heap.deref(value);
                        need!(!value.is_undef());
                        if op.c & 32 != 0 {
                            regs[usize::from(op.b)] = WordVal::UNDEF;
                        }
                        set!(op.a, self.heap.own(value));
                    }
                    ASSIGN_PROP | ASSIGN_PROP_THIS => {
                        let (through_this, scratch) = if op.op == ASSIGN_PROP {
                            (op.c & 1 != 0, 0)
                        } else {
                            (true, op.c & 48)
                        };
                        need!(
                            scratch == 0 || scratch & 32 != 0 && !regs[usize::from(op.b)].is_rc()
                        );
                        let handle = if through_this {
                            this
                        } else {
                            let object = read!(op.b);
                            need!(object.is_object());
                            object.handle()
                        };
                        need!(handle != NONE);
                        let value = read!(op.a);
                        let object = &mut self.heap.objects.data[handle as usize];
                        let Some(packed) = self.caches[sites + ip - 1].get(object.class) else {
                            leave!(Exit::UnknownProperty {
                                class: object.class,
                                path: PathId(op.imm as u32),
                                write: true,
                            });
                        };
                        need!(mask_of(packed).intersects(value.type_bit()));
                        let Some(slot) = object.slots.get_mut(slot_of(packed)) else {
                            leave!(Exit::Slow);
                        };
                        need!(!slot.is_ref());
                        let old = std::mem::replace(slot, value);
                        self.heap.own(value);
                        if scratch & 32 != 0 {
                            regs[usize::from(op.b)] = WordVal::UNDEF;
                        }
                        release!(old);
                    }
                    INC_DEC_PROP => {
                        let handle = if op.c & 4 != 0 {
                            this
                        } else {
                            let object = read!(op.b);
                            need!(object.is_object());
                            object.handle()
                        };
                        need!(handle != NONE);
                        let object = &mut self.heap.objects.data[handle as usize];
                        let Some(packed) = self.caches[sites + ip - 1].get(object.class) else {
                            leave!(Exit::UnknownProperty {
                                class: object.class,
                                path: PathId(op.imm as u32),
                                write: true,
                            });
                        };
                        let Some(slot) = object.slots.get_mut(slot_of(packed)) else {
                            leave!(Exit::Slow);
                        };
                        let before = *slot;
                        need!(before.is_int48());
                        let delta = if op.c & 1 == 0 { 1 } else { -1 };
                        let Some(after) = WordVal::int48(before.small_int() + delta) else {
                            leave!(Exit::Slow);
                        };
                        *slot = after;
                        set!(op.a, if op.c & 2 != 0 { before } else { after });
                    }
                    ASSIGN_OP_PATH => {
                        let path = &function.source.paths[op.imm as usize];
                        let handle = match path.base {
                            PathBase::This { .. } => this,
                            PathBase::Register(register) => {
                                let object = regs[register.index() & (WINDOW - 1)];
                                need!(object.is_object());
                                object.handle()
                            }
                            _ => NONE,
                        };
                        need!(handle != NONE && path.steps.len() == 1);
                        let right = read!(op.b);
                        let class = self.heap.objects.data[handle as usize].class;
                        let Some(packed) = self.caches[sites + ip - 1].get(class) else {
                            leave!(Exit::UnknownProperty {
                                class,
                                path: PathId(op.imm as u32),
                                write: true,
                            });
                        };
                        let Some(result) = self.update_slot(handle, packed, op.c, right) else {
                            leave!(Exit::Slow);
                        };
                        reload!();
                        set!(op.a, result);
                    }
                    ASSIGN_PATH => {
                        let value = read!(op.a);
                        let path = &function.source.paths[op.imm as usize];
                        if let [Step::Property(_), last] = path.steps[..] {
                            // `$this->items[$key] = $value`
                            let handle = match path.base {
                                PathBase::This { .. } => this,
                                PathBase::Register(register) => {
                                    let object = regs[register.index() & (WINDOW - 1)];
                                    need!(object.is_object());
                                    object.handle()
                                }
                                _ => NONE,
                            };
                            need!(handle != NONE);
                            let class = self.heap.objects.data[handle as usize].class;
                            let Some(packed) = self.caches[sites + ip - 1].get(class) else {
                                leave!(Exit::UnknownProperty {
                                    class,
                                    path: PathId(op.imm as u32),
                                    write: true,
                                });
                            };
                            let key = match last {
                                Step::Index(key) => read!(key.0 as u8),
                                Step::Append => WordVal::UNDEF,
                                _ => leave!(Exit::Slow),
                            };
                            let Some(old) =
                                self.heap.set_nested(handle, slot_of(packed), key, value)
                            else {
                                leave!(Exit::Slow);
                            };
                            release!(old);
                            continue;
                        }
                        let [Step::Index(index)] = path.steps[..] else {
                            leave!(Exit::Slow);
                        };
                        let PathBase::Register(array) = path.base else {
                            leave!(Exit::Slow);
                        };
                        let array = array.index() & (WINDOW - 1);
                        let held = regs[array];
                        need!(held.is_array());
                        let key = read!(index.0 as u8);
                        let own = self.heap.separate(held);
                        regs[array] = own;
                        mask |= 1 << (array & 63);
                        self.heap.own(value);
                        let mut old = WordVal::UNDEF;
                        if !self.heap.set_element(own, key, value, &mut old) {
                            // Not the last reference: the register has one.
                            let _ = self.heap.disown(value);
                            leave!(Exit::Slow);
                        }
                        release!(old);
                    }
                    FETCH | ISSET_PATH | FETCH_BRANCH_NULL | FETCH_BRANCH_NOT_NULL => {
                        let branches = op.op == FETCH_BRANCH_NULL || op.op == FETCH_BRANCH_NOT_NULL;
                        let path = if branches { op.imm & 0xFFFF } else { op.imm };
                        let mode = if op.op == ISSET_PATH {
                            FetchMode::Isset as u8
                        } else {
                            op.b
                        };
                        let path = &function.source.paths[path as usize];
                        let value = self.fetch_cached(path, mode, sites + ip - 1);
                        reload!();
                        need!(!value.is_undef());
                        if op.op == ISSET_PATH {
                            set!(op.a, WordVal::bool(!value.is_null()));
                            continue;
                        }
                        let null = value.is_null();
                        if branches && null == (op.op == FETCH_BRANCH_NULL) {
                            jump!((op.imm as u32) >> 16);
                        }
                        set!(op.a, self.heap.own(value));
                    }
                    ISSET_LOCAL => {
                        let unset = self.heap.deref(regs[usize::from(op.b)]).is_unset();
                        set!(op.a, WordVal::bool(!unset));
                    }
                    FETCH_INDEX | FETCH_DIM_CONST => {
                        let array = regs[usize::from(op.b)];
                        let (index, mode) = if op.op == FETCH_INDEX {
                            (read!(op.c), op.imm as u8 & 7)
                        } else {
                            need!(!regs[usize::from(op.c)].is_rc());
                            let index = self.constants[usize::from(op.imm as u16)];
                            need!(!index.is_rc());
                            regs[usize::from(op.c)] = index;
                            (index, (op.imm >> 16) as u8 & 7)
                        };
                        let value = self.heap.element(array, index, mode);
                        need!(!value.is_undef());
                        set!(op.a, self.heap.own(value));
                    }
                    NEW_ARRAY => {
                        let capacity = u16::from_le_bytes([op.b, op.c]);
                        let array = match capacity {
                            0 => WordVal::EMPTY_ARR,
                            u16::MAX => self.heap.empty_array(0),
                            room => self.heap.empty_array(room.into()),
                        };
                        set!(op.a, array);
                    }
                    ITER_START => {
                        let array = read!(op.a);
                        need!(array.is_array());
                        let started = self.heap.start_plain(array);
                        set!(op.b, started);
                    }
                    ITER_NEXT | ITER_NEXT_KEYED => {
                        let keyed = op.op == ITER_NEXT_KEYED;
                        let (target, iterator) = if keyed { (op.b, op.c) } else { (op.a, op.b) };
                        need!(!regs[usize::from(target)].is_ref());
                        need!(!keyed || !regs[usize::from(op.a)].is_ref());
                        let iterator = regs[usize::from(iterator)];
                        let Some((key, value)) = self.heap.next_plain(iterator, keyed) else {
                            leave!(Exit::Slow);
                        };
                        if value.is_undef() {
                            jump!(op.imm);
                            continue;
                        }
                        if keyed {
                            // The old value goes before the old key.
                            mask |= u64::from(value.is_rc()) << (target & 63);
                            let old = std::mem::replace(&mut regs[usize::from(target)], value);
                            release_now!(old);
                            set!(op.a, key);
                        } else {
                            set!(target, value);
                        }
                    }
                    ECHO | ECHO_TAKE => {
                        let value = read!(op.a);
                        need!(self.heap.print(value, &mut self.output));
                        if op.op == ECHO_TAKE {
                            set!(op.a, WordVal::UNDEF);
                        }
                    }
                    RECEIVE_DEFAULT => {
                        if !regs[usize::from(op.a)].is_undef() {
                            jump!(op.imm);
                        }
                    }
                    INIT_CALL | INIT_STATIC_CALL => {
                        let (target, class) = self.caches[sites + ip - 1].found(called_class);
                        need!(target != GENERAL);
                        if op.op == INIT_CALL && target & NATIVE != 0 {
                            self.prepare_native(target);
                            reload!();
                            continue;
                        }
                        let passes_this = target & PASSES_THIS != 0;
                        need!(!passes_this || this != NONE);
                        let target = target & !PASSES_THIS;
                        let next = code[ip];
                        if next.op == CALL {
                            // Without arguments there is nothing to prepare,
                            // and the caller's own `$this` is borrowed.
                            ip += 1;
                            let this = if passes_this { this } else { NONE };
                            let value = leaf!(target, class, this);
                            if !value.is_undef() {
                                set!(next.a, self.heap.own(value));
                                continue;
                            }
                            leave!(Exit::Call(Entry {
                                function: target,
                                argc: 0,
                                this,
                                class,
                                dst: next.a.into(),
                                flags: if next.b != 0 { FRAME_DISCARDS } else { 0 },
                            }));
                        }
                        let mut receiver = WordVal::UNDEF;
                        if passes_this {
                            receiver = self.object_word(this);
                            self.heap.own(receiver);
                        }
                        self.prepare(target, receiver, class, false);
                        reload!();
                    }
                    INIT_METHOD_CALL => {
                        let object = read!(op.a);
                        need!(object.is_object());
                        let class = self.heap.objects.data[object.handle() as usize].class;
                        let Some(target) = self.caches[sites + ip - 1].get(class) else {
                            leave!(Exit::UnknownMethod(class, NameId(op.imm as u32)));
                        };
                        need!(target != GENERAL);
                        self.heap.own(object);
                        self.prepare(target, object, class, false);
                        reload!();
                    }
                    NEW => {
                        let (target, class) = self.caches[sites + ip - 1].found(called_class);
                        need!(target != GENERAL);
                        let next = code[ip];
                        let takes_nothing = next.op == CALL;
                        need!(takes_nothing || target != NO_CONSTRUCTOR);
                        let object = self.make_object(class);
                        if !takes_nothing {
                            self.prepare(target, object, class, true);
                            reload!();
                            continue;
                        }
                        reload!();
                        ip += 1;
                        if target == NO_CONSTRUCTOR {
                            set!(next.a, object);
                            continue;
                        }
                        let discards = if next.b != 0 { FRAME_DISCARDS } else { 0 };
                        leave!(Exit::Call(Entry {
                            function: target,
                            argc: 0,
                            this: object.handle(),
                            class,
                            dst: next.a.into(),
                            flags: discards | FRAME_CONSTRUCTS | FRAME_OWNS_THIS,
                        }));
                    }
                    INIT_DYNAMIC_CALL => {
                        let callable = read!(op.a);
                        let prepared = self.prepare_closure(callable);
                        reload!();
                        need!(prepared);
                    }
                    SEND_PATH => {
                        let Some(pending) = self.pending.last() else {
                            leave!(Exit::Slow);
                        };
                        let at = self.top - base;
                        need!(pending.by_value && at < WINDOW);
                        let path = &function.source.paths[op.imm as usize];
                        let value = self.fetch_cached(path, FetchMode::Read as u8, sites + ip - 1);
                        reload!();
                        need!(!value.is_undef());
                        regs[at] = self.heap.own(value);
                        self.top += 1;
                        if let Some(pending) = self.pending.last_mut() {
                            pending.argc += 1;
                        }
                    }
                    SEND_VALUE | SEND_TAKE | SEND_CONST | SEND_LOCAL | SEND_CALL => {
                        let taken = op.op == SEND_TAKE || op.op == SEND_CALL && op.c & 2 != 0;
                        let src = if op.op == SEND_CALL { op.b } else { op.a };
                        let Some(pending) = self.pending.last_mut() else {
                            leave!(Exit::Slow);
                        };
                        let at = self.top - base;
                        need!(pending.by_value && at < WINDOW);
                        let value = if op.op == SEND_CONST {
                            self.constants[op.imm as usize]
                        } else {
                            read!(src)
                        };
                        if taken && !regs[usize::from(src)].is_ref() {
                            regs[usize::from(src)] = WordVal::UNDEF;
                        } else {
                            need!(!taken);
                            self.heap.own(value);
                        }
                        regs[at] = value;
                        pending.argc += 1;
                        self.top += 1;
                        if op.op != SEND_CALL {
                            continue;
                        }
                        let Some(entry) = self.ready_call(op.a, op.c & 4 != 0) else {
                            leave!(Exit::Prepared(op.a, op.c & 4 != 0));
                        };
                        leave!(Exit::Call(entry));
                    }
                    CALL => {
                        let Some(entry) = self.ready_call(op.a, op.b != 0) else {
                            leave!(Exit::Prepared(op.a, op.b != 0));
                        };
                        leave!(Exit::Call(entry));
                    }
                    CALL_DIRECT => {
                        // Bits of `count: 6, result: 1, by_copy: 1`.
                        let count = usize::from(op.c & 63);
                        let top = self.top - base;
                        need!(top + count < WINDOW);
                        let first = usize::from(op.b);
                        let by_copy = op.c & 128 != 0;
                        // All or nothing: an argument the general way has to
                        // look at leaves the registers as they are.
                        let plain = (first..first + count).all(|at| {
                            !regs[at & (WINDOW - 1)].is_ref() && !regs[at & (WINDOW - 1)].is_undef()
                        });
                        need!(plain);
                        for at in 0..count {
                            let from = (first + at) & (WINDOW - 1);
                            let value = regs[from];
                            if by_copy {
                                self.heap.own(value);
                            } else {
                                regs[from] = WordVal::UNDEF;
                            }
                            regs[(top + at) & (WINDOW - 1)] = value;
                        }
                        leave!(Exit::Call(Entry {
                            function: op.imm as u32 + 1,
                            argc: count as u32,
                            this: NONE,
                            class: NONE,
                            dst: op.a.into(),
                            flags: if op.c & 64 != 0 { FRAME_DISCARDS } else { 0 },
                        }));
                    }
                    CALL_THIS_METHOD_0..=CALL_METHOD_3 => {
                        let site = &function.word.sites[op.imm as usize];
                        let on_this = op.op <= CALL_THIS_METHOD_2;
                        let count = usize::from(
                            op.op
                                - if on_this {
                                    CALL_THIS_METHOD_0
                                } else {
                                    CALL_METHOD_0
                                },
                        );
                        let receiver = site.receiver.index() & (WINDOW - 1);
                        let handle = if on_this {
                            this
                        } else {
                            let object = regs[receiver];
                            need!(object.is_object());
                            object.handle()
                        };
                        need!(handle != NONE);
                        let class = self.heap.objects.data[handle as usize].class;
                        let Some(target) = self.caches[sites + ip - 1].get(class) else {
                            leave!(Exit::UnknownMethod(class, site.method));
                        };
                        let top = self.top - base;
                        need!(target != GENERAL && top + count < WINDOW);
                        if count == 0 {
                            let value = leaf!(target, class, handle);
                            if !value.is_undef() {
                                self.heap.own(value);
                                if !on_this && op.c != 0 {
                                    let object =
                                        std::mem::replace(&mut regs[receiver], WordVal::UNDEF);
                                    release_now!(object);
                                }
                                set!(op.a, value);
                                continue;
                            }
                        }
                        let first = site.first_argument as usize;
                        let arguments = &function.word.arguments[first..first + count];
                        let register = |at: usize| arguments[at].register().index() & (WINDOW - 1);
                        let plain = (0..count).all(|at| {
                            let value = regs[register(at)];
                            !value.is_undef() && !value.is_ref()
                        });
                        need!(plain);
                        for at in 0..count {
                            let value = self.heap.own(regs[register(at)]);
                            regs[(top + at) & (WINDOW - 1)] = value;
                        }
                        let mut flags = if op.b != 0 { FRAME_DISCARDS } else { 0 };
                        if !on_this {
                            flags |= FRAME_OWNS_THIS;
                            let object = regs[receiver];
                            if op.c != 0 {
                                regs[receiver] = WordVal::UNDEF;
                            } else {
                                self.heap.own(object);
                            }
                        }
                        leave!(Exit::Call(Entry {
                            function: target,
                            argc: count as u32,
                            this: handle,
                            class,
                            dst: op.a.into(),
                            flags,
                        }));
                    }
                    CALL_FRAMELESS_0..=CALL_FRAMELESS_3 => {
                        // Defining a function in a namespace ends the use of
                        // kernels.
                        need!(self.namespace_epoch == program.namespace_epoch);
                        let (_, kernel) = program.kernels[op.imm as usize];
                        let count = op.op - CALL_FRAMELESS_0;
                        let argument = |at: u8| {
                            if at < count {
                                regs[usize::from(op.b.wrapping_add(at))]
                            } else {
                                WordVal::UNDEF
                            }
                        };
                        let arguments = [argument(0), argument(1), argument(2)];
                        // A kernel that throws records the line.
                        if let Some(frame) = self.frames.last_mut() {
                            frame.ip = ip as u32;
                        }
                        let [a, b, c] = arguments;
                        let result = kernel(self, a, b, c);
                        reload!();
                        need!(result.is_value());
                        for (at, argument) in (0..count).zip(arguments) {
                            regs[usize::from(op.b.wrapping_add(at))] = WordVal::UNDEF;
                            release_now!(argument);
                        }
                        set!(op.a, result.val());
                        if self.deferred.is_some() {
                            leave!(Exit::Deferred);
                        }
                    }
                    RETURN | RETURN_LOCAL => {
                        let value = regs[usize::from(op.a)];
                        need!(!value.is_undef());
                        if !returns.intersects(value.type_bit()) {
                            need!(value.is_object() && frame_returns_class);
                            let fits = self.returns_object(function, value);
                            reload!();
                            need!(fits);
                        }
                        regs[usize::from(op.a)] = WordVal::UNDEF;
                        leave!(Exit::Return(value));
                    }
                    RETURN_NULL | RETURN_INT | RETURN_BOOL | RETURN_CONST => {
                        let value = match op.op {
                            RETURN_NULL => WordVal::NULL,
                            RETURN_INT => WordVal::small(op.imm),
                            RETURN_BOOL => WordVal::bool(op.a != 0),
                            _ => self.constants[op.imm as usize],
                        };
                        need!(returns.intersects(value.type_bit()));
                        leave!(Exit::Return(self.heap.own(value)));
                    }
                    _ => leave!(Exit::Slow),
                }
            };

            let frame = self.frames.last_mut().expect("the frame that ran");
            frame.ip = ip as u32;
            frame.rc_mask |= mask;
            let result = match exit {
                Exit::Call(entry) => {
                    if self.enter_plain(entry) {
                        continue 'frame;
                    }
                    self.enter_general(entry)
                }
                Exit::Return(value) => match self.leave_plain(value) {
                    Ok(true) => continue 'frame,
                    Ok(false) => match self.finish_return(value)? {
                        Some(value) => return Ok(value),
                        None => continue 'frame,
                    },
                    Err(error) => Err(error),
                },
                Exit::Dead(value) => {
                    self.release_dead(value);
                    self.check_deferred()
                }
                Exit::DeadInSet(value, first, others) => self.release_set(value, first, others),
                Exit::Deferred => self.check_deferred(),
                Exit::Prepared(dst, discard) => self.make_call(dst.into(), discard).map(|_| ()),
                Exit::UnknownMethod(class, method) => {
                    self.learn_method(sites + ip - 1, class, method);
                    // The same word again, now that the site knows.
                    self.frame_mut().ip -= 1;
                    continue 'frame;
                }
                Exit::UnknownProperty { class, path, write } => {
                    self.learn_property(sites + ip - 1, class, path, write);
                    self.slow(op).map(|_| ())
                }
                Exit::Slow => match self.slow(op) {
                    Ok(Flow::Return(value)) => match self.finish_return(value)? {
                        Some(value) => return Ok(value),
                        None => Ok(()),
                    },
                    Ok(Flow::Jump(target)) => {
                        self.frame_mut().ip = target;
                        Ok(())
                    }
                    Ok(Flow::Next | Flow::Entered) => Ok(()),
                    Err(error) => Err(error),
                },
            };
            if let Err(error) = result {
                self.unwind(error)?;
            }
        }
    }

    /// Enters a function whose arguments need no conversion: pushes a frame
    /// over the arguments where they are. `false` when the general entry has
    /// to look at them; nothing has changed then.
    #[inline(always)]
    fn enter_plain(&mut self, entry: Entry) -> bool {
        let program = self.program;
        let linked = &program.functions[entry.function as usize];
        if !linked.simple || entry.argc < linked.required || entry.argc > linked.parameters {
            return false;
        }
        let base = self.top;
        let argc = entry.argc as usize;
        let top = base + linked.registers as usize;
        if top + 2 * WINDOW > self.stack.len() {
            // The general call makes room, or ends endless recursion.
            return false;
        }
        let mut rc_mask = 0;
        for (at, accepted) in linked.masks[..argc].iter().enumerate() {
            let value = self.stack[base + at];
            if !accepted.intersects(value.type_bit()) && !self.argument_fits(linked, at, value) {
                return false;
            }
            rc_mask |= u64::from(value.is_rc()) << at;
        }
        self.stack[base + argc..base + linked.locals as usize].fill(WordVal::UNDEF);
        self.frames.push(WordFrame {
            rc_mask,
            func_id: entry.function,
            base: base as u32,
            ip: 0,
            this_handle: entry.this,
            called_class: entry.class,
            dst: entry.dst,
            flags: entry.flags,
            argc: entry.argc as u16,
            step: 0,
            silence: self.silence,
        });
        self.top = top;
        true
    }

    /// Whether an object has a class the parameter asks for. `self` and
    /// `parent` mean the class of the callee, which is not running yet, so
    /// those are left to the general entry.
    #[inline(never)]
    fn argument_fits(&self, linked: &LinkedFunction<'_>, at: usize, value: WordVal) -> bool {
        let Some(ty) = linked.source.parameters[at]
            .ty
            .filter(|_| value.is_object())
        else {
            return false;
        };
        if self.type_hits[ty.index()].get() == self.heap.object(value).class {
            return true;
        }
        !self.is_relative(ty) && self.matches_type(value, ty)
    }

    #[inline(never)]
    fn returns_object(&self, linked: &LinkedFunction<'_>, value: WordVal) -> bool {
        linked.source.return_type.is_some_and(|ty| {
            self.type_hits[ty.index()].get() == self.heap.object(value).class
                || self.matches_type(value, ty)
        })
    }

    /// Whether a type names `self`, `parent` or `static`.
    fn is_relative(&self, ty: TypeId) -> bool {
        let words = [self.words.self_, self.words.parent, self.words.static_];
        let classes = &self.program.unit.types[ty.index()].classes;
        classes
            .iter()
            .any(|name| words.contains(&self.lower_names[name.index()]))
    }

    /// Checks the class of an object, and remembers it for the next object
    /// when the type means the same everywhere.
    #[cold]
    #[inline(never)]
    fn matches_type(&self, value: WordVal, ty: TypeId) -> bool {
        let matches = self.matches_classes(value, ty, self.scope());
        if matches && !self.is_relative(ty) {
            self.type_hits[ty.index()].set(self.heap.object(value).class);
        }
        matches
    }

    /// Enters a function the way every other caller does.
    #[cold]
    #[inline(never)]
    fn enter_general(&mut self, entry: Entry) -> Res {
        let mut this = WordVal::UNDEF;
        if entry.this != NONE {
            this = self.object_word(entry.this);
            if entry.flags & FRAME_OWNS_THIS == 0 {
                self.heap.own(this);
            }
        }
        let pending = Pending {
            this,
            class: entry.class,
            base: self.top as u32,
            argc: entry.argc,
            ..Pending::new(Callee::User(entry.function))
        };
        self.enter(entry.function, &pending, entry.dst, entry.flags)
    }

    /// Leaves a function entered from PHP code: releases its registers and
    /// gives the result to the caller. `false` when the frame is of another
    /// kind; nothing has changed then.
    #[inline(always)]
    fn leave_plain(&mut self, value: WordVal) -> Res<bool> {
        let frame = *self.frame();
        if frame.flags & (FRAME_STOP | FRAME_WIDE | FRAME_EXTRA_ARGUMENTS) != 0 {
            return Ok(false);
        }
        let value = match value.is_rc() && frame.flags & FRAME_DISCARDS != 0 {
            true => self.discard_result(frame, value),
            false => value,
        };
        let base = frame.base as usize;
        // A destructor that runs now was called by the caller, as PHP has it.
        self.frames.pop();
        let mut left = frame.rc_mask;
        while left != 0 {
            let at = base + left.trailing_zeros() as usize;
            left &= left - 1;
            let old = std::mem::replace(&mut self.stack[at], WordVal::UNDEF);
            if !self.heap.let_go(old) {
                self.release_dead(old);
            }
        }
        let mut result = value;
        if frame.flags & FRAME_OWNS_THIS != 0 {
            let this = self.object_word(frame.this_handle);
            // `new` gives the object itself, and the frame's reference to it.
            let done = if frame.flags & FRAME_CONSTRUCTS != 0 {
                std::mem::replace(&mut result, this)
            } else {
                this
            };
            if !self.heap.let_go(done) {
                self.release_dead(done);
            }
        }
        self.top = base;
        if self.deferred.is_some() {
            self.drop_quietly(result);
            return self.check_deferred().map(|()| true);
        }
        let caller = self
            .frames
            .last_mut()
            .expect("another function made the call");
        caller.rc_mask |= u64::from(result.is_rc()) << (frame.dst & 63);
        let at = caller.base as usize + usize::from(frame.dst);
        let old = std::mem::replace(&mut self.stack[at], result);
        if !self.heap.let_go(old) {
            self.release_dead(old);
            self.check_deferred()?;
        }
        Ok(true)
    }

    /// The innermost prepared call, when it is of a function of the program.
    #[inline(never)]
    fn ready_call(&mut self, dst: u8, discard: bool) -> Option<Entry> {
        let pending = self.pending.pop_if(|pending| {
            matches!(pending.callee, Callee::User(_))
                && pending.magic.is_undef()
                && pending.closure.is_undef()
        })?;
        let Callee::User(function) = pending.callee else {
            return None;
        };
        let mut flags = if discard { FRAME_DISCARDS } else { 0 };
        if pending.constructs {
            flags |= FRAME_CONSTRUCTS;
        }
        let mut this = NONE;
        if pending.this.is_object() {
            flags |= FRAME_OWNS_THIS;
            this = pending.this.handle();
        }
        // The arguments are on the stack; the callee's window starts there.
        self.top = pending.base as usize;
        Some(Entry {
            function,
            argc: pending.argc,
            this,
            class: pending.class,
            dst: dst.into(),
            flags,
        })
    }

    /// Frees one value and empties the registers of a `ClearSet` that are
    /// left.
    #[cold]
    #[inline(never)]
    fn release_set(&mut self, value: WordVal, first: u16, mut others: u32) -> Res {
        self.release_dead(value);
        while others != 0 {
            let register = first + 1 + others.trailing_zeros() as u16;
            others &= others - 1;
            let old = self.take(register);
            self.drop_quietly(old);
        }
        self.check_deferred()
    }

    /// Finds what `$object->method()` means for a class and keeps it at the
    /// call site. A method the fast way cannot call is kept as such.
    #[cold]
    #[inline(never)]
    fn learn_method(&mut self, site: usize, class: u32, method: NameId) {
        let name = self.lower_names[method.index()];
        let scope = self.scope();
        let linked = &self.classes[class as usize];
        let mut found = linked.methods.get(&name);
        // A private method of the running class goes before a subclass's.
        if scope != NONE
            && scope != class
            && let Some(own) = self.classes[scope as usize].methods.get(&name)
            && own.visibility == Visibility::Private
            && own.declaring == scope
            && self.is_subclass(class, scope)
        {
            found = Some(own);
        }
        let target = found
            .filter(|method| {
                !method.is_static && !method.is_abstract && self.may_call(method, scope)
            })
            .and_then(|method| match method.callee {
                Callee::User(function) => Some(function),
                _ => None,
            })
            .filter(|&function| {
                let parameters = &self.program.functions[function as usize].source.parameters;
                parameters.iter().all(|parameter| !parameter.by_reference)
            });
        self.caches[site].put(class, target.unwrap_or(GENERAL));
    }

    /// Finds the slot the first step of a path means for a class, and keeps
    /// it at the site when reading or writing it needs nothing else.
    #[cold]
    #[inline(never)]
    fn learn_property(&mut self, site: usize, class: u32, path: PathId, write: bool) {
        let path = &self.function().source.paths[path.index()];
        let Some(&Step::Property(name)) = path.steps.first() else {
            return;
        };
        let name = self.names[name.index()];
        let scope = self.scope();
        let Found::Slot(slot) = self.find_property(class, name, scope) else {
            return;
        };
        if !write {
            self.caches[site].put(class, slot);
            return;
        }
        let linked = &self.classes[class as usize];
        let property = &linked.properties[slot as usize];
        if property.readonly
            || linked.magic.set.is_some()
            || slot > 0xFFFF
            || !self.may_access(property.set_visibility, property.declaring, scope)
        {
            return;
        }
        let accepted = match property.ty {
            None => ANY,
            Some(ty) => match self.program.unit.types[ty.index()].mask {
                TypeMask::MIXED => ANY,
                mask => mask,
            },
        };
        self.caches[site].put(class, pack_slot(slot, accepted));
    }

    /// `$object->name op= $right` on a slot the site knows: the new value,
    /// once more for the expression. `None` has changed nothing.
    #[inline(never)]
    fn update_slot(&mut self, handle: u32, packed: u32, op: u8, right: WordVal) -> Option<WordVal> {
        let slots = &self.heap.objects.data[handle as usize].slots;
        let current = slots.get(slot_of(packed)).copied()?;
        if current.is_ref() || current.is_undef() {
            return None;
        }
        let accepted = mask_of(packed);
        let result = if op == CONCAT {
            if !accepted.intersects(TypeMask::STRING) {
                return None;
            }
            // Gives up the reference the slot has.
            let result = self.heap.extend(current, right);
            if result.is_undef() {
                return None;
            }
            result
        } else {
            let result = self.heap.operate(op, current, right);
            if result.is_undef() {
                return None;
            }
            if !accepted.intersects(result.type_bit()) {
                self.heap.let_go(result);
                return None;
            }
            // A number or short string at most, so this frees it whole.
            self.heap.let_go(current);
            result
        };
        self.heap.objects.data[handle as usize].slots[slot_of(packed)] = result;
        Some(self.heap.own(result))
    }

    /// Reads a path whose every step is plain, with the slots of the last two
    /// properties kept at the site. `UNDEF` leaves it to the general way. The
    /// value stays where it is.
    #[inline(never)]
    fn fetch_cached(&mut self, path: &Path, mode: u8, site: usize) -> WordVal {
        // Each step may be of another class, so the key has both.
        let key = |at: usize, class: u32| class | (at as u32) << 24;
        let quiet = mode != FetchMode::Read as u8 && mode != FetchMode::Destructure as u8;
        let frame = *self.frame();
        let register = |vm: &Self, register: Reg| {
            vm.heap
                .deref(vm.stack[frame.base as usize + register.index()])
        };
        let mut value = match path.base {
            PathBase::This { .. } if frame.this_handle != NONE => {
                self.object_word(frame.this_handle)
            }
            PathBase::Register(base) => register(self, base),
            _ => return WordVal::UNDEF,
        };
        if value.is_undef() && quiet {
            return WordVal::NULL;
        }
        for (at, step) in path.steps.iter().enumerate() {
            if value.is_null() && quiet {
                return value;
            }
            value = match *step {
                Step::Index(index) => {
                    let index = register(self, index);
                    self.heap.element(value, index, mode)
                }
                Step::Property(name) if value.is_object() => {
                    let class = self.heap.object(value).class;
                    let slot = if let Some(slot) = self.caches[site].get(key(at, class)) {
                        slot
                    } else {
                        let scope = self.scope();
                        let found = self.find_property(class, self.names[name.index()], scope);
                        let Found::Slot(slot) = found else {
                            return WordVal::UNDEF;
                        };
                        self.caches[site].put(key(at, class), slot);
                        slot
                    };
                    let slots = &self.heap.object(value).slots;
                    self.heap.deref(slots[slot as usize])
                }
                _ => return WordVal::UNDEF,
            };
            if value.is_undef() {
                return value;
            }
        }
        value
    }
}
