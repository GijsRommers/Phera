//! `foreach` over the properties of an object.
//!
//! ```php
//! foreach ($options as $name => $value) {   // what this scope may see
//!     $options->checked = true;             // visited too, at the end
//!     unset($options->old);                 // no longer visited
//! }
//! ```
//!
//! A loop over an array keeps the array as it was. An object is a handle,
//! so a loop over it, by value too, walks the object itself: first the
//! slots of the declared properties, then the others in the order they were
//! added. [`ObjectWalk`] is the loop by value; a loop by reference shares
//! each property's cell.

use crate::calls::execution_loop::{Machine, Position, Step};
use crate::calls::frame::{IteratorState, Walked};
use crate::calls::registers::Tail;
use crate::classes::{Class, ClassTable, property_facts::PropertyFacts};
use crate::iteration::element_value;
use crate::{Vm, path_update::property_name};
use phera_bytecode::{IterId, Reg, Target, Visibility};
use phera_extension_api::NativeError;
use phera_value::Shared;
use phera_value::{ArrayKey, LiveWalk, Object, Value};
use std::cell::RefCell;

/// A `foreach` by value over an object without property hooks.
pub(crate) struct ObjectWalk {
    object: Shared<Object>,
    /// The position among the undeclared properties, for a loop that is
    /// past the declared ones.
    others: Option<LiveWalk>,
}

/// What a look for the next property gave.
enum Round {
    /// Its name, when the loop has a key, and its value.
    Found(Option<Value>, Value),
    /// No declared one is left, but the object has undeclared ones.
    Others,
    Ended,
    /// Only the scope can tell whether the next one is visible.
    Asks,
}

/// Who looks at the properties: code of class `scope`.
#[derive(Clone, Copy)]
pub(crate) struct Viewer<'a> {
    pub(crate) classes: &'a ClassTable,
    pub(crate) scope: Option<&'a Class>,
}

impl Viewer<'_> {
    /// Whether the property in slot `slot` of `class`, the object's, is
    /// visible.
    fn sees_slot(self, object: &Object, class: &Class, slot: usize) -> bool {
        let Some(property) = class.defaults.get(slot) else {
            return true;
        };
        let Some(scope) = self.scope else {
            return property.visibility == Visibility::Public;
        };
        if property.declaring == scope.name {
            return true;
        }
        match property.visibility {
            Visibility::Private => false,
            Visibility::Protected if std::ptr::eq(scope, class) => true,
            // Only a parent of the class can have a private property of the
            // same name, which it then sees in the place of this one.
            Visibility::Public if !class.derives_from_index(scope.index) => true,
            _ => self.sees_name(object, &property.key),
        }
    }

    /// Whether its name leads this scope to the property stored under `key`.
    fn sees_name(self, object: &Object, key: &ArrayKey) -> bool {
        let name = property_name(key);
        crate::properties::resolve_property_key_in(self.classes, self.scope, object, &name)
            .is_ok_and(|(found, _)| found == *key)
    }
}

/// The declared properties that a loop's code may see, a bit for each of the
/// first slots. Neither its scope nor the object's class changes while it
/// runs.
#[derive(Clone, Copy)]
pub(crate) struct Visible(u32);

impl Visible {
    /// Every property is visible, undeclared ones too. Without this only the
    /// scope can tell, about a slot that has no bit, or about an undeclared
    /// property with the name of a private one.
    const ALL: u32 = 1 << Self::SLOTS;
    const SLOTS: usize = u32::BITS as usize - 1;

    fn of(object: &Object, class: &Class, viewer: Viewer<'_>) -> Self {
        if !class.property_table().has_hidden() {
            return Self(Self::ALL);
        }
        let slots = 0..class.defaults.len().min(Self::SLOTS);
        Self(
            slots
                .filter(|&slot| viewer.sees_slot(object, class, slot))
                .fold(0, |seen, slot| seen | 1 << slot),
        )
    }

    #[inline(always)]
    fn is_all(self) -> bool {
        self.0 & Self::ALL != 0
    }

    /// Whether slot `slot` is visible; `None` when the scope has to tell.
    #[inline(always)]
    fn slot(self, slot: usize) -> Option<bool> {
        match self.is_all() {
            true => Some(true),
            false => (slot < Self::SLOTS).then(|| self.0 & 1 << slot != 0),
        }
    }
}

impl ObjectWalk {
    /// The loop over `object`, unless its class supplies the properties
    /// itself or has hooks that a loop calls.
    fn over(object: &Shared<Object>, viewer: Viewer<'_>) -> Option<Walked> {
        let class = object.class.as_any().downcast_ref::<Class>()?;
        let supplies = class
            .hooks
            .as_ref()
            .is_some_and(|hooks| hooks.properties.is_some());
        (!supplies).then(|| Walked::Object {
            visible: Visible::of(object, class, viewer),
            walk: Self {
                object: object.clone(),
                others: None,
            },
        })
    }

