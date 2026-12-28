//! Methods that do one thing, in the few bytes that a call site keeps.
//!
//! ```php
//! public function add(int $by): int { return $this->total + $by; }
//! public function hit(): void { $this->hits++; }
//! public function setName(string $name): static { $this->name = $name; return $this; }
//! ```
//!
//! Each reads one or two values, has at most one operator, writes at most one
//! property, and answers with the result, `$this` or nothing. A
//! [`MethodStep`] says so with the property slots of the class that the site
//! has seen, so a call reads and writes them without another look at a class,
//! a name or the bytecode.
//!
//! Nothing here warns, throws, converts or calls PHP code. A call that needs
//! that gets its frame and starts from the beginning, so a step knows its
//! answer before it writes the property.

use phera_value::Shared;
use std::cell::Cell;

use phera_bytecode::{
    BinaryOp, FetchMode, IncDec, Instruction as I, MethodSite, PathId, Reg, SiteArgument, TypeMask,
};
use phera_value::{Object, SlotRead, Value};
use smallvec::SmallVec;

use super::step_operands::{
    Operand, compute, computes, property, read, receive, returned, returned_nothing,
};
use crate::classes::property_table::PackedProp;
use crate::classes::{Class, ClassIndex, ClassTable};
use crate::code_table::{CodeTable, FunctionIndex};
use crate::unit_caches::{MethodExpression, PropSite, SiteOutcome, SiteRecord};

/// One value that a step reads: a kind in the upper bits, below them the
/// number of a parameter or of a property slot, or an integer. Kept as bytes,
/// so that a [`MethodStep`] fits beside the tag of the outcome it is in.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) struct Term([u8; 2]);

impl Term {
    const BITS: u32 = 13;
    const MASK: u16 = (1 << Self::BITS) - 1;
    const PARAMETER: u16 = 0;
    const PROPERTY: u16 = 1;
    const INTEGER: u16 = 2;
    const NULL: Self = Self::new(3, 0);
    const FALSE: Self = Self::new(4, 0);
    const TRUE: Self = Self::new(5, 0);

    const fn new(kind: u16, number: u16) -> Self {
        Self((kind << Self::BITS | number & Self::MASK).to_le_bytes())
    }

    #[inline(always)]
    fn kind(self) -> u16 {
        u16::from_le_bytes(self.0) >> Self::BITS
    }

    #[inline(always)]
    fn number(self) -> u16 {
        u16::from_le_bytes(self.0) & Self::MASK
    }

    /// The integer in the lower bits, in two's complement.
    fn integer(value: i32) -> Option<Self> {
        let limit = 1 << (Self::BITS - 1);
        (-limit..limit)
            .contains(&value)
            .then_some(Self::new(Self::INTEGER, value as u16))
    }

    /// The number of an [`Self::INTEGER`].
    #[inline(always)]
    fn literal(self) -> i64 {
        let unused = u16::BITS - Self::BITS;
        i64::from((self.number() << unused) as i16 >> unused)
    }

    #[inline(always)]
    fn load<'v>(self, object: &Object, parameters: &[Operand<'v>; 2]) -> Option<Operand<'v>> {
        let number = self.number();
        Some(match self.kind() {
            Self::PARAMETER => parameters[usize::from(number) & 1],
            Self::PROPERTY => return read(object, number),
            Self::INTEGER => Operand::Int(self.literal()),
            _ => match self {
                Self::NULL => Operand::Null,
                Self::FALSE => Operand::Bool(false),
                _ => Operand::Bool(true),
            },
        })
    }
}

/// What the method answers.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Answer {
    /// The value it computed, or read when there is no operator.
    Result,
    /// The first value it read (`$this->n++`).
    First,
    This,
    /// `return;`, or the end of the body.
    Nothing,
    Null,
    False,
    True,
}

