//! Writes to the place that a path names, on the registers of the running frame.
//!
//! ```php
//! $row['id'] = $id;             // AssignPath
//! $this->items[$group][] = $value;
//! self::$cache[$key] = $value;
//! $this->$name = $value;
//! $totals[$key] += $amount;     // AssignOpPath
//! $counts[$word]++;             // IncDecPath
//! $this->total += $amount;
//! unset($seen[$id]);            // UnsetPath
//! ```
//!
//! These need the registers, the path and for a property the path's site. A
//! local array is out of its register while it changes, so that the keys can
//! be borrowed from theirs.
//!
//! `Fallback` leaves everything as PHP code sees it: another path or value,
//! and whatever warns or throws, is for the handlers of a path in general.

use phera_value::Shared;

use phera_bytecode::{BinaryOp, IncDec, Instruction, Path, PathBase, PathId, Reg, Step, TypeMask};
use phera_value::{KeyRef, PhpArray, Value};

use crate::calls::access_steps::{Named, Running};
use crate::calls::fast_compound_assignments::{Accepts, Wanted, operate, step_by_one};
use crate::calls::fast_properties::assign_through_site;
use crate::calls::registers::Tail;
use crate::element_writes::{Keys, NO_KEYS, in_array, write_element};
use crate::fast::{ScalarStep, duplicate, frees_on_drop, holds_plain, store};
use crate::types::own_type;
use crate::unit_caches::PropSite;

/// Runs the write `instruction`, when it writes an element of an array in a
/// local, a declared property or a static property, a whole static property,
/// or a property whose name is a value. Also says where the loop goes on;
/// `ip` is the next instruction.
#[inline]
pub(super) fn element_write_step<const GUARDED: bool, const FIXED: bool>(
    instruction: &Instruction,
    running: &Running<'_>,
    mut slots: Tail<'_, FIXED>,
    ip: usize,
) -> (ScalarStep, usize) {
    let slots = &mut slots;
    let (Instruction::AssignPath { path, .. }
    | Instruction::AssignPathFromLocal { path, .. }
    | Instruction::AssignOpPath { path, .. }
    | Instruction::IncDecPath { path, .. }
    | Instruction::UnsetPath { path }) = *instruction
    else {
        return (ScalarStep::Fallback, ip);
    };
    let Some(body) = running
        .code
        .function_of(running.facts)
        .paths
        .get(path.index())
    else {
        return (ScalarStep::Fallback, ip);
    };
    let place = Place {
        running,
        path,
        body,
    };
    match *instruction {
        Instruction::AssignPath { src, .. } if body.steps.is_empty() => {
            (assign_static::<GUARDED, _>(slots, &place, src), ip)
        }
        Instruction::AssignPath { src, .. }
            if let [Step::DynamicProperty(name)] = body.steps.as_slice() =>
        {
            (assign_named::<GUARDED, _>(slots, &place, *name, src), ip)
        }
        Instruction::AssignPath { src, .. } => (assign::<GUARDED, _>(slots, &place, src, None), ip),
        Instruction::AssignPathFromLocal { src, dst, .. } => {
            (assign::<GUARDED, _>(slots, &place, src, Some(dst)), ip)
        }
        Instruction::AssignOpPath { op, dst, src, .. } => {
            assign_operation::<GUARDED, _>(slots, &place, (op, dst, src), ip)
        }
        Instruction::IncDecPath { mode, dst, .. } => {
            increment::<GUARDED, _>(slots, &place, (mode, dst), ip)
        }
        // What goes can have a destructor.
        Instruction::UnsetPath { .. } if !GUARDED => (unset(slots, &place), ip),
        _ => (ScalarStep::Fallback, ip),
    }
}

/// What a path of the running function names.
struct Place<'a> {
    running: &'a Running<'a>,
    path: PathId,
    body: &'a Path,
}

