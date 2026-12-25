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
//! what holds it and reads its keys, [`Machine::in_root`] lends the value
//! the path starts at, and [`array_at`] walks down from there. Each array on
//! the way is separated from its other owners (copy on write). A reference
//! on the way is followed, as PHP does: a by-reference call leaves one in
//! the property it was given. An array can contain itself through one, so
//! the walk lets go of a reference before it looks into the next.
//!
//! None of this runs PHP code. A magic method, a hook, `ArrayAccess`, a
//! lazy object, a readonly property, and everything that warns or throws
//! answer `None` with nothing changed that PHP code could see, and the VM's
//! handler does the whole of it.

use std::cell::RefCell;
use std::rc::Rc;

use phera_bytecode::{Path, PathBase, PathId, Reg, Step as PathStep};
use phera_value::{ArrayKey, Object, PhpArray, Value};

use crate::access_mode::Creation;
use crate::calls::execution_loop::{Machine, Position, Step};
use crate::calls::fast_element_writes::Keys;
use crate::classes::Class;
use crate::classes::property_table::{PackedProp, PackedStaticProp};
use crate::element_writes::Target;
use crate::reference_holders::ReferenceHolders;

/// What holds the value a path starts at, past its last property.
enum Root {
    /// A register of the running frame, by its index in all registers.
    Local(usize),
    Property(Rc<Object>, PackedProp),
    Static(PackedStaticProp),
}

/// Where a path leads: its root, and the elements below that.
struct Place {
    root: Root,
    /// `None` for the root itself.
    keys: Option<Keys>,
}

