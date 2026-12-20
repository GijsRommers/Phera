//! Reading, writing, testing and removing properties by name, with
//! visibility, `readonly`, types and the magic methods.

use phera_bytecode::{FetchMode, Visibility};

use super::array::WordArray;
use super::classes::{Method, is, visibility_name};
use super::frame::NONE;
use super::heap::{OBJECT_CLONING, OBJECT_UNSET_TYPED, Payload};
use super::places::Place;
use super::val::WordVal;
use super::{Res, WordVm};

/// The magic methods that stand in for a property.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Guard {
    Get,
    Set,
    Isset,
    Unset,
}

/// Where a property name leads for code in some class.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Found {
    Slot(u32),
    /// Not declared: perhaps among the object's dynamic properties.
    Undeclared,
    /// Declared, but out of reach of the running code.
    Hidden(u32),
}

/// What is about to happen to a property.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Change {
    Assign,
    /// Something in it is written, or a reference to it is made.
    Inside,
    Unset,
}

impl WordVm<'_> {
    pub(super) fn find_property(&self, class: u32, name: WordVal, scope: u32) -> Found {
        let name = self.interned_name(name);
        // A private property of the running class hides one a subclass
        // declares under the same name.
        if scope != NONE && scope != class && self.is_subclass(class, scope) {
            let own = &self.classes[scope as usize];
            if let Some(&slot) = own.slots.get(&name) {
                let property = &own.properties[slot as usize];
                if property.visibility == Visibility::Private && property.declaring == scope {
                    return Found::Slot(slot);
                }
            }
        }
        let linked = &self.classes[class as usize];
        let Some(&slot) = linked.slots.get(&name) else {
            return Found::Undeclared;
        };
        let property = &linked.properties[slot as usize];
        if self.may_access(property.visibility, property.declaring, scope) {
            Found::Slot(slot)
        } else if property.visibility == Visibility::Private && property.declaring != class {
            // A parent's private property does not exist here.
            Found::Undeclared
        } else {
            Found::Hidden(slot)
        }
    }

    /// Runs a magic method unless it is already running for this property:
    /// `$this->total` in `__get('total')` is the property itself, while
    /// `$this->lines` there is another `__get`.
    fn guarded(
        &mut self,
        guard: Guard,
        method: Option<Method>,
        object: WordVal,
        arguments: &[WordVal],
    ) -> Res<Option<WordVal>> {
        let Some(method) = method else {
            return Ok(None);
        };
        let running = (object.handle(), self.interned_name(arguments[0]), guard);
        if self.guards.contains(&running) {
            return Ok(None);
        }
        self.guards.push(running);
        let object = self.heap.own(object);
        let result = self.call_magic(method, object, arguments);
        self.guards.pop();
        self.release(object)?;
        result.map(Some)
    }

    /// `$object->count` where `$count` is static: PHP has a notice for it and
    /// then looks for a dynamic property.
    fn refuse_static(&mut self, class: u32, name: WordVal, found: Found) -> Res {
        let name = self.interned_name(name);
        if matches!(found, Found::Undeclared)
            && self.classes[class as usize].statics.contains_key(&name)
        {
            return self.unsupported("a static property used through an object");
        }
        Ok(())
    }

    /// The value behind a name, still the object's.
    fn property_value(&self, object: WordVal, name: WordVal, found: Found) -> WordVal {
        let object = self.heap.object(object);
        match found {
            Found::Slot(slot) => object.slots[slot as usize],
            Found::Hidden(_) => WordVal::UNDEF,
            Found::Undeclared => object
                .dynamic
                .as_ref()
                .and_then(|dynamic| {
                    dynamic.get(self.heap.strings.name_key(name), &self.heap.strings)
                })
                .unwrap_or(WordVal::UNDEF),
        }
    }

    /// `$object->name`, as the mode asks for what is missing.
    pub(super) fn read_property(
        &mut self,
        object: WordVal,
        name: WordVal,
        mode: FetchMode,
    ) -> Res<WordVal> {
        let class = self.heap.object(object).class;
        let found = self.find_property(class, name, self.scope());
        let value = self.heap.deref(self.property_value(object, name, found));
        if !value.is_undef() {
            return Ok(self.heap.own(value));
        }
        let mut magic = self.classes[class as usize].magic;
        if !self.magic_stands_in(object, found) {
            (magic.get, magic.isset) = (None, None);
        }
        if matches!(mode, FetchMode::Quiet | FetchMode::Isset | FetchMode::Empty) {
            match self.guarded(Guard::Isset, magic.isset, object, &[name])? {
                Some(exists) => {
                    let set = self.truthy(exists)?;
                    self.release(exists)?;
                    if !set || mode == FetchMode::Isset {
                        return Ok(if set { WordVal::TRUE } else { WordVal::NULL });
                    }
                }
                // `$object->name ?? 1` asks `__get` of a class without
                // `__isset`, and `isset` does not.
                None if mode == FetchMode::Quiet && magic.isset.is_none() => {}
                None => return Ok(WordVal::NULL),
            }
            let value = self.guarded(Guard::Get, magic.get, object, &[name])?;
            return match value {
                Some(value) => self.check_got(class, found, value),
                None => Ok(WordVal::NULL),
            };
        }
        if let Some(value) = self.guarded(Guard::Get, magic.get, object, &[name])? {
            return self.check_got(class, found, value);
        }
        self.refuse_static(class, name, found)?;
        let display = self.classes[class as usize].display.clone();
        match found {
            Found::Hidden(slot) => {
                let property = &self.classes[class as usize].properties[slot as usize];
                self.not_accessible(visibility_name(property.visibility), class, name)
            }
            Found::Slot(slot) if self.is_typed(class, slot) => {
                let property = &self.classes[class as usize].properties[slot as usize];
                let message = format!(
                    "Typed property {}::${} must not be accessed before initialization",
                    self.classes[property.declaring as usize].display,
                    self.text(name)
                );
                self.throw_error("Error", message)
            }
            _ => {
                self.refuse_host_object(object, "the properties of an object of an extension")?;
                self.check_property_name(name)?;
                let message = format!("Undefined property: {display}::${}", self.text(name));
                self.warn(&message)?;
                Ok(WordVal::NULL)
            }
        }
    }

    /// Whether `__get` and its like are asked about a property without a
    /// value. A typed one has to have been unset.
    fn magic_stands_in(&self, object: WordVal, found: Found) -> bool {
        let object = self.heap.object(object);
        match found {
            Found::Slot(slot) if self.is_typed(object.class, slot) => {
                object.flags & OBJECT_UNSET_TYPED != 0
            }
            _ => true,
        }
    }

    /// What `__get` answers for an unset property has the property's type.
    /// `function &__get` answers a reference, whose value is converted too.
    fn check_got(&mut self, class: u32, found: Found, answer: WordVal) -> Res<WordVal> {
        if !answer.is_ref() {
            return self.check_got_value(class, found, answer);
        }
        let before = self.heap.own(self.heap.referent(answer));
        let checked = self.check_got_value(class, found, before);
        let value = self.or_drop(checked, answer)?;
        if value != self.heap.referent(answer) {
            let copy = self.heap.own(value);
            let stored = self.assign_reference(answer, copy);
            let stored = self.or_drop(stored, value);
            self.or_drop(stored, answer)?;
        }
        self.release(answer)?;
        Ok(value)
    }

    fn check_got_value(&mut self, class: u32, found: Found, value: WordVal) -> Res<WordVal> {
        let Found::Slot(slot) = found else {
            return Ok(value);
        };
        let property = &self.classes[class as usize].properties[slot as usize];
        let (declaring, name) = (property.declaring, property.name);
        let Some(ty) = property.ty else {
            return Ok(value);
        };
        let strict = self.function().source.strict_types;
        match self.coerce_in(value, ty, strict, declaring)? {
            Ok(value) => Ok(value),
            Err(value) => {
                let given = self.type_name(value);
                self.drop_quietly(value);
                let display = &self.classes[declaring as usize].display;
                let message = format!(
                    "Value of type {given} returned from {display}::__get() must be compatible \
                     with unset property {display}::${} of type {}",
                    self.text(name),
                    self.type_display(ty, declaring),
                );
                self.throw_error("TypeError", message)
            }
        }
    }

    fn is_typed(&self, class: u32, slot: u32) -> bool {
        self.classes[class as usize].properties[slot as usize]
            .ty
            .is_some()
    }

    /// Why a slot cannot be written from here, if it cannot: `readonly`, or
    /// a narrower `(set)` visibility.
    fn check_writable(&mut self, object: WordVal, slot: u32, change: Change) -> Res {
        let instance = self.heap.object(object);
        let initialized = !instance.slots[slot as usize].is_undef();
        let cloning = instance.flags & OBJECT_CLONING != 0;
        let property = &self.classes[instance.class as usize].properties[slot as usize];
        let (set, declaring) = (property.set_visibility, property.declaring);
        let (readonly, name) = (property.readonly, property.name);
        let property_name = format!(
            "{}::${}",
            self.classes[declaring as usize].display,
            self.text(name)
        );
        let verb = match change {
            Change::Assign => "modify",
            Change::Inside => "indirectly modify",
            Change::Unset => "unset",
        };
        if readonly && initialized {
            // `__clone` may write each of them once.
            let written = (object.handle(), slot);
            let allowed = cloning && change != Change::Inside;
            if !allowed || self.reinitialized.contains(&written) {
                let message = format!("Cannot {verb} readonly property {property_name}");
                return self.throw_error("Error", message);
            }
        }
        if !self.may_access(set, declaring, self.scope()) {
            let message = format!(
                "Cannot {verb} {}(set) {}property {property_name} from {}",
                visibility_name(set),
                if readonly { "readonly " } else { "" },
                self.scope_name()
            );
            return self.throw_error("Error", message);
        }
        if readonly && cloning {
            self.reinitialized.push((object.handle(), slot));
        }
        Ok(())
    }

    /// `$object->name = $value`. The value changes owner.
    pub(super) fn assign_property(
        &mut self,
        object: WordVal,
        name: WordVal,
        value: WordVal,
    ) -> Res {
        let class = self.heap.object(object).class;
        let found = self.find_property(class, name, self.scope());
        let current = self.property_value(object, name, found);
        if current.is_undef() && self.magic_stands_in(object, found) {
            let set = self.classes[class as usize].magic.set;
            match self.guarded(Guard::Set, set, object, &[name, value]) {
                Ok(None) => {}
                Ok(Some(result)) => {
                    self.release(result)?;
                    return self.release(value);
                }
                Err(error) => {
                    self.drop_quietly(value);
                    return Err(error);
                }
            }
        }
        match found {
            Found::Slot(slot) => self.assign_slot(object, slot, value),
            Found::Hidden(slot) => {
                self.drop_quietly(value);
                let visibility = self.classes[class as usize].properties[slot as usize].visibility;
                self.not_accessible(visibility_name(visibility), class, name)
            }
            Found::Undeclared => {
                if current.is_undef() {
                    let allowed = self.check_dynamic(object, name);
                    self.or_drop(allowed, value)?;
                }
                let place = self.dynamic_place(object, name);
                self.store(place, value)
            }
        }
    }

    /// Writes a slot that is in reach, checking its type.
    pub(super) fn assign_slot(&mut self, object: WordVal, slot: u32, value: WordVal) -> Res {
        let class = self.heap.object(object).class;
        let property = &self.classes[class as usize].properties[slot as usize];
        if (property.readonly || property.set_visibility != property.visibility)
            && let Err(error) = self.check_writable(object, slot, Change::Assign)
        {
            self.drop_quietly(value);
            return Err(error);
        }
        let ty = self.classes[class as usize].properties[slot as usize].ty;
        let value = match ty {
            // Converting can run `__toString`, which can let go of the object.
            Some(ty) if value.is_object() => {
                let held = self.heap.own(object);
                let converted = self.coerce_property(value, ty, class, slot);
                let stored = converted.and_then(|value| {
                    self.keep_converted(value);
                    self.store(Place::Slot(object.handle(), slot), value)
                });
                self.forget_failed_write(&stored, object, slot);
                self.drop_quietly(held);
                return stored;
            }
            Some(ty) => {
                let converted = self.coerce_property(value, ty, class, slot);
                self.forget_failed_write(&converted, object, slot);
                let value = converted?;
                self.keep_converted(value);
                value
            }
            None => value,
        };
        self.store(Place::Slot(object.handle(), slot), value)
    }

    /// A write in `__clone` that failed leaves the property to be written.
    fn forget_failed_write<T>(&mut self, result: &Res<T>, object: WordVal, slot: u32) {
        if result.is_err() {
            self.reinitialized
                .retain(|&written| written != (object.handle(), slot));
        }
    }

    /// Remembers what a property made of an assigned value, if the program
    /// uses the assignment as an expression.
    pub(super) fn keep_converted(&mut self, value: WordVal) {
        if std::mem::take(&mut self.keeps_converted) {
            self.converted = self.heap.own(value);
        }
    }

    /// A null byte at the start marks the hidden properties of an object that
    /// was cast to an array. No property can be reached by such a name.
    fn check_property_name(&mut self, name: WordVal) -> Res {
        if self.heap.strings.bytes(name).starts_with(b"\0") {
            let message = r#"Cannot access property starting with "\0""#;
            return self.throw_error("Error", message.to_owned());
        }
        Ok(())
    }

    /// Creating an undeclared property is deprecated unless the class asks
    /// for it.
    fn check_dynamic(&mut self, object: WordVal, name: WordVal) -> Res {
        let class = self.heap.object(object).class;
        self.check_property_name(name)?;
        self.refuse_static(class, name, Found::Undeclared)?;
        let linked = &self.classes[class as usize];
        if linked.is(is::DYNAMIC_PROPERTIES) {
            return Ok(());
        }
        let display = linked.display.clone();
        let declared = linked
            .declaration
            .map(|id| &self.program.unit.classes[id.index()]);
        if linked.is(is::CLOSURE) || declared.is_some_and(|class| class.is_readonly) {
            let message = format!(
                "Cannot create dynamic property {display}::${}",
                self.text(name)
            );
            return self.throw_error("Error", message);
        }
        let message = format!(
            "Creation of dynamic property {display}::${} is deprecated",
            self.text(name)
        );
        self.heap.own(object);
        let mut allowed = self.deprecated(&message);
        if allowed.is_ok() && self.heap.count(object) == 1 {
            // An error handler let go of the object.
            let message = format!(
                "Cannot create dynamic property {display}::${}",
                self.text(name)
            );
            allowed = self.throw_error("Error", message);
        }
        self.drop_quietly(object);
        allowed
    }

    /// The place of a dynamic property, made when it is missing.
    fn dynamic_place(&mut self, object: WordVal, name: WordVal) -> Place {
        let key = self.heap.strings.name_key(name);
        let handle = object.handle();
        let dynamic = &self.heap.objects.data[handle as usize].dynamic;
        let found = dynamic
            .as_ref()
            .and_then(|d| d.find(key, &self.heap.strings));
        let position = found.unwrap_or_else(|| {
            self.heap.own(name);
            let dynamic = &mut self.heap.objects.data[handle as usize].dynamic;
            dynamic
                .get_or_insert_with(|| Box::new(WordArray::default()))
                .insert_new(key, WordVal::NULL)
        });
        Place::Dynamic(handle, position as u32)
    }

    /// The place behind `$object->name` for a write inside it
    /// (`$o->items[] = 1`) or a reference to it. `__get` supplies a copy.
    pub(super) fn property_place(
        &mut self,
        object: WordVal,
        name: WordVal,
        held: &mut Vec<WordVal>,
    ) -> Res<Place> {
        let class = self.heap.object(object).class;
        let found = self.find_property(class, name, self.scope());
        let current = self.property_value(object, name, found);
        if current.is_undef() && self.magic_stands_in(object, found) {
            let get = self.classes[class as usize].magic.get;
            if let Some(value) = self.guarded(Guard::Get, get, object, &[name])? {
                if !value.is_object() && !value.is_ref() {
                    let message = format!(
                        "Indirect modification of overloaded property {}::${} has no effect",
                        self.classes[class as usize].display,
                        self.text(name)
                    );
                    self.diagnose(super::errors::Severity::Notice, &message)?;
                }
                let cell = if value.is_ref() {
                    value
                } else {
                    self.heap.reference(value)
                };
                held.push(cell);
                self.heap.own(cell);
                let checked = self.check_got(class, found, cell)?;
                self.release(checked)?;
                return Ok(Place::Cell(cell));
            }
        }
        match found {
            Found::Slot(slot) => {
                let property = &self.classes[class as usize].properties[slot as usize];
                let guarded = property.readonly || property.set_visibility != property.visibility;
                if guarded && self.heap.deref(current).is_object() {
                    // What is inside the object may change. Which object it
                    // is may not, so a reference gets a copy of the handle.
                    let inner = self.heap.own(self.heap.deref(current));
                    let cell = self.heap.reference(inner);
                    held.push(cell);
                    return Ok(Place::Cell(cell));
                }
                if guarded {
                    if property.readonly && current.is_undef() {
                        // Its first value has to be a whole one.
                        let message = format!(
                            "Cannot indirectly modify readonly property {}::${}",
                            self.classes[property.declaring as usize].display,
                            self.text(name)
                        );
                        return self.throw_error("Error", message);
                    }
                    self.check_writable(object, slot, Change::Inside)?;
                }
                Ok(Place::Slot(object.handle(), slot))
            }
            Found::Hidden(slot) => {
                let visibility = self.classes[class as usize].properties[slot as usize].visibility;
                self.not_accessible(visibility_name(visibility), class, name)
            }
            Found::Undeclared => {
                if current.is_undef() {
                    self.check_dynamic(object, name)?;
                }
                Ok(self.dynamic_place(object, name))
            }
        }
    }

    /// `unset($object->name)`.
    pub(super) fn unset_property(&mut self, object: WordVal, name: WordVal) -> Res {
        let class = self.heap.object(object).class;
        let found = self.find_property(class, name, self.scope());
        let current = self.property_value(object, name, found);
        if current.is_undef() && self.magic_stands_in(object, found) {
            let unset = self.classes[class as usize].magic.unset;
            if let Some(result) = self.guarded(Guard::Unset, unset, object, &[name])? {
                return self.release(result);
            }
        }
        self.check_property_name(name)?;
        match found {
            Found::Slot(slot) => {
                let property = &self.classes[class as usize].properties[slot as usize];
                if property.readonly || property.set_visibility != property.visibility {
                    self.check_writable(object, slot, Change::Unset)?;
                }
                if self.is_typed(class, slot) {
                    self.heap.object_mut(object).flags |= OBJECT_UNSET_TYPED;
                }
                let slots = &mut self.heap.object_mut(object).slots;
                let old = std::mem::replace(&mut slots[slot as usize], WordVal::UNDEF);
                self.release(old)
            }
            Found::Hidden(slot) => {
                let visibility = self.classes[class as usize].properties[slot as usize].visibility;
                self.not_accessible(visibility_name(visibility), class, name)
            }
            Found::Undeclared => {
                self.refuse_static(class, name, found)?;
                let key = self.heap.strings.name_key(name);
                let handle = object.handle() as usize;
                let Some(dynamic) = &mut self.heap.objects.data[handle].dynamic else {
                    return Ok(());
                };
                let Some(at) = dynamic.find(key, &self.heap.strings) else {
                    return Ok(());
                };
                let (key, value) = dynamic.remove_at(at);
                if let Some(key) = key.owned() {
                    self.drop_quietly(key);
                }
                self.release(value)
            }
        }
    }

    /// The array an `ArrayIterator` goes over.
    pub(super) fn payload_array(&self, object: WordVal) -> WordVal {
        match self.heap.object(object).payload {
            Payload::Array(array) => array,
            _ => WordVal::EMPTY_ARR,
        }
    }
}