impl Place<'_> {
    /// Lends the array that the path starts from, or a reference to one, and
    /// the keys below it. `None` for a path or a place that is not for
    /// these steps, and for what `change` refuses.
    #[inline(always)]
    fn lend<T, const FIXED: bool>(
        &self,
        slots: &mut Tail<'_, FIXED>,
        change: impl FnOnce(&mut Value, &Keys<'_>) -> Option<T>,
    ) -> Option<T> {
        match (self.body.base, self.body.steps.as_slice()) {
            (PathBase::Register(root), steps @ [Step::Index(_) | Step::Append, ..]) => {
                in_local(slots, root, steps, change)
            }
            (PathBase::NamedStaticProperty { .. }, steps) => {
                let site = self.running.static_site(self.path)?;
                if !site.type_mask.intersects(TypeMask::ARRAY) {
                    return None;
                }
                let mut room = NO_KEYS;
                let keys = keys(slots, steps, &mut room)?;
                let cell = self.running.static_cell(site)?.try_borrow().ok()?.clone();
                change(&mut Value::Reference(cell), &keys)
            }
            (base, [Step::Property(_), below @ ..]) => {
                let (object, site) =
                    self.running
                        .site(slots, base, self.path, PropSite::PROP_WRITABLE)?;
                let mut room = NO_KEYS;
                let keys = keys(slots, below, &mut room)?;
                object.update(|properties| {
                    let slot = properties.slot_entry_mut_fast(usize::from(site.slot))?;
                    change(slot.as_mut()?, &keys)
                })?
            }
            _ => None,
        }
    }
}

/// The keys that `steps` name, in their registers.
#[inline(always)]
fn keys<'a, const FIXED: bool>(
    slots: &'a Tail<'_, FIXED>,
    steps: &[Step],
    room: &'a mut crate::element_writes::KeyRoom<'a>,
) -> Option<Keys<'a>> {
    Keys::read(steps, room, |register| KeyRef::of(slots.stored(register)?))
}

/// Lends the value of the static property that is all of `place`'s path, and
/// the types a write may store there. `None` when there is no value yet, and
/// when a PHP reference to the property is held somewhere.
#[inline(always)]
fn in_static<T, const FIXED: bool>(
    slots: &mut Tail<'_, FIXED>,
    place: &Place<'_>,
    change: impl FnOnce(&mut Value, TypeMask) -> Option<T>,
) -> Option<T> {
    let (PathBase::NamedStaticProperty { scratch, .. }, []) =
        (place.body.base, place.body.steps.as_slice())
    else {
        return None;
    };
    let site = place.running.static_site(place.path)?;
    let cell = place.running.static_cell(site)?.try_borrow().ok()?;
    // The VM's handlers keep the cell here for the length of one
    // instruction. Nothing reads it later.
    if matches!(slots.stored(scratch), Some(Value::Reference(held)) if Shared::ptr_eq(held, &cell))
    {
        slots.clear::<false>(scratch);
    }
    if Shared::strong_count(&cell) != 1 {
        return None;
    }
    let mut value = cell.try_borrow_mut().ok()?;
    match value.is_reference() {
        true => None,
        false => change(&mut value, site.type_mask),
    }
}

/// Lends the value of the declared property that is all of `place`'s path,
/// unless that is a PHP reference, and the types it accepts.
#[inline(always)]
fn in_property<T, const FIXED: bool>(
    slots: &Tail<'_, FIXED>,
    place: &Place<'_>,
    change: impl FnOnce(&mut Value, Accepts) -> Option<T>,
) -> Option<T> {
    let base = place.body.base;
    let (object, site) = place
        .running
        .site(slots, base, place.path, PropSite::PROP_WRITABLE)?;
    let accepts = match site.scope_flags & PropSite::PROP_UNTYPED {
        0 => Accepts::only(site.type_mask),
        _ => Accepts::ANY,
    };
    object.update(|properties| {
        let slot = properties.slot_entry_mut_fast(usize::from(site.slot))?;
        match slot.as_mut()? {
            Value::Reference(_) => None,
            value => change(value, accepts),
        }
    })?
}

/// `self::$instance = $value`, of a type that the property takes as it is.
#[inline(never)]
fn assign_static<const GUARDED: bool, const FIXED: bool>(
    slots: &mut Tail<'_, FIXED>,
    place: &Place<'_>,
    source: Reg,
) -> ScalarStep {
    let Some(value) = copy_of(slots, source) else {
        return ScalarStep::Fallback;
    };
    let old = in_static(slots, place, |held, types| {
        types
            .intersects(own_type(&value))
            .then(|| std::mem::replace(held, value))
    });
    match &old {
        Some(_) if GUARDED && frees_on_drop(&old) => ScalarStep::Released,
        Some(_) => ScalarStep::Complete,
        None => ScalarStep::Fallback,
    }
}

