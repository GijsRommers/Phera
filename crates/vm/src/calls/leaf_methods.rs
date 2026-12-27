//! Short methods without parameters, evaluated without a frame.
//!
//! ```php
//! public function current(): mixed { return $this->items[$this->position]; }
//! public function valid(): bool    { return $this->position < count($this->items); }
//! public function next(): void     { ++$this->position; }
//! ```
//!
//! The body of such a method only reads properties and elements, compares and
//! counts, jumps forward, and ends in a return or in one integer write to a
//! property. PHP code cannot tell whether that had a frame. A
//! [`LeafMethod`] is the body with its property names resolved to slots of
//! the receiver's class. It is evaluated from the top, and whatever is not
//! as plain as it expects (a missing element, a property that holds a
//! reference, a result to convert) answers `None` before anything has
//! changed: the method then runs from its start in a frame.

use phera_bytecode::{
    BinaryOp, Constant, FetchMode, IncDec, Instruction as I, PathBase, PathId, Reg, Step, SymbolId,
    Target, TypeMask,
};
use phera_extension_api::Registry;
use phera_value::{KeyRef, Object, PhpArray, SlotRead, Value};

use super::fast_calls::{return_fits, returns_class};
use super::fast_named_calls::named_target_at;
use super::method_expression::{plain_signature, readable_property};
use crate::classes::{Class, ClassTable};
use crate::code_table::{CodeTable, FunctionIndex};
use crate::unit_caches::NamedTarget;

/// How many registers a body may use, and how many instructions it may have.
const REGISTERS: usize = 6;
const INSTRUCTIONS: usize = 24;

/// A method body that needs no frame. Registers are the function's own.
pub(crate) struct LeafMethod {
    function: FunctionIndex,
    returns: Option<TypeMask>,
    short: Short,
    steps: Box<[LeafStep]>,
}

/// A body of a single step, which needs no registers either.
enum Short {
    /// `return $this->name;`
    Property { slot: u16 },
    /// `++$this->name;`
    Add { slot: u16, by: i64 },
    /// `return $this->name < $this->other;` of two integers
    Compare {
        op: BinaryOp,
        left: u16,
        right: Operand,
    },
    /// Anything else.
    None,
}

/// The right side of a comparison.
#[derive(Clone, Copy)]
enum Operand {
    Slot(u16),
    Int(i32),
}

impl Short {
    fn of(steps: &[LeafStep], returns: Option<TypeMask>) -> Self {
        use LeafStep as S;
        let whole = returns.is_none_or(|mask| mask.contains(TypeMask::BOOL));
        let (left, op, right, to, value) = match *steps {
            [S::Add { slot, by }, ..] => return Self::Add { slot, by },
            [S::Property { to, slot }, S::Return { value }, ..] if to == value => {
                return Self::Property { slot };
            }
            [
                S::Property { to: a, slot: left },
                S::Property { to: b, slot: right },
                S::Binary {
                    op,
                    to,
                    left: first,
                    right: second,
                },
                S::Return { value },
                ..,
            ] if a != b && (a, b) == (first, second) => (left, op, Operand::Slot(right), to, value),
            [
                S::Property { to: a, slot: left },
                S::BinaryInt {
                    op,
                    to,
                    left: first,
                    right,
                },
                S::Return { value },
                ..,
            ] if a == first => (left, op, Operand::Int(right), to, value),
            _ => return Self::None,
        };
        if whole && to == value && compare(op, 0, 0).is_some() {
            Self::Compare { op, left, right }
        } else {
            Self::None
        }
    }
}

/// How PHP compares two integers; `None` when `op` is no comparison.
#[inline(always)]
fn compare(op: BinaryOp, left: i64, right: i64) -> Option<bool> {
    Some(match op {
        BinaryOp::Less => left < right,
        BinaryOp::LessEqual => left <= right,
        BinaryOp::Greater => left > right,
        BinaryOp::GreaterEqual => left >= right,
        BinaryOp::Equal | BinaryOp::Identical => left == right,
        BinaryOp::NotEqual | BinaryOp::NotIdentical => left != right,
        _ => return None,
    })
}

