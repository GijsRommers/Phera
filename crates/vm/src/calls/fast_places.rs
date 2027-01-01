//! Places that a path names, changed where they are, from the interpreter
//! loop.
//!
//! ```php
//! $this->stack[] = $id;                 // AssignPathFromLocal
//! array_pop($this->stack);              // SendPath to a `&$array`
//! end(self::$resolved['views']);        // MakeReference
//! unset($this->listeners[$event][$n]);  // UnsetPath
//! ```
//!
//! Such a place is a declared property, a static property, or an element
//! below one of these or below a local variable. [`Machine::place`] finds
//! what holds it, [`Machine::in_place`] lends the value the path starts at
//! and the keys below it, and the walk goes down from there. Each array on
//! the way is separated from its other owners (copy on write). A reference
//! on the way is followed, as PHP does: a by-reference call leaves one in
//! the property it was given. An array can contain itself through one, so
//! the walk lets go of a reference before it looks into the next.
//!
//! None of this runs PHP code. A magic method, a hook, `ArrayAccess`, a
//! lazy object, a readonly property, and everything that warns or throws
//! answer `None` with nothing changed that PHP code could see, and the VM's
//! handler does the whole of it.

use phera_value::Shared;
use std::cell::RefCell;

use phera_bytecode::{Path, PathBase, PathId, Reg, Step as PathStep};
use phera_value::{KeyRef, Object, PhpArray, Value};

use crate::access_mode::Creation;
use crate::calls::element_write_steps::in_local;
use crate::calls::execution_loop::{Machine, Position, Step};
use crate::calls::fast_compound_assignments::Accepts;
use crate::classes::Class;
use crate::classes::property_table::{PackedProp, PackedStaticProp};
use crate::element_writes::{Keys, NO_KEYS};
use crate::reference_holders::ReferenceHolders;

/// What holds the value a path starts at, past its last property.
enum Root {
    Local(Reg),
    Property(Shared<Object>, PackedProp),
    Static(PackedStaticProp),
}

/// Where a path leads: its root, and the steps below that, all of them
/// elements. None for the root itself.
struct Place<'p> {
    root: Root,
    below: &'p [PathStep],
}

