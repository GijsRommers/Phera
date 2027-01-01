//! Arguments that stay the caller's.
//!
//! A parameter that its function only reads needs no value of its own: the
//! caller waits, so the register the argument is in keeps it until the call
//! returns. The callee's register then has the number of the caller's heap
//! slot, as the slot of `$this` has long been shared. Nothing is copied,
//! counted or released for it. A frame has one bit per parameter that is
//! borrowed in this way (`Entered::borrowed`).
//!
//! PHP code cannot tell: an argument is destroyed after its call either way,
//! because the caller has it for longer. Who leaves Tier 2 gives every frame
//! its own handles first ([`FastStack::own_borrowed`]).

use phera_value::Value;

use crate::classes::ClassTable;
use crate::code_table::CodeTable;
use crate::fast_tier::oop::takes_value;
use crate::fast_tier::stack::{Bits, Entered, FastFrame, FastStack, Tags, WINDOW};
use crate::fast_tier::{
    CALL_ASSIGNS, CALL_COPIES, FastFunction, FastOp, Op, STATIC_WRITE, StaticCall, TAG_CONST,
    TAG_HEAP, TAG_UNINIT,
};

/// One bit per register that `ops` never write, empty or change in place, of
/// the first `parameters` and at most eight.
pub(super) fn kept_parameters(
    ops: &[FastOp],
    static_calls: &[StaticCall],
    argument_registers: &[u8],
    parameters: usize,
) -> u8 {
    let mut kept = u8::MAX
        .checked_shr(8 - parameters.min(8) as u32)
        .unwrap_or(0);
    for &op in ops {
        if kept == 0 {
            break;
        }
        kept &= !changed_by(op, static_calls, argument_registers);
    }
    kept
}

/// The registers below eight that `op` can write, empty or change in place.
/// What a `return` gives away is for the return to see to.
fn changed_by(op: FastOp, static_calls: &[StaticCall], argument_registers: &[u8]) -> u8 {
    let bit = |register: u8| 1u8.checked_shl(u32::from(register)).unwrap_or(0);
    let bits = |first: u8, count: u8| {
        (first..first.saturating_add(count)).fold(0, |bits, register| bits | bit(register))
    };
    let taken_by = |site: i32| {
        let Some(call) = static_calls.get(site as usize) else {
            return u8::MAX;
        };
        let first = call.first_argument as usize;
        argument_registers
            .iter()
            .skip(first)
            .take(call.arguments as usize)
            .enumerate()
            .filter(|(index, _)| call.taken >> (index & 15) & 1 != 0)
            .fold(0, |bits, (_, &register)| bits | bit(register))
    };
    let (a, b, c) = (op.a, op.b, op.c);
    match op.op {
        // These work on several registers, or on an array where it is.
        Op::EnterScalarLoop
        | Op::OfferScalarLoop
        | Op::EnterListLoop
        | Op::ArrSetInt
        | Op::Arr2DSetInt
        | Op::ArrAddAssignInt
        | Op::ArrAddFromArr
        | Op::ArrAddFromArrLoop
        | Op::Arr2DMulAddLoop
        | Op::ArrUnsetStepLoop
        | Op::ArrSetRegStepLoop
        | Op::ArrPush
        | Op::ArrPushFromArr
        | Op::ArrUnsetInt => u8::MAX,

        Op::IncLoopLtImm
        | Op::IncLoopLeImm
        | Op::DecLoopGeImm
        | Op::DecLoopGtImm
        | Op::IncLoopLtReg
        | Op::IncLoopLeReg
        | Op::DecLoopGeReg
        | Op::DecLoopGtReg
        | Op::AddF64
        | Op::SubF64
        | Op::MulF64
        | Op::DivF64
        | Op::MulF64Imm
        | Op::AddF64Imm
        | Op::SubF64Imm
        | Op::AddNum
        | Op::SubNum
        | Op::MulNum
        | Op::DivNum
        | Op::ModInt
        | Op::BitAnd
        | Op::BitOr
        | Op::BitXor
        | Op::Shl
        | Op::Shr
        | Op::AddImm
        | Op::SubImm
        | Op::MulImm
        | Op::ModImm
        | Op::BitAndImm
        | Op::BitOrImm
        | Op::BitXorImm
        | Op::ShlImm
        | Op::ShrImm
        | Op::MulAddAssign
        | Op::LoadInt
        | Op::LoadF64
        | Op::LoadBool
        | Op::LoadNull
        | Op::LoadConstRef
        | Op::NewArray
        | Op::Move
        | Op::Assign
        | Op::Clear
        | Op::NegNum
        | Op::NotBool
        | Op::BitNotInt
        | Op::CastInt
        | Op::CastFloat
        | Op::CastBool
        | Op::StrLen
        | Op::IncLocalFast
        | Op::DecLocalFast
        | Op::CmpNum
        | Op::ArrGetInt
        | Op::Arr2DGetInt
        | Op::ArrPropGet
        | Op::FetchProp
        | Op::PropAddAssign
        | Op::IncDecProp
        | Op::FetchThis
        | Op::NewObj0
        | Op::FinishNew
        | Op::IterEnd => bit(a),

        // The second operand can be a temporary that they empty.
        Op::AddAssign
        | Op::SubAssign
        | Op::MulAssign
        | Op::StrAppend
        | Op::AssignTake
        | Op::IncDecLocal
        | Op::IterNext => bit(a) | bit(b),
        Op::IterNextKeyed | Op::CallSelf2 => bit(a) | bit(b) | bit(c),
        Op::IterStart => bits(b, 2),
        Op::SendNew => bit(a),

        Op::CallSelf1 => bit(a) | bit(b),
        Op::CallNoop | Op::CallFast if c & CALL_COPIES != 0 => bit(a),
        Op::CallNoop | Op::CallFast => bit(a) | bits(b, c & !(CALL_COPIES | CALL_ASSIGNS)),
        // The receiver can be a temporary that the call takes.
        Op::CallMethod if c & 1 != 0 => bit(a) | bit(b),
        Op::CallMethod => bit(a),
        Op::CallStatic | Op::CallDynamic => bit(a) | taken_by(op.imm),

        Op::StaticProp if c != STATIC_WRITE => bit(a),
        Op::NewValue => bit(a),

        // A named variable keeps its value when a property gets it.
        Op::AssignProp
        | Op::StaticProp
        | Op::PropArrPush
        | Op::Echo
        | Op::BeginNew
        | Op::Jump
        | Op::JumpIf
        | Op::JumpIfNot
        | Op::JumpIfNull
        | Op::JumpIfNotNull
        | Op::BranchCmp
        | Op::BranchLtImm
        | Op::BranchLeImm
        | Op::BranchGtImm
        | Op::BranchGeImm
        | Op::BranchEqImm
        | Op::BranchNeImm
        | Op::BranchIdentImm
        | Op::BranchNotIdentImm
        | Op::ReturnReg
        | Op::RetIntImm
        | Op::ReturnNull
        | Op::Deopt => 0,
    }
}