/// One instruction of such a body. Jumps go forward, to a step.
enum LeafStep {
    /// A literal; none of them has a destructor or an identity.
    Load {
        to: u8,
        value: Value,
    },
    /// `$this->name`
    Property {
        to: u8,
        slot: u16,
    },
    /// `$this->name[key]`; a quiet read of a missing element gives null, and
    /// `isset()` true or null, as `Fetch` does.
    Element {
        to: u8,
        slot: u16,
        key: u8,
        mode: ElementRead,
    },
    /// `count($this->name)`, where the site calls the built-in.
    Ask {
        to: u8,
        slot: u16,
        question: Question,
        symbol: SymbolId,
        after: usize,
    },
    Binary {
        op: BinaryOp,
        to: u8,
        left: u8,
        right: u8,
    },
    BinaryInt {
        op: BinaryOp,
        to: u8,
        left: u8,
        right: i32,
    },
    /// Goes to `target` when the comparison gives `when`.
    Compare {
        op: BinaryOp,
        left: u8,
        right: u8,
        when: bool,
        target: u8,
    },
    CompareInt {
        op: BinaryOp,
        left: u8,
        right: i32,
        when: bool,
        target: u8,
    },
    /// Goes to `target` when the value is null (or is not).
    IfNull {
        value: u8,
        null: bool,
        target: u8,
    },
    /// Goes to `target` when the boolean is `when`.
    If {
        value: u8,
        when: bool,
        target: u8,
    },
    Jump {
        target: u8,
    },
    Return {
        value: u8,
    },
    ReturnNull,
    /// `$this->name += by`, and the end of the body.
    Add {
        slot: u16,
        by: i64,
    },
    /// `$this->name += value` of integers, and the end of the body.
    AddValue {
        slot: u16,
        value: u8,
        subtract: bool,
    },
    /// `$this->name = value` of an integer, and the end of the body.
    Set {
        slot: u16,
        value: u8,
    },
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum ElementRead {
    Plain,
    Quiet,
    Isset,
}

/// What a built-in without effects says about an array.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Question {
    Count,
    Current,
    Key,
}

impl Question {
    fn of(name: &str) -> Option<Self> {
        Some(match name {
            "count" => Self::Count,
            "current" => Self::Current,
            "key" => Self::Key,
            _ => return None,
        })
    }

    fn name(self) -> &'static str {
        match self {
            Self::Count => "count",
            Self::Current => "current",
            Self::Key => "key",
        }
    }

    fn answer(self, array: &PhpArray) -> Value {
        match self {
            Self::Count => Value::Int(array.len() as i64),
            Self::Current => array
                .current()
                .map_or(Value::Bool(false), |value| value.deref().clone()),
            Self::Key => array.key().map_or(Value::Null, Value::from),
        }
    }
}

fn register(reg: Reg) -> Option<u8> {
    (reg.index() < REGISTERS).then_some(reg.index() as u8)
}

/// Resolves the names of one method body.
struct Resolver<'a> {
    code: &'a CodeTable,
    classes: &'a ClassTable,
    function: FunctionIndex,
    class: &'a Class,
}

impl LeafMethod {
    /// The body of `function`, a public method without parameters, for an
    /// object of `class`; `None` when it needs a frame.
    pub(crate) fn resolve(
        code: &CodeTable,
        classes: &ClassTable,
        function: FunctionIndex,
        class: &Class,
    ) -> Option<Self> {
        let facts = code.facts(function);
        let body = facts.instructions.as_ref();
        if body.len() > INSTRUCTIONS
            || usize::from(facts.registers) > REGISTERS
            || facts.parameters != 0
            || !plain_signature(code, function)
        {
            return None;
        }
        let resolver = Resolver {
            code,
            classes,
            function,
            class,
        };
        // The step that each instruction starts at.
        let mut starts = Vec::with_capacity(body.len());
        let mut steps = Vec::with_capacity(body.len());
        let mut at = 0;
        while at < body.len() {
            starts.push((at, steps.len()));
            at += resolver.step(body, at, &mut steps)?;
        }
        // The targets are still positions of instructions. One in the middle
        // of what became a single step is none.
        let step_at = |position: usize| {
            let (_, step) = starts.iter().find(|&&(at, _)| at == position)?;
            u8::try_from(*step).ok()
        };
        for step in &mut steps {
            match step {
                LeafStep::Compare { target, .. }
                | LeafStep::CompareInt { target, .. }
                | LeafStep::IfNull { target, .. }
                | LeafStep::If { target, .. }
                | LeafStep::Jump { target } => *target = step_at(usize::from(*target))?,
                _ => {}
            }
        }
        Some(Self {
            function,
            returns: facts.return_mask(),
            short: Short::of(&steps, facts.return_mask()),
            steps: steps.into_boxed_slice(),
        })
    }
}