/// `$row->$column = $value`, of a type that the property takes as it is.
#[inline(never)]
fn assign_named<const GUARDED: bool, const FIXED: bool>(
    slots: &mut Tail<'_, FIXED>,
    place: &Place<'_>,
    name: Reg,
    source: Reg,
) -> ScalarStep {
    let Some(value) = slots.stored(source).filter(|value| !value.is_reference()) else {
        return ScalarStep::Fallback;
    };
    match place.running.named(slots, place.body.base, name) {
        Some((object, Named::Declared(site)))
            if site.scope_flags & PropSite::PROP_WRITABLE != 0 =>
        {
            assign_through_site::<GUARDED>(object, value, site)
        }
        Some((
            object,
            Named::Undeclared {
                key, writes: true, ..
            },
        )) => {
            let old = object.update(|properties| match properties.get(&key) {
                Some(Value::Reference(_)) => None,
                _ => Some(properties.insert(key, duplicate(value))),
            });
            match old.flatten() {
                Some(old) if GUARDED && frees_on_drop(&old) => ScalarStep::Released,
                Some(_) => ScalarStep::Complete,
                None => ScalarStep::Fallback,
            }
        }
        _ => ScalarStep::Fallback,
    }
}

/// Lends the array in register `root`, or a reference to one, and the keys
/// that `steps` name.
#[inline(always)]
pub(super) fn in_local<T, const FIXED: bool>(
    slots: &mut Tail<'_, FIXED>,
    root: Reg,
    steps: &[Step],
    change: impl FnOnce(&mut Value, &Keys<'_>) -> Option<T>,
) -> Option<T> {
    let slot = slots.slot_mut(root)?;
    if !matches!(slot, Some(Value::Array(_) | Value::Reference(_))) {
        return None;
    }
    let mut lent = slot.take()?;
    let mut room = NO_KEYS;
    let keys = Keys::read(steps, &mut room, |register| {
        KeyRef::of(slots.stored(register)?)
    });
    let changed = match keys {
        Some(keys) => change(&mut lent, &keys),
        None => referenced_key(slots, steps)
            .and_then(|key| change(&mut lent, &Keys::single(&KeyRef::of(&key)?))),
    };
    if let Some(slot) = slots.slot_mut(root) {
        // The register is empty: there is nothing to release.
        std::mem::forget(slot.replace(lent));
    }
    changed
}

/// The key of the one step of `steps`, `[$key]`, when `$key` is a reference.
#[cold]
#[inline(never)]
fn referenced_key<const FIXED: bool>(slots: &Tail<'_, FIXED>, steps: &[Step]) -> Option<Value> {
    let [Step::Index(register)] = steps else {
        return None;
    };
    match slots.stored(*register)? {
        Value::Reference(cell) => Some(duplicate(&*cell.try_borrow().ok()?)),
        _ => None,
    }
}

/// A copy of the value in `register`, through a reference.
#[inline(always)]
fn copy_of<const FIXED: bool>(slots: &Tail<'_, FIXED>, register: Reg) -> Option<Value> {
    match slots.stored(register)? {
        Value::Reference(cell) => Some(duplicate(&*cell.try_borrow().ok()?)),
        value => Some(duplicate(value)),
    }
}

/// What [`one_element_step`] did.
pub(super) enum OneElement {
    /// The write; the loop goes on here.
    Written(usize),
    /// Nothing: the local holds an object, an `ArrayAccess`.
    OfObject,
    /// Nothing, for [`element_write_step`].
    Other,
}

/// Runs `instruction` when it writes `$local[$key]`, an element of an array
/// that a local holds itself. Most writes are this, and need nothing of the
/// frame but its registers and code. Any other answer than `Written` leaves
/// the place as PHP code sees it; `ip` is the next instruction.
#[inline(always)]
pub(super) fn one_element_step<const GUARDED: bool, const FIXED: bool>(
    instruction: &Instruction,
    paths: &[Path],
    code: &[Instruction],
    slots: Tail<'_, FIXED>,
    ip: usize,
) -> OneElement {
    let (Instruction::AssignPath { path, .. }
    | Instruction::AssignPathFromLocal { path, .. }
    | Instruction::AssignOpPath { path, .. }
    | Instruction::IncDecPath { path, .. }
    | Instruction::UnsetPath { path }) = *instruction
    else {
        return OneElement::Other;
    };
    let Some(Path {
        base: PathBase::Register(root),
        steps,
    }) = paths.get(path.index())
    else {
        return OneElement::Other;
    };
    let root = *root;
    let written = match (slots.stored(root), steps.as_slice()) {
        (Some(Value::Array(_)), [Step::Index(key)]) => {
            one_element::<GUARDED, _>(instruction, Element { root, key: *key }, code, slots, ip)
        }
        (Some(Value::Object(_)), [Step::Index(_) | Step::Append, ..]) => {
            return OneElement::OfObject;
        }
        _ => None,
    };
    written.map_or(OneElement::Other, OneElement::Written)
}

#[inline(always)]
fn one_element<const GUARDED: bool, const FIXED: bool>(
    instruction: &Instruction,
    element: Element,
    code: &[Instruction],
    slots: Tail<'_, FIXED>,
    ip: usize,
) -> Option<usize> {
    match *instruction {
        Instruction::AssignPath { src, .. } => element.assign(slots, src).then_some(ip),
        Instruction::AssignOpPath { op, dst, src, .. } => {
            element.operate::<GUARDED, _>(slots, (op, dst, src), code, ip)
        }
        Instruction::IncDecPath { mode, dst, .. } => {
            element.step_by_one::<GUARDED, _>(slots, (mode, dst), code, ip)
        }
        // What goes can have a destructor.
        Instruction::UnsetPath { .. } if !GUARDED => element.unset(slots).then_some(ip),
        _ => None,
    }
}

/// `$local[$key]`: the registers of the array and of the key.
#[derive(Clone, Copy)]
struct Element {
    root: Reg,
    key: Reg,
}

impl Element {
    /// The array and the key, when they are an array and an integer or a
    /// string.
    #[inline(always)]
    fn of<'s, const FIXED: bool>(
        self,
        slots: &'s mut Tail<'_, FIXED>,
    ) -> Option<(&'s mut Shared<PhpArray>, KeyRef<'s>)> {
        let (Some(Value::Array(array)), key) = slots.target_and_source(self.root, self.key)? else {
            return None;
        };
        Some((array, KeyRef::of(key.as_ref()?)?))
    }

    #[inline(never)]
    fn assign<const FIXED: bool>(self, mut slots: Tail<'_, FIXED>, source: Reg) -> bool {
        let mut value = copy_of(&slots, source);
        if value.is_none() {
            return false;
        }
        let old = self.of(&mut slots).and_then(|(array, key)| {
            write_element(phera_value::PhpArray::separate(array), key, &mut value)
        });
        let written = old.is_some();
        // Every register is as it stays: a destructor may run.
        if holds_plain(&old) {
            std::mem::forget(old);
        }
        written
    }

    #[inline(never)]
    fn operate<const GUARDED: bool, const FIXED: bool>(
        self,
        mut slots: Tail<'_, FIXED>,
        (operator, destination, source): (BinaryOp, Reg, Reg),
        code: &[Instruction],
        ip: usize,
    ) -> Option<usize> {
        let right = copy_of(&slots, source)?;
        self.change::<GUARDED, _>(&mut slots, destination, code, ip, |element, wanted| {
            operate(operator, element, &right, Accepts::ANY, wanted)
        })
    }

    #[inline(never)]
    fn step_by_one<const GUARDED: bool, const FIXED: bool>(
        self,
        mut slots: Tail<'_, FIXED>,
        (mode, destination): (IncDec, Reg),
        code: &[Instruction],
        ip: usize,
    ) -> Option<usize> {
        self.change::<GUARDED, _>(&mut slots, destination, code, ip, |element, wanted| {
            step_by_one(mode, element, wanted)
        })
    }

    /// Changes the element that is there. `None`, with nothing changed, when
    /// there is none, when it is a PHP reference, and when `change` says so.
    #[inline(always)]
    fn change<const GUARDED: bool, const FIXED: bool>(
        self,
        slots: &mut Tail<'_, FIXED>,
        destination: Reg,
        code: &[Instruction],
        ip: usize,
        change: impl FnOnce(&mut Value, Wanted) -> Option<Option<Value>>,
    ) -> Option<usize> {
        // Once the element has changed, the result must be stored.
        let held = slots.slot(destination)?.stored().is_some();
        let (next, wanted) = Wanted::after(code, ip, destination, held);
        let (array, key) = self.of(slots)?;
        let element = key
            .get_mut(phera_value::PhpArray::separate(array))
            .filter(|element| !element.is_reference())?;
        if let Some(value) = change(element, wanted)? {
            store::<GUARDED, _>(slots, destination, value);
        }
        Some(next)
    }

    /// A shared array is not separated for a key that is not there, unless
    /// PHP code can tell.
    #[inline(never)]
    fn unset<const FIXED: bool>(self, mut slots: Tail<'_, FIXED>) -> bool {
        let Some((array, key)) = self.of(&mut slots) else {
            return false;
        };
        if Shared::strong_count(array) == 1 || key.get(array).is_some() {
            drop(phera_value::PhpArray::separate(array).remove_ref(key));
        } else {
            phera_value::PhpArray::separate_for_nothing(array);
        }
        true
    }
}