impl Machine<'_> {
    #[inline(always)]
    fn place<'p>(&self, position: Position, path: &'p Path) -> Option<Place<'p>> {
        let steps = path.steps.as_slice();
        let last_property = steps
            .iter()
            .rposition(|step| !matches!(step, PathStep::Index(_) | PathStep::Append));
        let scope = self.caller_scope_index(position);
        let (root, below) = match last_property {
            Some(at) => {
                let holder = steps.get(..at)?;
                let object = self.resolve_target_object(position, path.base, holder, scope)?;
                let packed = match *steps.get(at)? {
                    PathStep::Property(name) => {
                        self.resolve_prop(position, &object, name, scope)?.1
                    }
                    PathStep::DynamicProperty(name) => {
                        self.resolve_computed_prop(position, &object, name, scope)?
                    }
                    _ => return None,
                };
                if !packed.is_plain_writable() {
                    return None;
                }
                (Root::Property(object, packed), steps.get(at + 1..)?)
            }
            None => match path.base {
                PathBase::Register(local) => (Root::Local(local), steps),
                PathBase::NamedStaticProperty { .. } => {
                    let packed = self.static_slot(position.frame.function, path, scope, || {
                        self.current_context()?.called_index()
                    })?;
                    if !packed.accepts_write(phera_bytecode::TypeMask::ARRAY) {
                        return None;
                    }
                    (Root::Static(packed), steps)
                }
                _ => return None,
            },
        };
        Some(Place { root, below })
    }

    /// Lends the slot of a property or static property, which can hold a
    /// reference. `None` for an empty one, whose first value is the VM's to
    /// give.
    #[inline(always)]
    fn in_root<T>(&self, root: &Root, change: impl FnOnce(&mut Value) -> Option<T>) -> Option<T> {
        match root {
            Root::Local(_) => None,
            Root::Property(object, packed) => object
                .update(|properties| {
                    properties.layout()?;
                    change(properties.slot_mut(packed.slot())?)
                })
                .flatten(),
            Root::Static(packed) => {
                let storage = self.class_states.existing_slot(packed.slot())?;
                if !storage.initialized.get() || !storage.value_initialized.get() {
                    return None;
                }
                let cell = storage.reference.try_borrow().ok()?.clone();
                change(&mut Value::Reference(cell))
            }
        }
    }

    /// Lends the root of `place` together with the keys below it.
    #[inline(always)]
    fn in_place<T>(
        &mut self,
        position: Position,
        place: &Place<'_>,
        change: impl FnOnce(&mut Value, &Keys<'_>) -> Option<T>,
    ) -> Option<T> {
        match &place.root {
            Root::Local(local) => {
                let slots = &mut self.registers.tail_mut(position.frame.base());
                in_local(slots, *local, place.below, change)
            }
            root => {
                let mut room = NO_KEYS;
                let keys = self.write_keys(position, place.below, &mut room)?;
                self.in_root(root, |slot| change(slot, &keys))
            }
        }
    }

    /// Lends the declared property that `path` starts with, and the keys
    /// below it, when these are all its other steps: `$this->items[$key]`.
    /// The property comes from the path's site.
    #[inline(always)]
    pub(super) fn in_property<T>(
        &mut self,
        position: Position,
        path: PathId,
        body: &Path,
        change: impl FnOnce(&mut Value, &Keys<'_>) -> Option<T>,
    ) -> Option<T> {
        let [PathStep::Property(_), below @ ..] = body.steps.as_slice() else {
            return None;
        };
        let cell = self.prop_site(position.frame.function, path)?;
        let (object, site) = self.writable_site(position, (path, cell), body)?;
        let mut room = NO_KEYS;
        let keys = self.write_keys(position, below, &mut room)?;
        object
            .update(|properties| {
                let slot = properties.slot_entry_mut_fast(usize::from(site.slot))?;
                change(slot.as_mut()?, &keys)
            })
            .flatten()
    }

    /// Stores `value` in the element that `path` names, below a property, a
    /// static property or a reference. What it replaced, for the caller to
    /// release.
    #[inline(never)]
    pub(super) fn write_element_at(
        &mut self,
        position: Position,
        path: &Path,
        value: &mut Option<Value>,
    ) -> Option<Value> {
        let place = self.place(position, path)?;
        self.in_place(position, &place, |root, keys| keys.write(root, value))
    }

    /// Changes the value that `path` names, which is there and not a PHP
    /// reference: a property of an object that a chain leads to, or an
    /// element below one or below a static property. `change` also gets the
    /// types the place accepts.
    #[inline(never)]
    pub(super) fn change_value_at<T>(
        &mut self,
        position: Position,
        path: &Path,
        change: impl FnOnce(&mut Value, Accepts) -> Option<T>,
    ) -> Option<T> {
        let place = self.place(position, path)?;
        if !place.below.is_empty() {
            return self.in_place(position, &place, |root, keys| {
                keys.change(root, |element| change(element, Accepts::ANY))
            });
        }
        let Root::Property(_, packed) = &place.root else {
            return None;
        };
        let accepts = if packed.is_untyped() {
            Accepts::ANY
        } else {
            Accepts::only(packed.type_mask())
        };
        self.in_root(&place.root, |slot| match slot {
            Value::Reference(_) => None,
            slot => change(slot, accepts),
        })
    }

    /// `UnsetPath` of an array element. A place that is not there is no
    /// error.
    #[inline(never)]
    pub(super) fn unset_element_at(&mut self, position: Position, path: PathId) -> Step {
        let Some(body) = self
            .code
            .function(position.frame.function)
            .paths
            .get(path.index())
        else {
            return Step::Slow;
        };
        let remove = |root: &mut Value, keys: &Keys<'_>| {
            let (last, levels) = keys.split_last()?;
            array_at(root, levels, |array| {
                Some(Shared::make_mut(array).remove_ref(last))
            })
        };
        let removed = self.in_property(position, path, body, remove).or_else(|| {
            let place = self.place(position, body)?;
            self.in_place(position, &place, remove)
        });
        match removed {
            // The array is no longer lent when the value goes.
            Some(removed) => {
                drop(removed.flatten());
                Step::Done(position.ip)
            }
            None => Step::Slow,
        }
    }

    /// The value in a place below a property that code may take a reference
    /// to. `None` for one that is not there, which a reference makes.
    pub(super) fn writable_place_value(&self, position: Position, path: &Path) -> Option<Value> {
        let place = self.place(position, path)?;
        let Root::Property(object, packed) = &place.root else {
            return None;
        };
        object
            .with_properties(|properties| {
                properties.layout()?;
                self.value_below(position, properties.slot(packed.slot())?, place.below)
            })
            .flatten()
    }

    /// `MakeReference` of anything but a whole local variable.
    pub(super) fn make_place_reference(
        &mut self,
        position: Position,
        destination: Reg,
        path: &Path,
    ) -> Step {
        match self.reference_at(position, path) {
            Some(reference) => {
                self.registers
                    .put(position.frame.base() + destination.index(), reference);
                Step::Done(position.ip)
            }
            None => Step::Slow,
        }
    }

    /// Makes the place `path` names a reference, if it is not one, and
    /// gives another handle on it. A missing element of an array that is
    /// there becomes null, without a warning.
    pub(super) fn reference_at(&mut self, position: Position, path: &Path) -> Option<Value> {
        self.reference_to(position, path, Creation::Create)
    }

    /// [`Self::reference_at`] of a place that is there: `None` for a missing
    /// element, for the VM to warn about.
    pub(super) fn existing_reference_at(
        &mut self,
        position: Position,
        path: &Path,
    ) -> Option<Value> {
        self.reference_to(position, path, Creation::Existing)
    }

    fn reference_to(
        &mut self,
        position: Position,
        path: &Path,
        creation: Creation,
    ) -> Option<Value> {
        let place = self.place(position, path)?;
        if !place.below.is_empty() {
            return self
                .in_place(position, &place, |root, keys| {
                    // `$slot = &$this->list[]`: a new element that is null.
                    if let Some(levels) = keys.before_append() {
                        if creation == Creation::Existing {
                            return None;
                        }
                        return array_at(root, levels, |array| {
                            let mut element = Value::Null;
                            let reference = as_reference(&mut element);
                            Shared::make_mut(array).push(element).ok()?;
                            Some(reference)
                        });
                    }
                    let (last, levels) = keys.split_last()?;
                    array_at(root, levels, |array| {
                        if creation == Creation::Existing {
                            last.get(array)?;
                        }
                        let (element, _) = Shared::make_mut(array).element_or_null(last);
                        Some(as_reference(element))
                    })
                })
                .flatten();
        }
        let root = &place.root;
        match root {
            Root::Local(_) => None,
            Root::Property(_, packed) if packed.is_untyped() => {
                self.in_root(root, |slot| Some(as_reference(slot)))
            }
            Root::Property(object, packed) => self.typed_property_reference(object, *packed),
            Root::Static(packed) => self.static_reference(position, path, *packed),
        }
    }

    /// A reference to a typed property carries the property's type, which
    /// the side table of references keeps.
    #[inline(never)]
    fn typed_property_reference(
        &self,
        object: &Shared<Object>,
        packed: PackedProp,
    ) -> Option<Value> {
        let class = object.class.as_any().downcast_ref::<Class>()?;
        let property = class.defaults.get(packed.slot())?;
        let storable = || ReferenceHolders::check_object_storage(object, &property.key);
        let (reference, made) = object
            .update(|properties| {
                properties.layout()?;
                let slot = properties.slot_mut(packed.slot())?;
                if let Value::Reference(cell) = slot {
                    return Some((cell.clone(), false));
                }
                if !matches!(storable(), Ok(true)) {
                    return None;
                }
                let Value::Reference(cell) = as_reference(slot) else {
                    return None;
                };
                Some((cell, true))
            })
            .flatten()?;
        if made {
            ReferenceHolders::track_declared(
                self.property_references,
                object,
                &property.key,
                &reference,
                Some(property),
            )
            .ok()?;
        }
        Some(Value::Reference(reference))
    }

    /// A static property is always kept in a cell; the first reference to
    /// it registers the declaration.
    #[inline(never)]
    fn static_reference(
        &self,
        position: Position,
        path: &Path,
        packed: PackedStaticProp,
    ) -> Option<Value> {
        let storage = self.class_states.existing_slot(packed.slot())?;
        if !storage.initialized.get() || !storage.value_initialized.get() {
            return None;
        }
        if !storage.is_tracked() {
            let scope = self.caller_scope_index(position);
            let class = self.static_class(position.frame.function, path, scope, || {
                self.current_context()?.called_index()
            })?;
            let property = class
                .static_properties
                .iter()
                .find(|property| property.static_storage == Some(packed.slot()))?;
            storage.track(self.property_references, property);
        }
        let cell = storage.reference.try_borrow().ok()?;
        Some(Value::Reference(cell.clone()))
    }
}