// Falling off the end is different from returning an explicit null, even
// when the declared type is nullable or mixed.
fn accepts_fallthrough(returns: Option<TypeMask>) -> bool {
    returns.is_none_or(|mask| mask.intersects(TypeMask::VOID))
}

impl Resolver<'_> {
    fn slot(&self, path: PathId) -> Option<u16> {
        let property = readable_property(self.code, self.classes, self.function, self.class, path)?;
        u16::try_from(property.slot()).ok()
    }

    fn written(&self, path: PathId) -> Option<u16> {
        let property = readable_property(self.code, self.classes, self.function, self.class, path)?;
        (property.is_plain_writable() && property.allows_int())
            .then(|| u16::try_from(property.slot()).ok())?
    }

    /// The array property and the key register of `$this->name[$key]`.
    fn element(&self, path: PathId) -> Option<(u16, u8)> {
        let path = self.code.function(self.function).paths.get(path.index())?;
        let (PathBase::This { .. }, [Step::Property(name), Step::Index(key)]) =
            (path.base, path.steps.as_slice())
        else {
            return None;
        };
        let scope = self.code.facts(self.function).class();
        let key_of = self.code.unit_prop_key(self.function, *name);
        let property = self.class.property_table().resolve(key_of, scope)?;
        if !property.visible_to(scope, self.classes) || !property.is_plain_readable() {
            return None;
        }
        Some((u16::try_from(property.slot()).ok()?, register(*key)?))
    }

    /// Whether the body ends at `at`, except for registers to clear.
    fn ends(&self, body: &[I], at: usize) -> Option<()> {
        let rest = body.get(at..)?;
        let end = rest
            .iter()
            .position(|op| !matches!(op, I::Clear { .. } | I::ClearSet { .. }))?;
        let returns_nothing = accepts_fallthrough(self.code.facts(self.function).return_mask());
        (matches!(rest.get(end), Some(I::ReturnNull)) && returns_nothing).then_some(())
    }

    /// Adds the steps for the instruction at `at`; answers how many
    /// instructions they stand for.
    fn step(&self, body: &[I], at: usize, steps: &mut Vec<LeafStep>) -> Option<usize> {
        let forward = |target: Target| {
            (target.index() > at)
                .then(|| u8::try_from(target.index()).ok())
                .flatten()
        };
        let load = |dst: Reg, value: Value| {
            Some(LeafStep::Load {
                to: register(dst)?,
                value,
            })
        };
        let step = match *body.get(at)? {
            // The values go when the evaluation ends. Each is a copy of what
            // the object still holds, or a scalar.
            I::Clear { .. } | I::ClearSet { .. } => return Some(1),
            I::LoadInt { dst, value } => load(dst, Value::Int(value.into()))?,
            I::LoadBool { dst, value } => load(dst, Value::Bool(value))?,
            I::LoadNull { dst } => load(dst, Value::Null)?,
            I::LoadConst { dst, constant } => {
                let unit = self.code.unit(self.function);
                let value = match unit.constants.get(constant.index())? {
                    Constant::Null => Value::Null,
                    Constant::Bool(value) => Value::Bool(*value),
                    Constant::Int(value) => Value::Int(*value),
                    Constant::Float(value) => Value::Float(*value),
                    Constant::String(_) | Constant::Array(_) => return None,
                };
                load(dst, value)?
            }
            I::FetchProp {
                dst,
                path,
                mode: FetchMode::Read,
                is_this: true,
                ..
            } => LeafStep::Property {
                to: register(dst)?,
                slot: self.slot(path)?,
            },
            I::Fetch { dst, path, mode } => {
                let mode = match mode {
                    FetchMode::Read => ElementRead::Plain,
                    FetchMode::Quiet => ElementRead::Quiet,
                    FetchMode::Isset => ElementRead::Isset,
                    _ => return None,
                };
                let (slot, key) = self.element(path)?;
                LeafStep::Element {
                    to: register(dst)?,
                    slot,
                    key,
                    mode,
                }
            }
            I::InitCall { function } => {
                let (I::SendPath { path }, I::Call { dst, .. }) =
                    (*body.get(at + 1)?, *body.get(at + 2)?)
                else {
                    return None;
                };
                let symbol = self
                    .code
                    .unit(self.function)
                    .symbols
                    .get(function.index())?;
                let name = symbol.fallback.as_deref().unwrap_or(&symbol.name);
                steps.push(LeafStep::Ask {
                    to: register(dst)?,
                    slot: self.slot(path)?,
                    question: Question::of(name)?,
                    symbol: function,
                    after: at + 1,
                });
                return Some(3);
            }
            I::Binary { op, dst, lhs, rhs } => LeafStep::Binary {
                op,
                to: register(dst)?,
                left: register(lhs)?,
                right: register(rhs)?,
            },
            I::BinaryInt { op, dst, lhs, rhs } => LeafStep::BinaryInt {
                op,
                to: register(dst)?,
                left: register(lhs)?,
                right: rhs,
            },
            I::BinaryBranch {
                op,
                lhs,
                rhs,
                target,
            } => LeafStep::Compare {
                op,
                left: register(lhs)?,
                right: register(rhs)?,
                when: false,
                target: forward(target)?,
            },
            I::BinaryBranchIf {
                op,
                lhs,
                rhs,
                target,
            } => LeafStep::Compare {
                op,
                left: register(lhs)?,
                right: register(rhs)?,
                when: true,
                target: forward(target)?,
            },
            I::BinaryIntBranch {
                op,
                lhs,
                rhs,
                target,
            } => LeafStep::CompareInt {
                op,
                left: register(lhs)?,
                right: rhs,
                when: false,
                target: forward(target)?,
            },
            I::BinaryIntBranchIf {
                op,
                lhs,
                rhs,
                target,
            } => LeafStep::CompareInt {
                op,
                left: register(lhs)?,
                right: rhs,
                when: true,
                target: forward(target)?,
            },
            I::JumpIfNull { value, target, .. } => LeafStep::IfNull {
                value: register(value)?,
                null: true,
                target: forward(target)?,
            },
            I::JumpIfNotNull { value, target, .. } => LeafStep::IfNull {
                value: register(value)?,
                null: false,
                target: forward(target)?,
            },
            I::JumpIf { condition, target } => LeafStep::If {
                value: register(condition)?,
                when: true,
                target: forward(target)?,
            },
            I::JumpIfNot { condition, target } => LeafStep::If {
                value: register(condition)?,
                when: false,
                target: forward(target)?,
            },
            I::Jump { target } => LeafStep::Jump {
                target: forward(target)?,
            },
            I::Return { src } => LeafStep::Return {
                value: register(src)?,
            },
            I::ReturnNull => LeafStep::ReturnNull,
            // A write is the last thing the body does, or it needs a frame.
            I::IncDecProp {
                path,
                mode,
                is_this: true,
                ..
            } => {
                self.ends(body, at + 1)?;
                LeafStep::Add {
                    slot: self.written(path)?,
                    by: match mode {
                        IncDec::PreIncrement | IncDec::PostIncrement => 1,
                        IncDec::PreDecrement | IncDec::PostDecrement => -1,
                    },
                }
            }
            I::AssignOpPath {
                op: op @ (BinaryOp::Add | BinaryOp::Subtract),
                path,
                src,
                ..
            } => {
                self.ends(body, at + 1)?;
                LeafStep::AddValue {
                    slot: self.written(path)?,
                    value: register(src)?,
                    subtract: op == BinaryOp::Subtract,
                }
            }
            I::AssignProp {
                src,
                path,
                is_this: true,
                ..
            } => {
                self.ends(body, at + 1)?;
                LeafStep::Set {
                    slot: self.written(path)?,
                    value: register(src)?,
                }
            }
            _ => return None,
        };
        steps.push(step);
        Some(1)
    }
}