/// `AssignPath`, or with `result` `AssignPathFromLocal`.
#[inline(never)]
fn assign<const GUARDED: bool, const FIXED: bool>(
    slots: &mut Tail<'_, FIXED>,
    place: &Place<'_>,
    source: Reg,
    result: Option<Reg>,
) -> ScalarStep {
    // Once the element is written, the result must be stored.
    if result.is_some_and(|result| slots.slot(result).is_none()) {
        return ScalarStep::Fallback;
    }
    let value = match slots.stored(source) {
        // The array can be the one that is written to, `$b = &$a` before
        // `$a[] = $b`: `Machine::assign_element` finds out.
        Some(Value::Reference(cell)) => cell
            .try_borrow()
            .ok()
            .filter(|value| !value.is_array())
            .map(|value| duplicate(&value)),
        value => value.map(duplicate),
    };
    let Some(value) = value else {
        return ScalarStep::Fallback;
    };
    let result = result.map(|register| (register, duplicate(&value)));
    let mut value = Some(value);
    let old = place.lend(slots, |root, keys| keys.write(root, &mut value));
    if old.is_none() {
        return ScalarStep::Fallback;
    }
    let mut released = GUARDED && frees_on_drop(&old);
    drop(old);
    if let Some((register, value)) = result {
        released |= store::<GUARDED, _>(slots, register, value) == ScalarStep::Released;
    }
    match released {
        true => ScalarStep::Released,
        false => ScalarStep::Complete,
    }
}