/// `[$this->target =] first [operator second]`, and the answer.
#[derive(Clone, Copy)]
pub(crate) struct MethodStep {
    first: Term,
    second: Term,
    operator: Option<BinaryOp>,
    /// The number of a property slot, or [`Self::NO_TARGET`].
    target: u8,
    answer: Answer,
}

const _: () = assert!(size_of::<MethodStep>() == 7);

/// What a register holds while [`MethodStep::of`] reads the bytecode.
#[derive(Clone, Copy)]
enum Known {
    Unset,
    Term(Term),
    Result,
    First,
    This,
}

/// Whether the body has only instructions that a step can have, up to its
/// return. A site that sees many classes asks for its methods again and
/// again, so this comes before any property is looked up.
fn reads_like_a_step(body: &[I]) -> bool {
    /// More than any step has, `$this->a = $this->b + $c; return $this;`
    /// with what clears its registers included.
    const MOST: usize = 12;
    let end = body
        .iter()
        .take(MOST)
        .position(|instruction| matches!(instruction, I::Return { .. } | I::ReturnNull));
    end.is_some_and(|end| {
        body[..end].iter().all(|instruction| {
            matches!(
                instruction,
                I::Nop
                    | I::Clear { .. }
                    | I::ClearSet { .. }
                    | I::LoadInt { .. }
                    | I::LoadNull { .. }
                    | I::LoadBool { .. }
                    | I::FetchThis { .. }
                    | I::Move { .. }
                    | I::Assign { .. }
                    | I::AssignTake { .. }
                    | I::FetchProp { is_this: true, .. }
                    | I::Binary { .. }
                    | I::BinaryInt { .. }
                    | I::AssignProp { is_this: true, .. }
                    | I::AssignOpPath { .. }
                    | I::IncDecProp { is_this: true, .. }
            )
        })
    })
}

impl MethodStep {
    const NO_TARGET: u8 = u8::MAX;

    /// The most registers of such a method (a power of two).
    const REGISTERS: usize = 8;