impl LeafMethod {
    /// What the method returns for `object`, with its one write made.
    /// `None`, with nothing changed, when it needs a frame this time.
    #[inline]
    pub(super) fn answer(
        &self,
        tables: (&CodeTable, &ClassTable, &Registry),
        object: &Object,
    ) -> Option<Value> {
        let int = |slot: u16| match object.read_slot_fast(usize::from(slot)) {
            SlotRead::Int(value) => Some(value),
            _ => None,
        };
        let value = match self.short {
            Short::Property { slot } => {
                let value = match object.read_slot_fast(usize::from(slot)) {
                    SlotRead::Int(value) => Value::Int(value),
                    SlotRead::Float(value) => Value::Float(value),
                    SlotRead::Value(value) => value,
                    _ => return None,
                };
                self.returned(tables, object, value)?
            }
            Short::Add { slot, by } => {
                object.inc_dec_slot_int_fast(usize::from(slot), by, false)?;
                Value::Null
            }
            Short::Compare { op, left, right } => {
                let right = match right {
                    Operand::Slot(slot) => int(slot),
                    Operand::Int(value) => Some(value.into()),
                };
                match int(left).zip(right) {
                    Some((left, right)) => Value::Bool(compare(op, left, right)?),
                    None => self.evaluate(tables, object)?,
                }
            }
            Short::None => self.evaluate(tables, object)?,
        };
        tables.0.record_hot_if_enabled(self.function);
        Some(value)
    }