    /// The next visible property: its name, when `keyed`, and its value.
    /// `next` is the loop's position among the declared properties. Without
    /// a `viewer` it can be [`Round::Asks`], with nothing changed.
    #[inline(always)]
    fn next(
        &mut self,
        next: &mut usize,
        visible: Visible,
        keyed: bool,
        viewer: Option<Viewer<'_>>,
    ) -> Round {
        let mut round = match self.others {
            Some(_) => Round::Others,
            None => self.next_declared(next, visible, keyed, viewer),
        };
        if matches!(round, Round::Others) {
            round = match viewer {
                None if !visible.is_all() => Round::Asks,
                viewer => self.next_other(keyed, viewer.filter(|_| !visible.is_all())),
            };
        }
        if matches!(round, Round::Ended) {
            *next = IteratorState::END;
        }
        round
    }

    /// The first property from slot `next` on that has a value and that this
    /// loop is known to see, after its slot. `None` for a round that needs
    /// [`Self::next`]: when no declared one is left, only the scope can tell
    /// whether one is visible, or its value still has to be made.
    #[inline(always)]
    fn declared_value(&self, next: usize, visible: Visible) -> Option<(usize, Value)> {
        if self.others.is_some() {
            return None;
        }
        let found = self.object.with_properties(|properties| {
            for slot in next..properties.layout()?.len() {
                if visible.slot(slot)?
                    && let Some(value) = properties.slot_entry_fast(slot)?
                {
                    return Some((slot, element_value(value)));
                }
            }
            None
        });
        found.flatten()
    }

    /// The name of the declared property in slot `slot`.
    #[inline(always)]
    fn declared_name(&self, slot: usize) -> Option<Value> {
        let name = self.object.with_properties(|properties| {
            let key = properties.layout()?.keys().get(slot)?;
            Some(name_of(key.clone()))
        });
        name.flatten()
    }

    #[inline(always)]
    fn next_declared(
        &self,
        next: &mut usize,
        visible: Visible,
        keyed: bool,
        viewer: Option<Viewer<'_>>,
    ) -> Round {
        let object = &*self.object;
        let round = object.with_properties(|properties| {
            let declared = properties.layout().map_or(&[][..], |layout| layout.keys());
            while let Some(key) = declared.get(*next) {
                let slot = *next;
                let sees = match (visible.slot(slot), viewer) {
                    (Some(sees), _) => sees,
                    (None, Some(viewer)) => object
                        .class
                        .as_any()
                        .downcast_ref::<Class>()
                        .is_none_or(|class| viewer.sees_slot(object, class, slot)),
                    (None, None) => return Round::Asks,
                };
                *next += 1;
                if sees && let Some(value) = properties.slot(slot) {
                    let name = keyed.then(|| name_of(key.clone()));
                    return Round::Found(name, element_value(value));
                }
            }
            match properties.others() {
                Some(_) => Round::Others,
                None => Round::Ended,
            }
        });
        round.unwrap_or(Round::Ended)
    }

    /// The next undeclared property; `viewer` when it may not see them all.
    #[inline(always)]
    fn next_other(&mut self, keyed: bool, viewer: Option<Viewer<'_>>) -> Round {
        let object = &*self.object;
        let found = object.update(|properties| {
            let others = properties.others_mut()?;
            let walk = self.others.get_or_insert_with(LiveWalk::start);
            let mut position = walk.position_in(others);
            if !keyed && viewer.is_none() {
                if let Some((at, value)) = others.live_value(position) {
                    walk.go_to(at + 1);
                    return Some(Round::Found(None, element_value(value)));
                }
            } else {
                while let Some((at, key, value)) = others.live_entry(position) {
                    position = at + 1;
                    // A property has a mangled name only where the class
                    // does not declare it.
                    if is_mangled(&key)
                        || viewer.is_none_or(|viewer| viewer.sees_name(object, &key))
                    {
                        walk.go_to(position);
                        let name = keyed.then(|| name_of(key));
                        return Some(Round::Found(name, element_value(value)));
                    }
                }
            }
            if let Some(walk) = self.others.take() {
                walk.leave(others);
            }
            None
        });
        found.flatten().unwrap_or(Round::Ended)
    }

    /// The loop in the copy that a snapshot makes.
    pub(crate) fn fork(&self, fork: &mut phera_value::Fork<'_>) -> Self {
        Self {
            object: fork.object(&self.object),
            others: self.others.as_ref().map(|walk| fork.live_walk(walk)),
        }
    }
}