    /// `function` as a step for a call at `site` on objects of `class`, if it
    /// is one. The caller has checked that the site may call it.
    #[cold]
    #[inline(never)]
    pub(crate) fn of(
        code: &CodeTable,
        classes: &ClassTable,
        function: FunctionIndex,
        site: &MethodSite,
        class: &Class,
    ) -> Option<Self> {
        let facts = code.facts(function);
        let parameters = facts.parameters;
        if parameters > 2
            || facts.required != parameters
            || site.arguments != parameters
            || facts.registers as usize > Self::REGISTERS
            || !super::method_expression::plain_signature(code, function)
            || !reads_like_a_step(&facts.instructions)
        {
            return None;
        }
        let property = |path: PathId, allows: fn(PackedProp) -> bool| {
            super::method_expression::readable_property(code, classes, function, class, path)
                .filter(|&property| allows(property))
                .and_then(|property| u8::try_from(property.slot()).ok())
                .filter(|&slot| slot != Self::NO_TARGET)
        };
        let readable = |path| property(path, |_| true);
        let writable = |path| property(path, PackedProp::is_plain_writable);
        let slot_term = |slot: u8| Term::new(Term::PROPERTY, u16::from(slot));

        let at = |register: Reg| register.index() & (Self::REGISTERS - 1);
        let mut known = [Known::Unset; Self::REGISTERS];
        let mut fetched = SmallVec::<[Term; 2]>::new();
        for (index, register) in known.iter_mut().enumerate().take(parameters as usize) {
            *register = Known::Term(Term::new(Term::PARAMETER, index as u16));
        }
        let mut step = Self {
            first: Term::NULL,
            second: Term::NULL,
            operator: None,
            target: Self::NO_TARGET,
            answer: Answer::Nothing,
        };
        // Reads, then the operator, then the write: a second operator or a
        // read after the write is not a step.
        let writes = |step: &Self| step.target != Self::NO_TARGET;
        let compute = |step: &mut Self, operator, first, second| {
            let (Known::Term(first), Known::Term(second)) = (first, second) else {
                return None;
            };
            if step.operator.is_some() || writes(step) || !computes(operator) {
                return None;
            }
            (step.first, step.second, step.operator) = (first, second, Some(operator));
            Some(())
        };
        for instruction in facts.instructions.iter() {
            match *instruction {
                I::Nop | I::Clear { .. } | I::ClearSet { .. } => {}
                I::LoadInt { dst, value } => {
                    known[at(dst)] = Known::Term(Term::integer(value)?);
                }
                I::LoadNull { dst } => known[at(dst)] = Known::Term(Term::NULL),
                I::LoadBool { dst, value } => {
                    known[at(dst)] = Known::Term(if value { Term::TRUE } else { Term::FALSE });
                }
                I::FetchThis { dst } => known[at(dst)] = Known::This,
                I::Move { dst, src }
                | I::Assign { local: dst, src }
                | I::AssignTake { local: dst, src } => {
                    known[at(dst)] = match known[at(src)] {
                        Known::Unset => return None,
                        value => value,
                    };
                }
                I::FetchProp {
                    dst,
                    path,
                    mode: FetchMode::Read | FetchMode::Quiet,
                    is_this: true,
                    ..
                } if !writes(&step) => {
                    let term = slot_term(readable(path)?);
                    fetched.push(term);
                    known[at(dst)] = Known::Term(term);
                }
                I::Binary { op, dst, lhs, rhs } => {
                    compute(&mut step, op, known[at(lhs)], known[at(rhs)])?;
                    known[at(dst)] = Known::Result;
                }
                I::BinaryInt { op, dst, lhs, rhs } => {
                    let rhs = Known::Term(Term::integer(rhs)?);
                    compute(&mut step, op, known[at(lhs)], rhs)?;
                    known[at(dst)] = Known::Result;
                }
                I::AssignProp {
                    src,
                    path,
                    is_this: true,
                    ..
                } if !writes(&step) => {
                    match known[at(src)] {
                        Known::Term(term) if step.operator.is_none() => {
                            step.first = term;
                            // The same value under any other name is read
                            // again below, so only this register keeps it.
                            known[at(src)] = Known::Result;
                        }
                        Known::Result => {}
                        _ => return None,
                    }
                    step.target = writable(path)?;
                }
                I::AssignOpPath { op, dst, path, src } => {
                    let slot = writable(path)?;
                    compute(&mut step, op, Known::Term(slot_term(slot)), known[at(src)])?;
                    step.target = slot;
                    known[at(dst)] = Known::Result;
                }
                I::IncDecProp {
                    dst,
                    path,
                    mode,
                    is_this: true,
                    ..
                } => {
                    let slot = writable(path)?;
                    let (operator, result) = match mode {
                        IncDec::PreIncrement => (BinaryOp::Add, Known::Result),
                        IncDec::PreDecrement => (BinaryOp::Subtract, Known::Result),
                        IncDec::PostIncrement => (BinaryOp::Add, Known::First),
                        IncDec::PostDecrement => (BinaryOp::Subtract, Known::First),
                    };
                    let one = Known::Term(Term::integer(1)?);
                    compute(&mut step, operator, Known::Term(slot_term(slot)), one)?;
                    step.target = slot;
                    known[at(dst)] = result;
                }
                I::Return { src } => {
                    step.answer = match known[at(src)] {
                        Known::Result => Answer::Result,
                        Known::First => Answer::First,
                        Known::This => Answer::This,
                        Known::Term(Term::NULL) => Answer::Null,
                        Known::Term(Term::FALSE) => Answer::False,
                        Known::Term(Term::TRUE) => Answer::True,
                        _ => return None,
                    };
                    break;
                }
                I::ReturnNull => break,
                _ => return None,
            }
        }
        // The other outcomes of a site have bodies that only return
        // something, or only compute with the arguments.
        let of_object = [step.first, step.second]
            .iter()
            .any(|term| term.kind() == Term::PROPERTY);
        if !writes(&step) && step.answer != Answer::This && !(of_object && step.operator.is_some())
        {
            return None;
        }
        // Reading a property without a value is an error, even for nothing.
        if fetched
            .iter()
            .any(|&term| term != step.first && term != step.second)
        {
            return None;
        }
        if step.answer == Answer::This
            && !super::step_operands::may_return_this(code, classes, function, class)
        {
            return None;
        }
        Some(step)
    }