/// The value in `slot` as a reference: PHP's `&` of a place.
pub(super) fn as_reference(slot: &mut Value) -> Value {
    if let Value::Reference(cell) = slot {
        phera_value::reference_taken(cell);
        return Value::Reference(cell.clone());
    }
    let reference = Value::Reference(Shared::new(RefCell::new(std::mem::take(slot))));
    *slot = reference.clone();
    reference
}

/// Lends the array `keys` lead to from `slot`, all of them elements that are
/// there. `None` when what is on the way is not for this walk, and
/// `Some(None)` when there is nothing: an element is missing, or null.
fn array_at<T>(
    slot: &mut Value,
    keys: &[KeyRef<'_>],
    change: impl FnOnce(&mut Shared<PhpArray>) -> Option<T>,
) -> Option<Option<T>> {
    let (mut cell, mut keys) = match walk(slot, keys)? {
        Reached::Array(array) => return change(array).map(Some),
        Reached::Nothing => return Some(None),
        Reached::Reference(cell, rest) => (cell, rest),
    };
    loop {
        // Only one cell is lent at a time: the next can be the same one.
        let next = match walk(&mut *cell.try_borrow_mut().ok()?, keys)? {
            Reached::Array(array) => return change(array).map(Some),
            Reached::Nothing => return Some(None),
            Reached::Reference(next, rest) => {
                keys = rest;
                next
            }
        };
        cell = next;
    }
}

/// How far [`walk`] comes.
enum Reached<'a, 'k> {
    Array(&'a mut Shared<PhpArray>),
    Nothing,
    /// A reference, and the keys below it.
    Reference(Shared<RefCell<Value>>, &'k [KeyRef<'k>]),
}

/// Follows `keys` through arrays up to the first reference, and separates each
/// array from its other owners, also when the element turns out to be missing:
/// PHP does, and an array that contains itself shows it.
fn walk<'a, 'k>(mut slot: &'a mut Value, mut keys: &'k [KeyRef<'k>]) -> Option<Reached<'a, 'k>> {
    loop {
        let array = match slot {
            Value::Array(array) => array,
            Value::Reference(cell) => return Some(Reached::Reference(cell.clone(), keys)),
            Value::Null => return Some(Reached::Nothing),
            _ => return None,
        };
        let Some((first, rest)) = keys.split_first() else {
            return Some(Reached::Array(array));
        };
        let Some(element) = first.get_mut(Shared::make_mut(array)) else {
            return Some(Reached::Nothing);
        };
        slot = element;
        keys = rest;
    }
}