/// `AssignOpPath`. Also says where the loop goes on, since a `Clear` of the
/// result needs no result; `ip` is the next instruction.
#[inline(never)]
fn assign_operation<const GUARDED: bool, const FIXED: bool>(
    slots: &mut Tail<'_, FIXED>,
    place: &Place<'_>,
    (operator, destination, source): (BinaryOp, Reg, Reg),
    ip: usize,
) -> (ScalarStep, usize) {
    let Some(right) = copy_of(slots, source) else {
        return (ScalarStep::Fallback, ip);
    };
    update::<GUARDED, _>(slots, place, destination, ip, |element, accepts, wanted| {
        operate(operator, element, &right, accepts, wanted)
    })
}

/// `IncDecPath` of an integer or a float, as [`assign_operation`].
#[inline(never)]
fn increment<const GUARDED: bool, const FIXED: bool>(
    slots: &mut Tail<'_, FIXED>,
    place: &Place<'_>,
    (mode, destination): (IncDec, Reg),
    ip: usize,
) -> (ScalarStep, usize) {
    update::<GUARDED, _>(slots, place, destination, ip, |element, _, wanted| {
        step_by_one(mode, element, wanted)
    })
}

#[inline(always)]
fn update<const GUARDED: bool, const FIXED: bool>(
    slots: &mut Tail<'_, FIXED>,
    place: &Place<'_>,
    destination: Reg,
    ip: usize,
    change: impl FnOnce(&mut Value, Accepts, Wanted) -> Option<Option<Value>>,
) -> (ScalarStep, usize) {
    // Once the element has changed, the result must be stored.
    let Some(held) = slots.slot(destination) else {
        return (ScalarStep::Fallback, ip);
    };
    let code = &place.running.facts.instructions[..];
    let (next, wanted) = Wanted::after(code, ip, destination, held.stored().is_some());
    let result = match place.body.steps.as_slice() {
        [] => in_static(slots, place, |value, types| {
            change(value, Accepts::only(types), wanted)
        }),
        [Step::Property(_)] => in_property(slots, place, |value, accepts| {
            change(value, accepts, wanted)
        }),
        _ => place.lend(slots, |root, keys| {
            keys.change(root, |element| change(element, Accepts::ANY, wanted))
        }),
    };
    match result {
        Some(Some(value)) => (store::<GUARDED, _>(slots, destination, value), next),
        Some(None) => (ScalarStep::Complete, next),
        None => (ScalarStep::Fallback, ip),
    }
}

/// `UnsetPath` of one key. A shared array is not separated for a key that
/// is not there, unless PHP code can tell.
#[inline(never)]
fn unset<const FIXED: bool>(slots: &mut Tail<'_, FIXED>, place: &Place<'_>) -> ScalarStep {
    let removed = place.lend(slots, |root, keys| {
        let (key, []) = keys.split_last()? else {
            return None;
        };
        in_array(root, |array| {
            if Shared::strong_count(array) > 1 && key.get(array).is_none() {
                phera_value::PhpArray::separate_for_nothing(array);
                return Some(None);
            }
            Some(phera_value::PhpArray::separate(array).remove_ref(key))
        })
    });
    match removed {
        // The array is back in its register when the value goes.
        Some(removed) => {
            drop(removed);
            ScalarStep::Complete
        }
        None => ScalarStep::Fallback,
    }
}
