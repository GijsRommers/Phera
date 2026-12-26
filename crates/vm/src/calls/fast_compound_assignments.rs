//! Compound assignments of a property or an array element, in the
//! interpreter loop.
//!
//! ```php
//! $this->count += $n;          // AssignOpPath of a declared property
//! $this->sql .= ' WHERE ';     // appended to the string where it is
//! $totals[$key] -= $amount;    // of an element of a local array
//! $this->sums[$key] *= 2;      // of an element of an array property
//! $counts[$word]++;            // IncDecPath of an element
//! ```
//!
//! The loop finds the place as a write of it does (the property's site,
//! `fast_properties`; the keys, `crate::element_writes`) and changes the
//! value where it is: when both operands are plain values and the operator
//! raises nothing (`fast_values::quiet_binary`; `++` and `--` of an integer
//! or a float), or by appending to a string that nothing else holds, which
//! keeps a loop of `.=` linear.
//!
//! The VM keeps everything else: a missing element or property (which
//! warns), hooks, magic methods, a result that does not fit the
//! property's type, a PHP reference on the way, and objects with their own
//! operators.

use phera_bytecode::{
    BinaryOp, IncDec, Instruction, Path, PathBase, PathId, Reg, Step as PathStep, TypeMask,
};
use phera_value::Value;

use crate::calls::element_write_steps::in_local;
use crate::calls::execution_loop::{Machine, Position, Step};
use crate::fast::{duplicate, integer_arithmetic, store};
use crate::fast_values::{append_operand, quiet_binary};
use crate::operators::fast_numeric_binary;
use crate::types::own_type;
use crate::unit_caches::PropSite;

/// The types a place accepts.
#[derive(Clone, Copy)]
pub(super) struct Accepts(Option<TypeMask>);

impl Accepts {
    pub(super) const ANY: Self = Self(None);

    pub(super) fn only(types: TypeMask) -> Self {
        Self(Some(types))
    }

    fn takes(self, value: &Value) -> bool {
        self.0.is_none_or(|types| types.intersects(own_type(value)))
    }
}

/// Whether an instruction's result is wanted, or released right away.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Wanted {
    Yes,
    No,
}

impl Wanted {
    /// `$this->sql .= $more;` as a statement: releasing a register that
    /// holds nothing is all that is left of the result. With the
    /// instruction to go on with; `ip` is the next one of `code`.
    #[inline(always)]
    pub(super) fn after(
        code: &[Instruction],
        ip: usize,
        destination: Reg,
        held: bool,
    ) -> (usize, Self) {
        match code.get(ip) {
            Some(Instruction::Clear { reg }) if *reg == destination && !held => (ip + 1, Self::No),
            _ => (ip, Self::Yes),
        }
    }
}

/// `place operator= right`, and the expression's value. `None` with nothing
/// changed when the VM has to do it.
#[inline(always)]
pub(super) fn operate(
    operator: BinaryOp,
    place: &mut Value,
    right: &Value,
    accepts: Accepts,
    wanted: Wanted,
) -> Option<Option<Value>> {
    if let (Value::Int(held), Value::Int(right)) = (&mut *place, right)
        && let Some(result) = integer_arithmetic(operator, *held, *right)
        && accepts.takes(&Value::Int(result))
    {
        *held = result;
        return Some((wanted == Wanted::Yes).then_some(Value::Int(result)));
    }
    if operator == BinaryOp::Concat {
        // A string that stays a string fits whatever type it fitted.
        if !append_operand(place, right) {
            return None;
        }
    } else {
        let value = fast_numeric_binary(operator, place, right)
            .or_else(|| quiet_binary(operator, place, right))?;
        if !accepts.takes(&value) {
            return None;
        }
        *place = value;
    }
    Some((wanted == Wanted::Yes).then(|| duplicate(place)))
}

/// `++` and `--` of an integer that does not overflow, or of a float. The
/// type that took the old value takes the new one.
#[inline(always)]
pub(super) fn step_by_one(
    mode: IncDec,
    place: &mut Value,
    wanted: Wanted,
) -> Option<Option<Value>> {
    let up = matches!(mode, IncDec::PreIncrement | IncDec::PostIncrement);
    let post = matches!(mode, IncDec::PostIncrement | IncDec::PostDecrement);
    let (old, new) = match place {
        Value::Int(held) => {
            let old = *held;
            let new = old.checked_add(if up { 1 } else { -1 })?;
            *held = new;
            (Value::Int(old), Value::Int(new))
        }
        Value::Double(held) => {
            let old = held.get();
            let new = if up { old + 1.0 } else { old - 1.0 };
            *place = Value::Float(new);
            (Value::Float(old), Value::Float(new))
        }
        _ => return None,
    };
    Some((wanted == Wanted::Yes).then_some(if post { old } else { new }))
}