impl Machine<'_> {
    fn place(&self, position: Position, path: &Path) -> Option<Place> {
        let steps = path.steps.as_slice();
        let last_property = steps
            .iter()
            .rposition(|step| !matches!(step, PathStep::Index(_) | PathStep::Append));
        let scope = self.caller_scope_index(position);
        let (root, below) = match last_property {
            Some(at) => {
                let PathStep::Property(name) = *steps.get(at)? else {
                    return None;
                };
                let holder = steps.get(..at)?;
                let object = self.resolve_target_object(position, path.base, holder, scope)?;
                let (_, packed) = self.resolve_prop(position, &object, name, scope)?;
                if !packed.is_plain_writable() {
                    return None;
                }
                (Root::Property(object, packed), steps.get(at + 1..)?)
            }
            None => match path.base {
                PathBase::Register(local) => {
                    (Root::Local(position.frame.base() + local.index()), steps)
                }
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
        let keys = match below {
            [] => None,
            below => Some(self.write_keys(position, below)?),
        };
        Some(Place { root, keys })
    }

    /// Lends the slot of `root`, which can hold a reference. `None` for an
    /// empty one, whose first value is the VM's to give.
    fn in_root<T>(
        &mut self,
        root: &Root,
        change: impl FnOnce(&mut Value) -> Option<T>,
    ) -> Option<T> {
        match root {
            Root::Local(slot) => change(self.registers.slot_mut_at(*slot)?.as_mut()?),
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

    /// Stores `value` in the element that `path` names, below a property, a
    /// static property or a reference. What it replaced, for the caller to
    /// release.
    pub(super) fn write_element_at(
        &mut self,
        position: Position,
        path: &Path,
        value: &mut Option<Value>,
    ) -> Option<Option<Value>> {
        use crate::element_writes::{writable_creating, write_creating};
        let Place { root, keys } = self.place(position, path)?;
        let keys = keys?;
        self.in_root(&root, |slot| {
            in_array(slot, |array| {
                if !writable_creating(array, keys.as_slice(), keys.target) {
                    return None;
                }
                write_creating(array, keys.as_slice(), keys.target, value.take()?)
            })
        })
    }

    /// `UnsetPath` of an array element. A place that is not there is no
    /// error.
    #[inline(never)]
    pub(super) fn unset_element_at(&mut self, position: Position, path: PathId) -> Step {
        let Some(path) = self
            .code
            .function(position.frame.function)
            .paths
            .get(path.index())
        else {
            return Step::Slow;
        };
        let removed = self.place(position, path).and_then(|place| {
            let keys = place.keys?;
            let Target::Last = keys.target else {
                return None;
            };
            let (last, levels) = keys.as_slice().split_last()?;
            self.in_root(&place.root, |slot| {
                array_at(slot, levels, |array| Some(Rc::make_mut(array).remove(last)))
            })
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
        let Place { root, keys } = self.place(position, path)?;
        match keys {
            // `$slot = &$this->list[]`: a new element that is null.
            Some(keys) if matches!(keys.target, Target::Append) => {
                if creation == Creation::Existing {
                    return None;
                }
                self.in_root(&root, |slot| {
                    array_at(slot, keys.as_slice(), |array| {
                        let mut element = Value::Null;
                        let reference = as_reference(&mut element);
                        Rc::make_mut(array).push(element).ok()?;
                        Some(reference)
                    })
                    .flatten()
                })
            }
            Some(keys) => {
                let (last, levels) = keys.as_slice().split_last()?;
                self.in_root(&root, |slot| {
                    array_at(slot, levels, |array| {
                        if creation == Creation::Existing {
                            array.get(last)?;
                        }
                        let array = Rc::make_mut(array);
                        if let Some(element) = array.get_mut(last) {
                            return Some(as_reference(element));
                        }
                        let mut element = Value::Null;
                        let reference = as_reference(&mut element);
                        array.insert(last.clone(), element);
                        Some(reference)
                    })
                    .flatten()
                })
            }
            None => match &root {
                Root::Local(_) => None,
                Root::Property(_, packed) if packed.is_untyped() => {
                    self.in_root(&root, |slot| Some(as_reference(slot)))
                }
                Root::Property(object, packed) => self.typed_property_reference(object, *packed),
                Root::Static(packed) => self.static_reference(position, path, *packed),
            },
        }
    }

    /// A reference to a typed property carries the property's type, which
    /// the side table of references keeps.
    #[inline(never)]
    fn typed_property_reference(&self, object: &Rc<Object>, packed: PackedProp) -> Option<Value> {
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
        return Value::Reference(cell.clone());
    }
    let reference = Value::Reference(Rc::new(RefCell::new(std::mem::take(slot))));
    *slot = reference.clone();
    reference
}

/// Changes the array that `slot` holds, itself or through a reference. It
/// stays an array, so no declared type of the reference has to be asked.
fn in_array<T>(slot: &mut Value, change: impl FnOnce(&mut Rc<PhpArray>) -> Option<T>) -> Option<T> {
    match slot {
        Value::Array(array) => change(array),
        Value::Reference(cell) => match &mut *cell.try_borrow_mut().ok()? {
            Value::Array(array) => change(array),
            _ => None,
        },
        _ => None,
    }
}

/// Lends the array `keys` lead to from `slot`, all of them elements that are
/// there. `None` when what is on the way is not for this walk, and
/// `Some(None)` when there is nothing: an element is missing, or null.
fn array_at<T>(
    slot: &mut Value,
    keys: &[ArrayKey],
    change: impl FnOnce(&mut Rc<PhpArray>) -> Option<T>,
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
    Array(&'a mut Rc<PhpArray>),
    Nothing,
    /// A reference, and the keys below it.
    Reference(Rc<RefCell<Value>>, &'k [ArrayKey]),
}

/// Follows `keys` through arrays up to the first reference, and separates each
/// array from its other owners, also when the element turns out to be missing:
/// PHP does, and an array that contains itself shows it.
fn walk<'a, 'k>(mut slot: &'a mut Value, mut keys: &'k [ArrayKey]) -> Option<Reached<'a, 'k>> {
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
        let Some(element) = Rc::make_mut(array).get_mut(first) else {
            return Some(Reached::Nothing);
        };
        slot = element;
        keys = rest;
    }
}