    /// Whether [`Self::integers`] may run it: every parameter and the return
    /// type take the integers it reads and computes, so a call need not ask.
    pub(crate) fn takes_integers(self, code: &CodeTable, function: FunctionIndex) -> bool {
        let facts = code.facts(function);
        let terms = [Some(self.first), self.operator.map(|_| self.second)];
        let mut read = 0;
        for term in terms.into_iter().flatten() {
            match term.kind() {
                Term::PARAMETER => read |= 1 << term.number(),
                Term::PROPERTY | Term::INTEGER => {}
                _ => return false,
            }
        }
        let integer = TypeMask::INT;
        let typed = facts.typed_parameters();
        let fits = code
            .parameter_masks(function)
            .iter()
            .enumerate()
            .all(|(index, mask)| typed >> index & 1 == 0 || mask.intersects(integer));
        let answers = |mask: TypeMask| match self.answer {
            Answer::Result | Answer::First => mask.intersects(integer),
            Answer::This => true,
            Answer::Nothing => returned_nothing(Some(mask)).is_some(),
            Answer::Null => mask.intersects(TypeMask::NULL),
            Answer::False => mask.intersects(TypeMask::FALSE),
            Answer::True => mask.intersects(TypeMask::TRUE),
        };
        read == (1_u32 << facts.parameters) - 1
            && fits
            && facts.return_mask.is_none_or(answers)
            && self.operator.is_none_or(|operator| {
                matches!(
                    operator,
                    BinaryOp::Add
                        | BinaryOp::Subtract
                        | BinaryOp::Multiply
                        | BinaryOp::Modulo
                        | BinaryOp::BitwiseAnd
                        | BinaryOp::BitwiseOr
                        | BinaryOp::BitwiseXor
                )
            })
    }

    /// Whether [`Self::of_property`] may run it, a step that
    /// [`Self::takes_integers`]: it answers what it computes from a property
    /// and an integer, and writes nothing.
    pub(crate) fn is_of_property(self) -> bool {
        self.first.kind() == Term::PROPERTY
            && self.second.kind() == Term::INTEGER
            && self.operator.is_some()
            && self.target == Self::NO_TARGET
            && self.answer == Answer::Result
    }

    /// The integer that a step which [`Self::is_of_property`] answers for
    /// `object`, if the property holds one.
    #[inline(always)]
    pub(crate) fn of_property(self, object: &Object) -> Option<i64> {
        let SlotRead::Int(value) = object.read_slot_fast(usize::from(self.first.number())) else {
            return None;
        };
        crate::fast::integer_arithmetic(self.operator?, value, self.second.literal())
    }