/// `"\0Class\0name"`, as `(array) $object` names a private property.
#[inline(always)]
fn is_mangled(key: &ArrayKey) -> bool {
    key.as_str_bytes()
        .is_some_and(|name| name.first() == Some(&0))
}

/// The name of a property as `$name` gets it, always a string.
#[inline(always)]
fn name_of(key: ArrayKey) -> Value {
    match key {
        key if is_mangled(&key) => unmangled(&key),
        ArrayKey::Interned(name) => Value::InternedStr(name),
        ArrayKey::String(name) => Value::String(name),
        key => Value::from(property_name(&key)),
    }
}

/// The name in a mangled key: a string of its own, as PHP makes one, where a
/// public property's name is the class's (`debug_zval_dump` tells them apart).
#[inline(never)]
fn unmangled(key: &ArrayKey) -> Value {
    let name = phera_value::split_property_key(key.as_str_bytes().unwrap_or_default()).0;
    Value::String(phera_value::PhpString::from(name))
}

/// `IterNext` and `IterNextKeyed` of a loop over a plain object: the
/// instruction that is next, or `None` with nothing done when a variable is
/// a reference, which is assigned to as such, or when only the scope can
/// tell what is visible. PHP writes the value first, then the key.
#[inline(always)]
pub(crate) fn property_step<const FIXED: bool>(
    state: &mut IteratorState,
    (key, value): (Option<Reg>, Reg),
    slots: &mut Tail<'_, FIXED>,
    (ip, end): (usize, Target),
    viewer: Option<Viewer<'_>>,
) -> Option<usize> {
    if slots.holds_reference(value) || key.is_some_and(|key| slots.holds_reference(key)) {
        return None;
    }
    let Walked::Object { walk, visible } = &mut state.walked else {
        return None;
    };
    if let Some((slot, property)) = walk.declared_value(state.next, *visible) {
        let name = match key {
            Some(key) => Some((key, walk.declared_name(slot)?)),
            None => None,
        };
        state.next = slot + 1;
        slots.store::<false>(value, property);
        if let Some((key, name)) = name {
            slots.store::<false>(key, name);
        }
        return Some(ip);
    }
    match walk.next(&mut state.next, *visible, key.is_some(), viewer) {
        Round::Found(name, property) => {
            slots.store::<false>(value, property);
            if let Some((key, name)) = key.zip(name) {
                slots.store::<false>(key, name);
            }
            Some(ip)
        }
        Round::Ended => Some(end.index()),
        Round::Asks | Round::Others => None,
    }
}

impl Machine<'_> {
    /// `IterStart` of a plain object.
    pub(super) fn start_object_iteration(
        &mut self,
        position: Position,
        iterator: IterId,
        source: Reg,
    ) -> Step {
        let slot = position.frame.base() + source.index();
        let Some(Some(Value::Object(object))) = self.registers.stored_at(slot) else {
            return Step::Slow;
        };
        let Some(class) = object.class.as_any().downcast_ref::<Class>() else {
            return Step::Slow;
        };
        if object.class.is_traversable()
            || class.property_facts().has(PropertyFacts::HOOKS)
            || (self.classes.has_lazy_objects && object.lazy().is_some())
        {
            return Step::Slow;
        }
        let viewer = Viewer {
            classes: self.classes,
            scope: self
                .caller_scope_index(position)
                .map(|scope| &**self.classes.class(scope)),
        };
        let Some(walked) = ObjectWalk::over(object, viewer) else {
            return Step::Slow;
        };
        let loops = self.stack.current_iterators_mut();
        if !loops.is_free(iterator.0) {
            return Step::Slow;
        }
        loops.insert(iterator.0, IteratorState::over(walked));
        match position.frame.has_iterators() {
            true => Step::Done(position.ip),
            false => Step::Switched(position.ip),
        }
    }

    /// [`property_step`] for a loop that has to know its scope.
    #[inline(never)]
    pub(crate) fn next_property(
        &mut self,
        position: Position,
        iterator: IterId,
        targets: (Option<Reg>, Reg),
        end: Target,
    ) -> Step {
        let scope = self.caller_scope_index(position);
        let viewer = Viewer {
            classes: self.classes,
            scope: scope.map(|scope| &**self.classes.class(scope)),
        };
        let loops = self.stack.current_iterators_present();
        let Some(state) = loops.and_then(|loops| loops.get_mut(iterator.0)) else {
            return Step::Slow;
        };
        let slots = &mut self.registers.tail_mut(position.frame.base());
        let next = (position.ip, end);
        match property_step(state, targets, slots, next, Some(viewer)) {
            Some(ip) => Step::Done(ip),
            None => Step::Slow,
        }
    }

    /// The next round of a loop over an object's properties, or by reference.
    #[inline]
    pub(crate) fn next_live(
        &mut self,
        position: Position,
        iterator: IterId,
        targets: (Option<Reg>, Reg),
        end: Target,
    ) -> Step {
        let walked = self
            .stack
            .current_iterators_present()
            .and_then(|loops| loops.get_mut(iterator.0))
            .map(|state| &state.walked);
        match walked {
            Some(Walked::Object { .. }) => self.next_property(position, iterator, targets, end),
            Some(Walked::Reference { .. }) => self.next_reference(position, iterator, targets, end),
            _ => Step::Slow,
        }
    }
}