    /// `value` as the method's result, when it needs no conversion to the
    /// declared type.
    #[inline(always)]
    fn returned(
        &self,
        (code, classes, _): (&CodeTable, &ClassTable, &Registry),
        object: &Object,
        value: Value,
    ) -> Option<Value> {
        let fits = self.returns.is_none_or(|mask| {
            return_fits(mask, &value)
                || value.is_object()
                    && returns_class((code, classes), self.function, &value, class_of(object))
        });
        fits.then_some(value)
    }

    /// Runs the steps.
    #[inline(never)]
    fn evaluate(
        &self,
        tables: (&CodeTable, &ClassTable, &Registry),
        object: &Object,
    ) -> Option<Value> {
        let (code, _, registry) = tables;
        let mut held = [const { Value::Null }; REGISTERS];
        let mut at = 0;
        let value = loop {
            let step = self.steps.get(at)?;
            at += 1;
            match *step {
                LeafStep::Load { to, ref value } => {
                    held[usize::from(to)] = crate::fast::duplicate(value);
                }
                LeafStep::Property { to, slot } => {
                    held[usize::from(to)] = match object.read_slot_fast(usize::from(slot)) {
                        SlotRead::Int(value) => Value::Int(value),
                        SlotRead::Float(value) => Value::Float(value),
                        SlotRead::Value(value) => value,
                        _ => return None,
                    };
                }
                LeafStep::Element {
                    to,
                    slot,
                    key,
                    mode,
                } => {
                    let key = KeyRef::of(&held[usize::from(key)])?;
                    let element = object.with_properties(|properties| {
                        let entry = properties.slot_entry_fast(usize::from(slot))?;
                        let Some(Value::Array(array)) = entry else {
                            return None;
                        };
                        element(key.get(array), mode)
                    })??;
                    held[usize::from(to)] = element;
                }
                LeafStep::Ask {
                    to,
                    slot,
                    question,
                    symbol,
                    after,
                } => {
                    let NamedTarget::Native(id, _) =
                        named_target_at(code, self.function, after, symbol)
                    else {
                        return None;
                    };
                    if registry.function_at(id)?.name != question.name() {
                        return None;
                    }
                    held[usize::from(to)] =
                        object.with_properties(|properties| {
                            match properties.slot_entry_fast(usize::from(slot))? {
                                Some(Value::Array(array)) => Some(question.answer(array)),
                                _ => None,
                            }
                        })??;
                }
                LeafStep::Binary {
                    op,
                    to,
                    left,
                    right,
                } => {
                    held[usize::from(to)] = binary(op, &held, left, right)?;
                }
                LeafStep::BinaryInt {
                    op,
                    to,
                    left,
                    right,
                } => {
                    held[usize::from(to)] = crate::operators::fast_binary(
                        op,
                        &held[usize::from(left)],
                        &Value::Int(right.into()),
                    )?;
                }
                LeafStep::Compare {
                    op,
                    left,
                    right,
                    when,
                    target,
                } => match binary(op, &held, left, right)? {
                    Value::Boolean(result) if result.get() == when => at = usize::from(target),
                    Value::Boolean(_) => {}
                    _ => return None,
                },
                LeafStep::CompareInt {
                    op,
                    left,
                    right,
                    when,
                    target,
                } => match crate::operators::fast_binary(
                    op,
                    &held[usize::from(left)],
                    &Value::Int(right.into()),
                )? {
                    Value::Boolean(result) if result.get() == when => at = usize::from(target),
                    Value::Boolean(_) => {}
                    _ => return None,
                },
                LeafStep::IfNull {
                    value,
                    null,
                    target,
                } => {
                    if held[usize::from(value)].is_null() == null {
                        at = usize::from(target);
                    }
                }
                LeafStep::If {
                    value,
                    when,
                    target,
                } => match held[usize::from(value)] {
                    Value::Boolean(result) if result.get() == when => at = usize::from(target),
                    Value::Boolean(_) => {}
                    _ => return None,
                },
                LeafStep::Jump { target } => at = usize::from(target),
                LeafStep::Return { value } => {
                    let value = std::mem::take(&mut held[usize::from(value)]);
                    break self.returned(tables, object, value)?;
                }
                LeafStep::ReturnNull => {
                    if !accepts_fallthrough(self.returns) {
                        return None;
                    }
                    break Value::Null;
                }
                LeafStep::Add { slot, by } => {
                    object.inc_dec_slot_int_fast(usize::from(slot), by, false)?;
                    break Value::Null;
                }
                LeafStep::AddValue {
                    slot,
                    value,
                    subtract,
                } => {
                    let Value::Int(value) = held[usize::from(value)] else {
                        return None;
                    };
                    let by = match subtract {
                        true => value.checked_neg()?,
                        false => value,
                    };
                    object.inc_dec_slot_int_fast(usize::from(slot), by, false)?;
                    break Value::Null;
                }
                LeafStep::Set { slot, value } => {
                    let Value::Int(value) = held[usize::from(value)] else {
                        return None;
                    };
                    if !object.write_slot_int_fast(usize::from(slot), value, false) {
                        return None;
                    }
                    break Value::Null;
                }
            }
        };
        Some(value)
    }
}

fn class_of(object: &Object) -> Option<crate::classes::ClassIndex> {
    object
        .class
        .as_any()
        .downcast_ref::<Class>()
        .map(|class| class.index)
}

#[inline(always)]
fn binary(op: BinaryOp, held: &[Value; REGISTERS], left: u8, right: u8) -> Option<Value> {
    crate::operators::fast_binary(op, &held[usize::from(left)], &held[usize::from(right)])
}

/// What a read in `mode` gives for an element, `None` where PHP warns.
#[inline(always)]
fn element(found: Option<&Value>, mode: ElementRead) -> Option<Value> {
    let Some(found) = found else {
        return (mode != ElementRead::Plain).then_some(Value::Null);
    };
    let held;
    let found = match found {
        Value::Reference(cell) => {
            held = cell.try_borrow().ok()?;
            &*held
        }
        found => found,
    };
    Some(match mode {
        ElementRead::Isset if found.is_null() => Value::Null,
        ElementRead::Isset => Value::Bool(true),
        ElementRead::Plain | ElementRead::Quiet => crate::fast::duplicate(found),
    })
}