    /// [`Self::run`] when all it reads are integers, for a step that
    /// [`Self::takes_integers`].
    #[inline(always)]
    pub(crate) fn integers<'v>(
        self,
        object: &Object,
        argument: impl Fn(usize) -> Operand<'v>,
    ) -> Option<Operand<'v>> {
        let load = |term: Term| {
            let value = match term.kind() {
                Term::PARAMETER => argument(usize::from(term.number())),
                Term::PROPERTY => {
                    let slot = usize::from(term.number());
                    return match object.read_slot_copy_fast(slot) {
                        (crate::fast_tier::TAG_INT, bits) => Some(bits as i64),
                        _ => None,
                    };
                }
                _ => return Some(term.literal()),
            };
            match value {
                Operand::Int(integer) => Some(integer),
                _ => None,
            }
        };
        let first = load(self.first)?;
        let result = match self.operator {
            Some(operator) => crate::fast::integer_arithmetic(operator, first, load(self.second)?)?,
            None => first,
        };
        if self.target != Self::NO_TARGET
            && !object.write_slot_int_fast(usize::from(self.target), result, false)
        {
            return None;
        }
        Some(match self.answer {
            Answer::Result => Operand::Int(result),
            Answer::First => Operand::Int(first),
            Answer::This => Operand::This,
            Answer::Nothing | Answer::Null => Operand::Null,
            Answer::False => Operand::Bool(false),
            Answer::True => Operand::Bool(true),
        })
    }

    /// Does it for `object`, an object of the class the step was made for and
    /// no lazy one, with the operands that `argument` gives for the method's
    /// parameters. `None`, with nothing changed, when that takes more than a
    /// step.
    #[inline(always)]
    pub(crate) fn run<'v>(
        self,
        (code, classes): (&CodeTable, &ClassTable),
        function: FunctionIndex,
        object: &Object,
        argument: impl Fn(usize) -> Operand<'v>,
    ) -> Option<Operand<'v>> {
        let facts = code.facts(function);
        let mut parameters = [Operand::Unset; 2];
        let typed = facts.typed_parameters();
        for index in 0..usize::from(facts.parameters).min(2) {
            // A variable without a value warns, also when the body ignores it.
            let value = argument(index);
            if matches!(value, Operand::Unset) {
                return None;
            }
            parameters[index] = if typed >> index & 1 != 0 {
                receive((code, classes), function, index, value)?
            } else {
                value
            };
        }
        let first = self.first.load(object, &parameters)?;
        let result = match self.operator {
            Some(operator) => compute(operator, first, self.second.load(object, &parameters)?)?,
            None => first,
        };
        // Known before the write, after which nothing may fail.
        let answer = match self.answer {
            Answer::Result => returned(facts.return_mask, result)?,
            Answer::First => returned(facts.return_mask, first)?,
            Answer::This => Operand::This,
            Answer::Nothing => returned_nothing(facts.return_mask)?,
            Answer::Null => returned(facts.return_mask, Operand::Null)?,
            Answer::False => returned(facts.return_mask, Operand::Bool(false))?,
            Answer::True => returned(facts.return_mask, Operand::Bool(true))?,
        };
        if self.target != Self::NO_TARGET {
            self.store(classes, object, result)?;
        }
        Some(answer)
    }

    /// Writes the property. Most often it has a value of the same type now, so
    /// its declared type takes this one.
    #[inline(always)]
    fn store(self, classes: &ClassTable, object: &Object, value: Operand<'_>) -> Option<()> {
        let slot = usize::from(self.target);
        let stored = match value {
            Operand::Int(integer) => object.write_slot_int_fast(slot, integer, false),
            Operand::Float(float) => object.write_slot_float_fast(slot, float, false),
            Operand::Value(value) => store_string(object, slot, value),
            _ => false,
        };
        (stored || self.store_other(classes, object, value)).then_some(())
    }

    #[inline(never)]
    fn store_other(self, classes: &ClassTable, object: &Object, value: Operand<'_>) -> bool {
        let value = match value {
            Operand::Null => Value::Null,
            Operand::Bool(flag) => Value::Bool(flag),
            Operand::Int(integer) => Value::Int(integer),
            Operand::Float(float) => Value::Float(float),
            Operand::Value(value) => crate::fast::duplicate(value),
            Operand::Unset | Operand::Property(_) | Operand::This => return false,
        };
        let class = classes.class(ClassIndex::from_number(object.class.class_index()));
        let table = class.property_table();
        let Some(property) = table.by_slot(usize::from(self.target)) else {
            return false;
        };
        // `return $this->price = 5;` answers the float that it became.
        if self.answer == Answer::Result
            && !property.is_untyped()
            && !property
                .type_mask()
                .intersects(crate::types::own_type(&value))
        {
            return false;
        }
        let mut scope_flags = PropSite::PROP_WRITABLE;
        for (holds, flag) in [
            (property.is_untyped(), PropSite::PROP_UNTYPED),
            (property.has_class_type(), PropSite::PROP_HAS_CLASS_TYPE),
            (table.fills_missing_directly(), PropSite::PROP_FILLS_MISSING),
        ] {
            scope_flags |= if holds { flag } else { 0 };
        }
        let site = PropSite {
            class: SiteRecord::address(&object.class),
            scope_flags,
            slot: u16::from(self.target),
            type_mask: property.type_mask(),
        };
        crate::fast_tier::oop::assign_value_fast::<true>(classes, object, site, value)
    }
}