impl Vm {
    /// The state of a loop by value over a plain object.
    pub(crate) fn object_walk(&self, object: &Shared<Object>) -> Option<IteratorState> {
        let frame = self.current();
        let viewer = Viewer {
            classes: &self.classes,
            scope: frame
                .as_ref()
                .and_then(|frame| frame.scope())
                .map(|scope| &**scope),
        };
        ObjectWalk::over(object, viewer).map(IteratorState::over)
    }

    /// The next round of such a loop.
    pub(crate) fn next_object_value(
        &mut self,
        state: &mut IteratorState,
        key: Option<Reg>,
        destination: Reg,
        end: Target,
    ) -> Result<(), NativeError> {
        let Walked::Object { walk, visible } = &mut state.walked else {
            return Err(internal_error!("a loop over an object without the object"));
        };
        let frame = self.current();
        let viewer = Viewer {
            classes: &self.classes,
            scope: frame
                .as_ref()
                .and_then(|frame| frame.scope())
                .map(|scope| &**scope),
        };
        let round = walk.next(&mut state.next, *visible, key.is_some(), Some(viewer));
        let Round::Found(name, value) = round else {
            return self.jump(end);
        };
        self.set_iteration_target(destination, value)?;
        if let Some((key, name)) = key.zip(name) {
            self.set_iteration_target(key, name)?;
        }
        Ok(())
    }

    /// Resolve visibility against raw keys while preserving insertion positions after deletions.
    pub(crate) fn next_object_reference(
        &mut self,
        state: &mut IteratorState,
        object: &Shared<Object>,
        key: Option<Reg>,
        destination: Reg,
        end: Target,
    ) -> Result<(), NativeError> {
        let properties = object.to_array();
        let Walked::Reference { walk, .. } = &state.walked else {
            return Err(internal_error!("a loop by reference without its position"));
        };
        let mut position = properties.live_from(walk.position_in_object(object.id));
        while let Some(index) = position {
            let Some((stored_key, value)) = properties.entry_at(index) else {
                break;
            };
            let name = property_name(&stored_key);
            if self
                .property_key(object, &name)
                .is_ok_and(|resolved| resolved == stored_key)
            {
                let reference = self.object_iteration_cell(object, &stored_key, value.clone())?;
                walk.go_to(index + 1);
                if let Some(key) = key {
                    self.set_iteration_target(key, Value::from(name))?;
                }
                drop(properties);
                let previous = self
                    .current()
                    .and_then(|frame| frame.slots(&self.registers).get(destination.index()))
                    .and_then(crate::calls::registers::Operand::into_owned);
                self.set_iteration_target(destination, reference)?;
                if let Some(Value::Reference(reference)) = previous {
                    self.release_property_reference(reference);
                }
                return Ok(());
            }
            position = properties.next_position(index);
        }
        self.release_iterator_subject(state)?;
        self.jump(end)
    }

    pub(crate) fn object_iteration_cell(
        &mut self,
        object: &Shared<Object>,
        key: &ArrayKey,
        value: Value,
    ) -> Result<Value, NativeError> {
        self.check_iteration_reference(object, key)?;
        let reference = match value {
            Value::Reference(cell) => cell,
            value => Shared::new(RefCell::new(value)),
        };
        crate::reference_holders::ReferenceHolders::track_object(
            &self.property_references,
            object,
            key,
            &reference,
        )?;
        let reference = Value::Reference(reference);
        object.set(key.clone(), reference.clone());
        Ok(reference)
    }

    /// Foreach must reject readonly aliases just like an explicit property reference.
    fn check_iteration_reference(
        &self,
        object: &Object,
        key: &ArrayKey,
    ) -> Result<(), NativeError> {
        if let Some(class) = self.classes.get(object.class.name())
            && let Some(property) = class.default_keyed(key, |property| property.is_readonly)
        {
            return Err(NativeError::error(format!(
                "Cannot acquire reference to readonly property {}::${}",
                phera_value::class_display_name(&property.declaring),
                property.name
            )));
        }
        Ok(())
    }
}