impl Machine<'_> {
    /// `AssignOpPath` of a declared property or of an array element.
    #[inline(never)]
    pub(super) fn assign_operation<const GUARDED: bool>(
        &mut self,
        position: Position,
        (operator, destination): (BinaryOp, Reg),
        path: PathId,
        source: Reg,
    ) -> Step {
        let Some(right) = self
            .registers
            .value_at(position.frame.base() + source.index())
        else {
            return Step::Slow;
        };
        let right = duplicate(&right.deref());
        self.update_place(position, destination, path, |place, accepts, wanted| {
            operate(operator, place, &right, accepts, wanted)
        })
    }

    /// `IncDecPath` of an array element holding an integer or a float.
    /// (`++` of a property is `fast_properties::increment_property`.)
    #[inline(never)]
    pub(super) fn increment_element<const GUARDED: bool>(
        &mut self,
        position: Position,
        (mode, destination): (IncDec, Reg),
        path: PathId,
    ) -> Step {
        self.update_place(position, destination, path, |place, _, wanted| {
            step_by_one(mode, place, wanted)
        })
    }

    /// Applies `update` to the place `path` names and stores the
    /// expression's value, which `update` gives, in `destination`; or
    /// answers [`Step::Slow`] with nothing changed.
    #[inline(always)]
    fn update_place(
        &mut self,
        position: Position,
        destination: Reg,
        path: PathId,
        update: impl FnOnce(&mut Value, Accepts, Wanted) -> Option<Option<Value>>,
    ) -> Step {
        let base = position.frame.base();
        let function = self.code.function(position.frame.function);
        let Some(body) = function.paths.get(path.index()) else {
            return Step::Slow;
        };
        // Once the place has changed, the result must be stored.
        let Some(held) = self.registers.stored_at(base + destination.index()) else {
            return Step::Slow;
        };
        let (next, wanted) = Wanted::after(
            &function.instructions,
            position.ip,
            destination,
            held.is_some(),
        );
        let result = match (body.base, body.steps.as_slice()) {
            (PathBase::Register(root), steps @ [PathStep::Index(_), ..])
                if steps.iter().all(|step| matches!(step, PathStep::Index(_))) =>
            {
                let slots = &mut self.registers.tail_mut(base);
                in_local(slots, root, steps, |root, keys| {
                    keys.change(root, |place| update(place, Accepts::ANY, wanted))
                })
            }
            (_, [PathStep::Property(_)]) => {
                self.update_property(position, path, body, |place, accepts| {
                    update(place, accepts, wanted)
                })
            }
            (_, [PathStep::Property(_), below @ ..])
                if below.iter().all(|step| matches!(step, PathStep::Index(_))) =>
            {
                self.in_property(position, path, body, |root, keys| {
                    keys.change(root, |place| update(place, Accepts::ANY, wanted))
                })
            }
            _ => {
                self.fill_static_site(position, path, body);
                self.change_value_at(position, body, |place, accepts| {
                    update(place, accepts, wanted)
                })
            }
        };
        let Some(result) = result else {
            return Step::Slow;
        };
        if let Some(result) = result {
            // Into a register checked above, a store completes.
            let _ = store::<false, _>(&mut self.registers.tail_mut(base), destination, result);
        }
        Step::Done(next)
    }

    /// Lends the declared property that is the whole of `body`, unless it
    /// holds a PHP reference or nothing, and the types it accepts.
    #[inline(always)]
    fn update_property<T>(
        &mut self,
        position: Position,
        path: PathId,
        body: &Path,
        update: impl FnOnce(&mut Value, Accepts) -> Option<T>,
    ) -> Option<T> {
        let cell = self
            .prop_sites_of(position.frame.function)
            .get(path.index())?;
        let (object, site) = self.writable_site(position, (path, cell), body)?;
        let accepts = if (site.scope_flags & PropSite::PROP_UNTYPED) != 0 {
            Accepts::ANY
        } else {
            Accepts::only(site.type_mask)
        };
        object
            .update(|properties| {
                match properties
                    .slot_entry_mut_fast(usize::from(site.slot))?
                    .as_mut()?
                {
                    Value::Reference(_) => None,
                    place => update(place, accepts),
                }
            })
            .flatten()
    }
}