/// Replaces a string by a string.
#[inline(never)]
fn store_string(object: &Object, slot: usize, value: &Value) -> bool {
    let is_string = |value: &Value| matches!(value, Value::String(_) | Value::InternedStr(_));
    is_string(value)
        && object.with_properties(|properties| {
            matches!(properties.slot_entry_fast(slot), Some(Some(old)) if is_string(old))
        }) == Some(true)
        && object
            .write_slot_plain_fast(slot, crate::fast::duplicate(value), false)
            .is_ok()
}

/// The site of `record` calls `function` with other values than integers: it
/// does not try integers first any more.
#[cold]
#[inline(never)]
pub(crate) fn takes_more_than_integers(record: &Cell<SiteRecord>, function: FunctionIndex) {
    let known = record.get();
    if let SiteOutcome::Expression {
        function: target,
        expression: MethodExpression::IntegerStep(step) | MethodExpression::PropertyStep(step),
    } = known.outcome
        && target == function
    {
        let expression = MethodExpression::Step(step);
        let outcome = SiteOutcome::Expression {
            function,
            expression,
        };
        record.set(SiteRecord { outcome, ..known });
    }
}

impl super::execution_loop::Machine<'_> {
    /// [`MethodStep::integers`] for a call in the frame at `base`, or if it
    /// meets something else, [`Self::method_step`].
    #[inline(never)]
    pub(super) fn integer_step(
        &self,
        object: &Shared<Object>,
        function: FunctionIndex,
        step: MethodStep,
        base: usize,
        arguments: &[SiteArgument],
    ) -> Option<Value> {
        match step.integers(object, |index| self.lent(base, arguments, index)) {
            Some(answer) => self.answered(object, function, answer),
            None => self.method_step(object, function, step, base, arguments),
        }
    }

    /// [`MethodStep::run`] for a call in the frame at `base`.
    #[inline(never)]
    pub(super) fn method_step(
        &self,
        object: &Shared<Object>,
        function: FunctionIndex,
        step: MethodStep,
        base: usize,
        arguments: &[SiteArgument],
    ) -> Option<Value> {
        let known = (self.code, &*self.classes);
        let argument = |index| self.lent(base, arguments, index);
        let answer = step.run(known, function, object, argument)?;
        self.answered(object, function, answer)
    }

    #[inline(always)]
    fn lent(&self, base: usize, arguments: &[SiteArgument], index: usize) -> Operand<'_> {
        arguments
            .get(index)
            .and_then(|argument| {
                self.registers
                    .stored_at(base + argument.register().index())?
                    .as_ref()
            })
            .map_or(Operand::Unset, Operand::of)
    }

    #[inline(always)]
    fn answered(
        &self,
        object: &Shared<Object>,
        function: FunctionIndex,
        answer: Operand<'_>,
    ) -> Option<Value> {
        Some(match answer {
            Operand::Unset => return None,
            Operand::Null => Value::Null,
            Operand::Bool(flag) => Value::Bool(flag),
            Operand::Int(integer) => Value::Int(integer),
            Operand::Float(float) => Value::Float(float),
            Operand::Value(value) => crate::fast::duplicate(value),
            Operand::Property(slot) => property(self.code, function, object, slot)?,
            Operand::This => Value::Object(Shared::clone(object)),
        })
    }
}