/// Whether a call that takes the arguments in `taken` out of their registers
/// can lend `callee` argument `index`: never one after the eighth, for which
/// [`Entered`] has no bit.
#[inline(always)]
pub(super) fn can_lend(callee: &FastFunction, taken: u16, index: usize) -> bool {
    index < 8 && (callee.kept_params & !(taken as u8)) >> index & 1 != 0
}

/// Goes on with the arguments of a call of `callee`, from `index` on, for as
/// long as each is a heap value to lend or a scalar that its parameter takes as
/// it is. Answers the first that is neither, and the frame with its mark for
/// each that it borrows.
#[inline(never)]
pub(super) fn lend(
    (code, classes, callee): (&CodeTable, &ClassTable, &FastFunction),
    (arguments, taken): (&[u8], u16),
    (t, v, heap): (&mut Tags, &mut Bits, &[Option<Value>]),
    (first, mut index): (usize, usize),
    mut entered: Entered,
) -> (usize, Entered) {
    while let Some(&register) = arguments.get(index) {
        let from = register as usize;
        let tag = t[from];
        if tag == TAG_HEAP && can_lend(callee, taken, index) {
            let Some(Some(value)) = heap.get(v[from] as usize) else {
                break;
            };
            if value.is_reference() || !takes_value(code, classes, callee, index, value) {
                break;
            }
            entered = entered.borrowing(index);
        } else if tag == TAG_CONST || callee.accepts[index] >> (tag & 7) & 1 == 0 {
            // A literal of another file is for the caller to look up.
            break;
        }
        t[(first + index) & (WINDOW - 1)] = tag;
        v[(first + index) & (WINDOW - 1)] = v[from];
        index += 1;
    }
    (index, entered)
}

impl<const DUE: bool> FastStack<DUE> {
    /// Empties the registers of the frame at `base` that hold what is its
    /// caller's. If the frame returns one of them (`result`, in heap slot
    /// `slot`), answers the slot of a copy for the caller.
    #[inline]
    pub(crate) fn give_back(
        &mut self,
        (base, entered): (usize, Entered),
        result: Option<u8>,
        slot: u64,
    ) -> u64 {
        let borrowed = entered.borrowed();
        let mut left = borrowed;
        while left != 0 {
            self.tags[base + left.trailing_zeros() as usize] = TAG_UNINIT;
            left &= left - 1;
        }
        match result {
            Some(register) if register < 8 && borrowed >> register & 1 != 0 => self.copied(slot),
            _ => slot,
        }
    }

    /// The slot of a new handle on the value in heap slot `slot`.
    #[inline(never)]
    fn copied(&mut self, slot: u64) -> u64 {
        let value = self.heap[slot as usize].as_ref();
        let value = crate::fast::duplicate(value.expect("the caller's register has a value"));
        u64::from(self.alloc_heap(value))
    }

    /// Gives every frame above the entry frame its own handles on what it
    /// borrows: each of `waiting`, and the running one.
    pub(crate) fn own_borrowed(&mut self, waiting: &[FastFrame], running: (usize, Entered)) {
        let waiting = waiting
            .iter()
            .map(|frame| (frame.base as usize, frame.entered));
        for (base, entered) in waiting.chain([running]) {
            let mut left = entered.borrowed();
            while left != 0 {
                let register = base + left.trailing_zeros() as usize;
                debug_assert_eq!(self.tags[register], TAG_HEAP, "a borrowed argument is kept");
                self.bits[register] = self.copied(self.bits[register]);
                left &= left - 1;
            }
        }
    }
}
