//! Paths: `$a['x'][]`, `$this->items[$id]`, `Order::$count`.
//!
//! A read walks a path from value to value. A write walks from [`Place`] to
//! place: the address of a value, in indices. Each step makes what is
//! missing (a null becomes an array) and separates what is shared, so the
//! last place can be written as it is.

use phera_bytecode::{
    BinaryOp, FetchMode, IncDec, NameId, Path, PathBase, Reg, Step, TypeId, TypeMask,
};

use smallvec::SmallVec;

use super::array::{WordArray, WordKey};
use super::classes::is;
use super::errors::Severity;
use super::frame::NONE;
use super::val::WordVal;
use super::{Res, WordVm};

/// Where a value is stored. Valid until the container it names changes.
#[derive(Clone, Copy, Debug)]
pub(super) enum Place {
    /// An index into the register stack, not a register of the frame.
    Register(u32),
    /// A position in an array nothing else holds.
    Element(u32, u32),
    /// A declared property of an object.
    Slot(u32, u32),
    /// A position among an object's dynamic properties.
    Dynamic(u32, u32),
    /// The inside of a reference.
    Cell(WordVal),
}

/// What the elements of an iterator are wanted for, which decides the methods
/// that are called.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Gather {
    Count,
    Values,
    Pairs,
    /// `[...$iterator]`
    ForArray,
    /// `f(...$iterator)`
    ForArguments,
}

impl WordVm<'_> {
    pub(super) fn load(&self, place: Place) -> WordVal {
        match place {
            Place::Register(at) => self.stack[at as usize],
            Place::Element(array, at) => self.heap.arrays.data[array as usize].at(at as usize),
            Place::Slot(object, slot) => {
                self.heap.objects.data[object as usize].slots[slot as usize]
            }
            Place::Dynamic(object, at) => self.heap.objects.data[object as usize]
                .dynamic
                .as_ref()
                .map_or(WordVal::UNDEF, |dynamic| dynamic.at(at as usize)),
            Place::Cell(cell) => self.heap.referent(cell),
        }
    }

    /// Replaces what a place holds, references included. Answers the old
    /// value, which the caller owns.
    pub(super) fn replace(&mut self, place: Place, value: WordVal) -> WordVal {
        let target = match place {
            Place::Register(at) => {
                // Only registers of the running function have a mask to keep;
                // a global's frame is wide or rescanned (see `bind_global`).
                self.mark_register(at, value);
                &mut self.stack[at as usize]
            }
            Place::Element(array, at) => {
                let array = &mut self.heap.arrays.data[array as usize];
                array.has_refs |= value.is_ref();
                array.at_mut(at as usize)
            }
            Place::Slot(object, slot) => {
                &mut self.heap.objects.data[object as usize].slots[slot as usize]
            }
            Place::Dynamic(object, at) => {
                let dynamic = self.heap.objects.data[object as usize].dynamic.as_mut();
                let dynamic = dynamic.expect("the place was found here");
                dynamic.has_refs |= value.is_ref();
                dynamic.at_mut(at as usize)
            }
            Place::Cell(cell) => self.heap.referent_mut(cell),
        };
        std::mem::replace(target, value)
    }

    /// Sets the mask bit of a register given by its place in the stack. The
    /// register can belong to an outer frame: the file's, for a global.
    fn mark_register(&mut self, at: u32, value: WordVal) {
        if !value.is_rc() {
            return;
        }
        let frame = self.frames.iter_mut().rev().find(|frame| frame.base <= at);
        if let Some(frame) = frame {
            frame.rc_mask |= 1 << ((at - frame.base) & 63);
        }
    }

    /// `place = value`, through a reference when the place holds one.
    pub(super) fn store(&mut self, place: Place, value: WordVal) -> Res {
        let held = self.load(place);
        let place = if held.is_ref() {
            Place::Cell(held)
        } else {
            place
        };
        let value = match place {
            Place::Cell(cell) => self.value_for_reference(cell, value)?,
            _ => value,
        };
        let old = self.replace(place, value);
        self.release(old)
    }

    /// Makes a place a PHP reference if it is none, and answers the cell.
    /// The place keeps its own count.
    pub(super) fn bind_cell(&mut self, place: Place) -> Res<WordVal> {
        if let Place::Cell(cell) = place {
            if self.heap.referent(cell).is_undef() {
                return self.unsupported("a reference to a static property without a value");
            }
            return Ok(cell);
        }
        let value = self.load(place);
        if value.is_ref() {
            return Ok(value);
        }
        let typed = self.typed_slot(place);
        if let Some((ty, declaring, name)) = typed
            && value.is_undef()
            && !self.program.unit.types[ty.index()]
                .mask
                .intersects(TypeMask::NULL)
        {
            let message = format!(
                "Cannot access uninitialized non-nullable property {}::${} by reference",
                self.classes[declaring as usize].display,
                self.text(name)
            );
            return self.throw_error("Error", message);
        }
        let cell = self.heap.reference(value.or_null());
        self.replace(place, cell);
        if let Some((ty, ..)) = typed {
            self.note_reference_type(cell, ty);
        }
        Ok(cell)
    }

    /// The type of the property a place is, with its class and name.
    fn typed_slot(&self, place: Place) -> Option<(TypeId, u32, WordVal)> {
        let Place::Slot(object, slot) = place else {
            return None;
        };
        let class = self.heap.objects.data[object as usize].class;
        let property = &self.classes[class as usize].properties[slot as usize];
        property
            .ty
            .map(|ty| (ty, property.declaring, property.name))
    }

    pub(super) fn register_place(&self, register: Reg) -> Place {
        Place::Register(self.frame().base + u32::from(register.0))
    }

    /// `$this`, still the frame's.
    pub(super) fn this(&mut self) -> Res<WordVal> {
        match self.frame().this_handle {
            NONE => self.throw_error("Error", "Using $this when not in object context".into()),
            handle => Ok(self.object_word(handle)),
        }
    }

    /// The variable `$$name` means in the running function.
    fn named_variable(&mut self, name: WordVal) -> Option<Place> {
        let name = self.interned_name(name);
        let locals = &self.function().source.locals;
        let at = locals
            .iter()
            .position(|local| self.names[local.index()] == name)?;
        Some(self.register_place(Reg(at as u16)))
    }

    /// A global variable, which lives in a register of the file's frame.
    pub(super) fn global_variable(&mut self, name: WordVal) -> Res<Place> {
        let name = self.interned_name(name);
        let locals = &self.program.functions[0].source.locals;
        match locals
            .iter()
            .position(|local| self.names[local.index()] == name)
        {
            Some(at) => Ok(Place::Register(at as u32)),
            None => self.unsupported("a global variable the file itself never mentions"),
        }
    }

    /// Where a path that is written to starts.
    fn base_place(&mut self, base: PathBase) -> Res<Place> {
        match base {
            PathBase::Register(register) => Ok(self.register_place(register)),
            PathBase::This { scratch } => {
                let this = self.this()?;
                let this = self.heap.own(this);
                self.put(scratch.0, this)?;
                Ok(self.register_place(scratch))
            }
            PathBase::StaticProperty { class, name, .. } => {
                let name = self.name_operand(name)?;
                let class = self.class_operand(class)?;
                self.static_place(class, name)
            }
            PathBase::NamedStaticProperty { class, name, .. } => {
                let class = self.resolve_class(class)?;
                self.static_place(class, self.names[name.index()])
            }
            PathBase::Named(name) => {
                let name = self.name_operand(name)?;
                match self.named_variable(name) {
                    Some(place) => Ok(place),
                    None => self.unsupported("a variable variable the function never mentions"),
                }
            }
            PathBase::GlobalNamed { name, .. } => {
                let name = self.name_operand(name)?;
                self.global_variable(name)
            }
            PathBase::Globals => self.unsupported("$GLOBALS"),
        }
    }

    fn static_place(&mut self, class: u32, name: WordVal) -> Res<Place> {
        let property = self.static_property(class, name)?;
        Ok(Place::Cell(self.static_properties[property as usize].cell))
    }

    /// The name a register gives (`$$name`, `Shop::$$name`). It stays in the
    /// register, so a name that has to be made is only taken when it is
    /// short enough to need no owner.
    pub(super) fn name_operand(&mut self, register: Reg) -> Res<WordVal> {
        let value = self.operand(register)?;
        if value.is_string() {
            return Ok(value);
        }
        let name = self.to_string_value(value)?;
        if name.is_rc() {
            self.drop_quietly(name);
            return self.unsupported("a long name made from a number or an object");
        }
        Ok(name)
    }

    /// The class a register names: an object of it, or its name.
    pub(super) fn class_operand(&mut self, register: Reg) -> Res<u32> {
        let value = self.peek(register.0);
        if value.is_object() {
            return Ok(self.heap.object(value).class);
        }
        if value.is_string() {
            return self.class_by_name(value);
        }
        self.throw_error(
            "Error",
            "Class name must be a valid object or a string".into(),
        )
    }

    /// Reads where a path starts. The value stays where it is, or `held`
    /// owns it.
    fn base_value(&mut self, base: PathBase, mode: FetchMode) -> Res<WordVal> {
        if let PathBase::This { .. } = base {
            return self.this();
        }
        let (value, name) = match base {
            PathBase::Register(register) => {
                let name = self.function().source.locals.get(register.index());
                (
                    self.raw(register.0),
                    name.map(|name| self.names[name.index()]),
                )
            }
            PathBase::Named(name) | PathBase::GlobalNamed { name, .. } => {
                let name = self.name_operand(name)?;
                let place = match base {
                    PathBase::Named(_) => self.named_variable(name),
                    _ => Some(self.global_variable(name)?),
                };
                (
                    place.map_or(WordVal::UNDEF, |place| self.load(place)),
                    Some(name),
                )
            }
            _ => {
                let quiet = matches!(mode, FetchMode::Quiet | FetchMode::Isset | FetchMode::Empty);
                if quiet && !self.is_static_in_reach(base)? {
                    return Ok(WordVal::NULL);
                }
                let place = self.base_place(base)?;
                let value = self.load(place);
                if value.is_undef() && !quiet {
                    return self.uninitialized_static(base);
                }
                (value, None)
            }
        };
        if value.is_undef() {
            if matches!(mode, FetchMode::Read | FetchMode::Destructure)
                && let Some(name) = name
            {
                let kind = match base {
                    PathBase::GlobalNamed { .. } => "global variable",
                    _ => "variable",
                };
                let message = format!("Undefined {kind} ${}", self.text(name));
                self.warn(&message)?;
            }
            return Ok(WordVal::NULL);
        }
        Ok(self.heap.deref(value))
    }

    /// Whether `isset(Order::$count)` may look at the property at all.
    fn is_static_in_reach(&mut self, base: PathBase) -> Res<bool> {
        let (class, name) = match base {
            PathBase::StaticProperty { class, name, .. } => {
                (self.class_operand(class)?, self.name_operand(name)?)
            }
            PathBase::NamedStaticProperty { class, name, .. } => {
                (self.resolve_class(class)?, self.names[name.index()])
            }
            _ => return Ok(true),
        };
        let name = self.interned_name(name);
        let found = self.classes[class as usize].statics.get(&name);
        Ok(found.is_some_and(|&index| {
            let property = &self.static_properties[index as usize];
            self.may_access(property.visibility, property.declaring, self.scope())
        }))
    }

    fn uninitialized_static(&mut self, base: PathBase) -> Res<WordVal> {
        let (class, name) = match base {
            PathBase::StaticProperty { class, name, .. } => {
                (self.class_operand(class)?, self.name_operand(name)?)
            }
            PathBase::NamedStaticProperty { class, name, .. } => {
                (self.resolve_class(class)?, self.names[name.index()])
            }
            _ => return Ok(WordVal::NULL),
        };
        let property = self.static_property(class, name)? as usize;
        let declaring = self.static_properties[property].declaring;
        let message = format!(
            "Typed static property {}::${} must not be accessed before initialization",
            self.classes[declaring as usize].display,
            self.text(name)
        );
        self.throw_error("Error", message)
    }

    /// A path read without any effect: what most reads are. `None` leaves it
    /// to [`Self::fetch`]. The value stays where it is.
    #[inline(always)]
    pub(super) fn fetch_plain(&self, path: &Path, mode: FetchMode) -> Option<WordVal> {
        let quiet = matches!(mode, FetchMode::Quiet | FetchMode::Isset | FetchMode::Empty);
        let frame = self.frame();
        let mut value = match path.base {
            PathBase::Register(register) => {
                let value = self
                    .heap
                    .deref(self.stack[(frame.base + u32::from(register.0)) as usize]);
                if value.is_undef() {
                    return quiet.then_some(WordVal::NULL);
                }
                value
            }
            PathBase::This { .. } if frame.this_handle != NONE => {
                self.object_word(frame.this_handle)
            }
            _ => return None,
        };
        for step in &path.steps {
            match *step {
                Step::Property(name) if value.is_object() => {
                    let object = self.heap.object(value);
                    let class = &self.classes[object.class as usize];
                    let slot = *class.slots.get(&self.names[name.index()])? as usize;
                    let property = &class.properties[slot];
                    let scope = self.function_scopes[frame.func_id as usize];
                    if property.visibility != phera_bytecode::Visibility::Public
                        && property.declaring != scope
                        && !(property.visibility == phera_bytecode::Visibility::Protected
                            && scope != NONE
                            && self.is_subclass(scope, property.declaring))
                        || scope != NONE
                            && scope != object.class
                            && scope != property.declaring
                            && !self.classes[scope as usize].slots.is_empty()
                            && self.hides(scope, name)
                    {
                        return None;
                    }
                    value = self.heap.deref(object.slots[slot]);
                    if value.is_undef() {
                        return None;
                    }
                }
                Step::Index(index) if value.is_array() => {
                    let index = self.stack[(frame.base + u32::from(index.0)) as usize];
                    let key = self.plain_key(index)?;
                    let found = self
                        .heap
                        .array_ref(value)
                        .and_then(|array| array.get(key, &self.heap.strings));
                    match found {
                        Some(found) => value = self.heap.deref(found),
                        None => return quiet.then_some(WordVal::NULL),
                    }
                }
                _ if quiet && value.is_null() => return Some(WordVal::NULL),
                _ => return None,
            }
        }
        Some(value)
    }

    /// Whether class `scope` has a private property of this name, which
    /// then is what its code means.
    fn hides(&self, scope: u32, name: NameId) -> bool {
        let class = &self.classes[scope as usize];
        class
            .slots
            .get(&self.names[name.index()])
            .is_some_and(|&slot| {
                let property = &class.properties[slot as usize];
                property.visibility == phera_bytecode::Visibility::Private
                    && property.declaring == scope
            })
    }

    /// The key of a small integer or a string: those that need no conversion.
    #[inline(always)]
    pub(super) fn plain_key(&self, value: WordVal) -> Option<WordKey> {
        if value.is_int48() {
            Some(WordKey::int(value.small_int()))
        } else if value.is_string() {
            Some(self.heap.strings.key(value))
        } else {
            None
        }
    }

    /// The array key any value means, raising what PHP raises. `None` when
    /// it cannot be one. The key borrows the value.
    pub(super) fn key_of(&mut self, value: WordVal) -> Res<Option<WordKey>> {
        let value = self.heap.deref(value);
        if let Some(key) = self.plain_key(value) {
            return Ok(Some(key));
        }
        if let Some(integer) = self.heap.as_int(value) {
            return Ok(Some(WordKey::int(integer)));
        }
        Ok(Some(match value {
            WordVal::UNDEF | WordVal::NULL => {
                self.deprecated(
                    "Using null as an array offset is deprecated, use an empty string instead",
                )?;
                self.heap.strings.key(WordVal::EMPTY_STR)
            }
            WordVal::FALSE => WordKey::int(0),
            WordVal::TRUE => WordKey::int(1),
            _ if value.is_float() => {
                let key = self.with_values(&[value], |values, diagnostics| {
                    phera_value::ArrayKey::from_value_diag(&values[0], diagnostics)
                })?;
                match key {
                    phera_value::ArrayKey::Int(key) => WordKey::int(key),
                    _ => return Ok(None),
                }
            }
            _ if value.is_resource() => {
                let Some(id) = self.heap.resource(value).map(|resource| resource.id) else {
                    return Ok(None);
                };
                self.warn(&format!(
                    "Resource ID#{id} used as offset, casting to integer ({id})"
                ))?;
                WordKey::int(id)
            }
            _ => return Ok(None),
        }))
    }

    /// The key a value is, where what it is converted from is reported by
    /// somebody else or not at all.
    fn key_without_notice(&self, value: WordVal) -> Option<WordKey> {
        let value = self.heap.deref(value);
        match value {
            WordVal::UNDEF | WordVal::NULL => Some(self.heap.strings.key(WordVal::EMPTY_STR)),
            WordVal::FALSE => Some(WordKey::int(0)),
            WordVal::TRUE => Some(WordKey::int(1)),
            _ if value.is_float() => {
                let float = phera_value::Value::Float(value.as_float());
                let mut unreported = phera_value::CollectDiagnostics::default();
                match phera_value::ArrayKey::from_value_diag(&float, &mut unreported) {
                    Ok(phera_value::ArrayKey::Int(key)) => Some(WordKey::int(key)),
                    _ => None,
                }
            }
            _ => self
                .plain_key(value)
                .or_else(|| self.heap.as_int(value).map(WordKey::int)),
        }
    }

    fn illegal_offset<T>(&mut self, value: WordVal, what: &str) -> Res<T> {
        let kind = self.type_name(value);
        let message = match what {
            "isset" => format!("Cannot access offset of type {kind} in isset or empty"),
            "unset" => format!("Cannot unset offset of type {kind} on array"),
            _ => format!("Cannot access offset of type {kind} on array"),
        };
        self.throw_error("TypeError", message)
    }

    /// `dst = <path>`. The caller owns the result.
    pub(super) fn fetch(&mut self, path: &Path, mode: FetchMode) -> Res<WordVal> {
        if let Some(value) = self.fetch_plain(path, mode) {
            return Ok(self.heap.own(value));
        }
        let last = path.steps.len();
        let mut value = self.base_value(path.base, mode)?;
        self.heap.own(value);
        for (at, step) in path.steps.iter().enumerate() {
            // Only the end of `isset($a->b->c)` is tested; what leads there
            // is read quietly.
            let mode = match mode {
                FetchMode::Isset | FetchMode::Empty if at + 1 != last => FetchMode::Quiet,
                mode => mode,
            };
            let next = self.fetch_step(value, *step, mode);
            match next {
                Ok(next) => {
                    let old = std::mem::replace(&mut value, next);
                    if let Err(error) = self.release(old) {
                        self.drop_quietly(value);
                        return Err(error);
                    }
                }
                Err(error) => {
                    self.drop_quietly(value);
                    return Err(error);
                }
            }
        }
        Ok(value)
    }

    fn fetch_step(&mut self, value: WordVal, step: Step, mode: FetchMode) -> Res<WordVal> {
        let name = match step {
            Step::Index(index) => {
                let index = self.peek(index.0);
                return self.fetch_dimension(value, index, mode);
            }
            Step::Append => {
                return self.throw_error("Error", "Cannot use [] for reading".into());
            }
            Step::Property(name) => self.names[name.index()],
            Step::DynamicProperty(register) => {
                let name = self.to_string_value(self.raw(register.0))?;
                let result = self.fetch_property(value, name, mode);
                self.release(name)?;
                return result;
            }
        };
        self.fetch_property(value, name, mode)
    }

    fn fetch_property(&mut self, value: WordVal, name: WordVal, mode: FetchMode) -> Res<WordVal> {
        if value.is_object() {
            return self.read_property(value, name, mode);
        }
        if mode == FetchMode::Read {
            let message = format!(
                "Attempt to read property \"{}\" on {}",
                self.text(name),
                self.type_name(value)
            );
            self.warn(&message)?;
        }
        Ok(WordVal::NULL)
    }

    /// `$value[$index]`.
    pub(super) fn fetch_dimension(
        &mut self,
        value: WordVal,
        index: WordVal,
        mode: FetchMode,
    ) -> Res<WordVal> {
        let quiet = matches!(mode, FetchMode::Quiet | FetchMode::Isset | FetchMode::Empty);
        if value.is_array() {
            let Some(key) = self.key_of(index)? else {
                let what = if quiet { "isset" } else { "read" };
                return self.illegal_offset(index, what);
            };
            let found = self
                .heap
                .array_ref(value)
                .and_then(|array| array.get(key, &self.heap.strings));
            if let Some(found) = found {
                let found = self.heap.deref(found);
                return Ok(self.heap.own(found));
            }
            if !quiet {
                self.undefined_key(key)?;
            }
            return Ok(WordVal::NULL);
        }
        if value.is_object() {
            // `offsetExists` can change the variable `offsetGet` needs.
            self.heap.own(index);
            let element = self.fetch_offset(value, index, mode);
            self.drop_quietly(index);
            return element;
        }
        if value.is_string() && mode != FetchMode::Destructure {
            return self.fetch_character(value, index, quiet);
        }
        if !quiet && !(mode == FetchMode::Destructure && value.is_null()) {
            let message = if mode == FetchMode::Destructure {
                format!("Cannot use {} as array", self.type_name(value))
            } else {
                format!(
                    "Trying to access array offset on {}",
                    self.value_kind(value)
                )
            };
            self.warn(&message)?;
        }
        Ok(WordVal::NULL)
    }

    /// `true`, `false` and `null` by name, others by type.
    pub(super) fn value_kind(&self, value: WordVal) -> String {
        match value {
            WordVal::TRUE => "true".to_owned(),
            WordVal::FALSE => "false".to_owned(),
            value => self.type_name(value),
        }
    }

    pub(super) fn undefined_key(&mut self, key: WordKey) -> Res {
        let message = match key.as_string() {
            Some(name) => format!("Undefined array key \"{}\"", self.text(name)),
            None => format!("Undefined array key {}", key.as_int().unwrap_or_default()),
        };
        self.warn(&message)
    }

    /// `$object[$index]` through `ArrayAccess`.
    fn fetch_offset(&mut self, object: WordVal, index: WordVal, mode: FetchMode) -> Res<WordVal> {
        if matches!(mode, FetchMode::Quiet | FetchMode::Isset | FetchMode::Empty) {
            let exists = self.call_offset(object, "offsetexists", &[index])?;
            let set = self.truthy(exists)?;
            self.release(exists)?;
            if !set || mode == FetchMode::Isset {
                return Ok(if set { WordVal::TRUE } else { WordVal::NULL });
            }
        }
        let element = self.call_offset(object, "offsetget", &[index])?;
        self.referent_of(element)
    }

    /// What a method answered, without the reference a `&method()` makes of
    /// it.
    pub(super) fn referent_of(&mut self, value: WordVal) -> Res<WordVal> {
        if !value.is_ref() {
            return Ok(value);
        }
        let inner = self.heap.own(self.heap.referent(value));
        self.release(value)?;
        Ok(inner)
    }

    fn call_offset(
        &mut self,
        object: WordVal,
        method: &str,
        arguments: &[WordVal],
    ) -> Res<WordVal> {
        let class = self.heap.object(object).class;
        let linked = &self.classes[class as usize];
        if !linked.is(is::ARRAY_ACCESS) {
            let message = format!("Cannot use object of type {} as array", linked.display);
            return self.throw_error("Error", message);
        }
        let name = self.heap.strings.intern(method.as_bytes());
        match self.classes[class as usize].methods.get(&name).copied() {
            Some(method) => {
                // The method can change the variables these come from.
                let held: SmallVec<[WordVal; 3]> =
                    arguments.iter().copied().chain([object]).collect();
                for &value in &held {
                    self.heap.own(value);
                }
                let result = self.call_magic(method, object, arguments);
                for value in held {
                    self.drop_quietly(value);
                }
                result
            }
            None => self.unsupported("this ArrayAccess class"),
        }
    }

    /// `$text[$index]`.
    fn fetch_character(&mut self, text: WordVal, index: WordVal, quiet: bool) -> Res<WordVal> {
        let Some(position) = self.string_offset(index, quiet)? else {
            return Ok(WordVal::NULL);
        };
        let bytes = self.heap.strings.bytes(text);
        let at = if position < 0 {
            position + bytes.len() as i64
        } else {
            position
        };
        let found = usize::try_from(at)
            .ok()
            .and_then(|at| bytes.get(at).copied());
        match found {
            Some(byte) => Ok(WordVal::inline_str(&[byte]).unwrap_or(WordVal::EMPTY_STR)),
            None if quiet => Ok(WordVal::NULL),
            None => {
                let message = format!("Uninitialized string offset {position}");
                self.warn(&message)?;
                Ok(WordVal::EMPTY_STR)
            }
        }
    }

    fn string_offset(&mut self, index: WordVal, quiet: bool) -> Res<Option<i64>> {
        let index = self.heap.deref(index);
        if let Some(position) = self.heap.as_int(index) {
            return Ok(Some(position));
        }
        if index.is_string() {
            // `"010"` and `" 1"` are integers here, though not as array keys.
            let number = phera_value::parse_numeric(&self.heap.strings.bytes(index));
            if let Some(phera_value::NumVal::Int(position)) = number.value
                && (number.exact || !quiet)
            {
                if !number.exact {
                    let message = format!("Illegal string offset \"{}\"", self.text(index));
                    self.warn(&message)?;
                }
                return Ok(Some(position));
            }
            if quiet {
                return Ok(None);
            }
            let message = format!(
                "Cannot access offset of type {} on string",
                self.type_name(index)
            );
            return self.throw_error("TypeError", message);
        }
        if index.is_bool() || index.is_null() || index.is_float() {
            if quiet && index.is_null() {
                return Ok(None);
            }
            if !quiet {
                self.warn("String offset cast occurred")?;
            }
            let position = self.cast(phera_bytecode::CastKind::Int, index)?;
            return Ok(self.heap.as_int(position));
        }
        if quiet {
            return Ok(None);
        }
        let message = format!(
            "Cannot access offset of type {} on string",
            self.type_name(index)
        );
        self.throw_error("TypeError", message)
    }

    /// Walks every step of a path but the last `skip`, for writing. An
    /// `update`, such as `$a[1][2] += 3`, reads too: what is missing on the
    /// way gets a warning.
    fn walk(
        &mut self,
        path: &Path,
        skip: usize,
        update: bool,
        held: &mut Vec<WordVal>,
    ) -> Res<Place> {
        let mut place = self.base_place(path.base)?;
        for (at, step) in path.steps[..path.steps.len() - skip].iter().enumerate() {
            let problem = match path.steps.get(at + 1) {
                Some(Step::Index(_) | Step::Append) => "Cannot use string offset as an array",
                Some(_) => "Cannot use string offset as an object",
                None => "Cannot create references to/from string offsets",
            };
            self.refuse_character(place, *step, problem)?;
            place = self.step_into(place, *step, update, held)?;
        }
        Ok(place)
    }

    /// `$text[0]` is a byte, not a place: only `$text[0] = 'x'` writes one.
    fn refuse_character(&mut self, place: Place, step: Step, problem: &str) -> Res {
        let container = self.heap.deref(self.load(place));
        if container.is_string() && matches!(step, Step::Index(_)) {
            return self.throw_error("Error", problem.into());
        }
        Ok(())
    }

    /// The place one step inside another. `update` warns about a missing
    /// element, as `$a['x'] .= 'y'` does.
    fn step_into(
        &mut self,
        place: Place,
        step: Step,
        update: bool,
        held: &mut Vec<WordVal>,
    ) -> Res<Place> {
        let inner = self.load(place);
        let (place, value) = if inner.is_ref() {
            (Place::Cell(inner), self.heap.referent(inner))
        } else {
            (place, inner)
        };
        let index = match step {
            Step::Index(index) => Some(self.peek(index.0)),
            Step::Append => None,
            Step::Property(_) | Step::DynamicProperty(_) => {
                return self.step_into_property(value, step, held);
            }
        };
        if value.is_object() {
            let index = index.unwrap_or(WordVal::NULL);
            let element = self.call_offset(value, "offsetget", &[index])?;
            if element.is_ref() {
                // `&offsetGet()` answers the element itself.
                held.push(element);
                return Ok(Place::Cell(element));
            }
            if !element.is_object() {
                let class = self.type_name(value);
                let message =
                    format!("Indirect modification of overloaded element of {class} has no effect");
                self.diagnose(Severity::Notice, &message)?;
            }
            let cell = self.heap.reference(element.or_null());
            held.push(cell);
            return Ok(Place::Cell(cell));
        }
        let array = self.writable_array(place, value)?;
        let Some(index) = index else {
            let Some(at) = self.heap.arrays.data[array as usize].append(WordVal::NULL) else {
                return self.throw_error(
                    "Error",
                    "Cannot add element to the array as the next element is already occupied"
                        .into(),
                );
            };
            return Ok(Place::Element(array, at as u32));
        };
        let plain = self.plain_key(index);
        if plain.is_none() {
            // Converting the key can run an error handler, which can let go
            // of the array.
            held.push(self.heap.own(self.load(place)));
        }
        let key = match plain {
            Some(key) => key,
            None => match self.key_of(index)? {
                Some(key) => key,
                None => return self.illegal_offset(index, "write"),
            },
        };
        let found = self.heap.arrays.data[array as usize].find(key, &self.heap.strings);
        let at = match found {
            Some(at) => at,
            None => {
                if update {
                    self.undefined_key(key)?;
                }
                self.insert(array, key, WordVal::NULL)
            }
        };
        Ok(Place::Element(array, at as u32))
    }

    /// Adds an element under a key borrowed from a register.
    fn insert(&mut self, array: u32, key: WordKey, value: WordVal) -> usize {
        if let Some(key) = key.owned() {
            self.heap.own(key);
        }
        self.heap.arrays.data[array as usize].insert_new(key, value)
    }

    fn step_into_property(
        &mut self,
        value: WordVal,
        step: Step,
        held: &mut Vec<WordVal>,
    ) -> Res<Place> {
        let name = self.step_name(step, held)?;
        if !value.is_object() {
            let message = format!(
                "Attempt to modify property \"{}\" on {}",
                self.text(name),
                self.type_name(value)
            );
            return self.throw_error("Error", message);
        }
        self.property_place(value, name, held)
    }

    /// The name of a property step; `held` owns a computed one.
    fn step_name(&mut self, step: Step, held: &mut Vec<WordVal>) -> Res<WordVal> {
        match step {
            Step::Property(name) => Ok(self.names[name.index()]),
            Step::DynamicProperty(register) => {
                let name = self.to_string_value(self.raw(register.0))?;
                held.push(name);
                Ok(name)
            }
            Step::Index(_) | Step::Append => Ok(WordVal::EMPTY_STR),
        }
    }

    /// The array in a place, as one only the place holds. Null and unset
    /// become an array.
    fn writable_array(&mut self, place: Place, value: WordVal) -> Res<u32> {
        if value.is_array() {
            let own = self.heap.separate(value);
            if own != value {
                // `separate` gave up the count the place had.
                self.replace(place, own);
            }
            return Ok(own.handle());
        }
        if value.is_unset() || value == WordVal::FALSE {
            if let Place::Cell(cell) = place {
                self.check_array_in_reference(cell)?;
            }
            if let Some((ty, declaring, name)) = self.typed_slot(place)
                && !self.takes_array(ty)
            {
                let message = format!(
                    "Cannot auto-initialize an array inside property {}::${} of type {}",
                    self.classes[declaring as usize].display,
                    self.text(name),
                    self.type_display(ty, declaring)
                );
                return self.throw_error("TypeError", message);
            }
            if value == WordVal::FALSE {
                self.deprecated("Automatic conversion of false to array is deprecated")?;
            }
            let array = self.heap.separate(WordVal::EMPTY_ARR);
            let old = self.replace(place, array);
            self.release(old)?;
            return Ok(array.handle());
        }
        let message = if value.is_string() {
            "[] operator not supported for strings"
        } else {
            "Cannot use a scalar value as an array"
        };
        self.throw_error("Error", message.into())
    }

    /// Runs a write on a path and releases what it needed on the way.
    fn with_held<T>(
        &mut self,
        write: impl FnOnce(&mut Self, &mut Vec<WordVal>) -> Res<T>,
    ) -> Res<T> {
        let mut held = Vec::new();
        let result = write(self, &mut held);
        for value in held {
            self.drop_quietly(value);
        }
        result
    }

    /// `<path> = $value`. The value changes owner.
    pub(super) fn assign_path(&mut self, path: &Path, value: WordVal) -> Res {
        let result = self.with_held(|vm, held| vm.assign_steps(path, value, held));
        result.and_then(|()| self.check_deferred())
    }

    fn assign_steps(&mut self, path: &Path, value: WordVal, held: &mut Vec<WordVal>) -> Res {
        let Some(&last) = path.steps.last() else {
            let place = self.base_place(path.base);
            let place = self.or_drop(place, value)?;
            return self.assign_base(path.base, place, value);
        };
        let place = self.walk(path, 1, false, held);
        let place = self.or_drop(place, value)?;
        self.assign_last(place, last, value, held)
    }

    /// `$place[$index] = $value` and `$place->name = $value` for a container
    /// that is already found. The value changes owner.
    pub(super) fn assign_into(&mut self, place: Place, last: Step, value: WordVal) -> Res {
        self.with_held(|vm, held| vm.assign_last(place, last, value, held))
    }

    fn assign_last(
        &mut self,
        place: Place,
        last: Step,
        value: WordVal,
        held: &mut Vec<WordVal>,
    ) -> Res {
        let container = self.heap.deref(self.load(place));
        if let Step::Property(_) | Step::DynamicProperty(_) = last {
            let name = self.step_name(last, held);
            let name = self.or_drop(name, value)?;
            if !container.is_object() {
                self.drop_quietly(value);
                let message = format!(
                    "Attempt to assign property \"{}\" on {}",
                    self.text(name),
                    self.type_name(container)
                );
                return self.throw_error("Error", message);
            }
            return self.assign_property(container, name, value);
        }
        if container.is_object() {
            let index = match last {
                Step::Index(index) => self.peek(index.0),
                _ => WordVal::NULL,
            };
            let result = self.call_offset(container, "offsetset", &[index, value]);
            self.drop_quietly(value);
            let result = result?;
            return self.release(result);
        }
        if container.is_string()
            && container != WordVal::EMPTY_STR
            && let Step::Index(index) = last
        {
            let index = self.peek(index.0);
            return self.assign_character(place, container, index, value);
        }
        let place = self.step_into(place, last, false, held);
        let place = self.or_drop(place, value)?;
        self.store(place, value)
    }

    /// Assigning to a path without steps: a static property has a type.
    fn assign_base(&mut self, base: PathBase, place: Place, value: WordVal) -> Res {
        let mut value = value;
        let property = self.static_of(base);
        if let Some(property) = self.or_drop(property, value)? {
            let property = &self.static_properties[property as usize];
            let (declaring, ty) = (property.declaring, property.ty);
            let name = self.static_name(base)?;
            if let Some(ty) = ty {
                value = self.coerce_member(value, ty, declaring, name)?;
                self.keep_converted(value);
            }
        }
        self.store(place, value)
    }

    /// The name a path to a static property starts with.
    fn static_name(&mut self, base: PathBase) -> Res<WordVal> {
        match base {
            PathBase::NamedStaticProperty { name, .. } => Ok(self.names[name.index()]),
            PathBase::StaticProperty { name, .. } => self.name_operand(name),
            _ => Ok(WordVal::EMPTY_STR),
        }
    }

    fn refuse_static_unset(&mut self, class: u32, name: WordVal) -> Res {
        let message = format!(
            "Attempt to unset static property {}::${}",
            self.class_name(class),
            self.text(name)
        );
        self.throw_error("Error", message)
    }

    fn static_of(&mut self, base: PathBase) -> Res<Option<u32>> {
        match base {
            PathBase::StaticProperty { class, name, .. } => {
                let name = self.name_operand(name)?;
                let class = self.class_operand(class)?;
                self.static_property(class, name).map(Some)
            }
            PathBase::NamedStaticProperty { class, name, .. } => {
                let class = self.resolve_class(class)?;
                self.static_property(class, self.names[name.index()])
                    .map(Some)
            }
            _ => Ok(None),
        }
    }

    /// `$text[3] = 'x'`.
    fn assign_character(
        &mut self,
        place: Place,
        text: WordVal,
        index: WordVal,
        value: WordVal,
    ) -> Res {
        let replacement = self.to_string_value(value);
        self.drop_quietly(value);
        let replacement = replacement?;
        let bytes = self.heap.strings.bytes(replacement).to_vec();
        self.drop_quietly(replacement);
        let Some(position) = self.string_offset(index, false)? else {
            return Ok(());
        };
        let Some(&first) = bytes.first() else {
            return self.throw_error(
                "Error",
                "Cannot assign an empty string to a string offset".into(),
            );
        };
        if bytes.len() > 1 {
            self.warn("Only the first byte will be assigned to the string offset")?;
        }
        let mut target = self.heap.strings.bytes(text).to_vec();
        let at = if position < 0 {
            position + target.len() as i64
        } else {
            position
        };
        let Ok(at) = usize::try_from(at) else {
            let message = format!("Illegal string offset {position}");
            return self.warn(&message);
        };
        if at >= target.len() {
            target.resize(at + 1, b' ');
        }
        target[at] = first;
        let changed = self.heap.strings.create(&target);
        self.store(place, changed)
    }

    /// `<path> op= $operand`: the new value, which the caller owns too.
    /// `$object[1]++` (a `step`, up or down) changes what `offsetGet` answers and never
    /// calls `offsetSet`, as `$object[1] += 1` does.
    pub(super) fn update_path(
        &mut self,
        path: &Path,
        step: Option<bool>,
        change: impl FnOnce(&mut Self, WordVal) -> Res<WordVal>,
    ) -> Res<WordVal> {
        self.with_held(|vm, held| {
            let Some(&last) = path.steps.last() else {
                let place = vm.base_place(path.base)?;
                let current = vm.heap.deref(vm.load(place));
                if current.is_undef() && vm.static_of(path.base)?.is_some() {
                    return vm.uninitialized_static(path.base);
                }
                let current = vm.heap.own(current);
                let changed = change(vm, current);
                vm.drop_quietly(current);
                let changed = changed?;
                if let Some(up) = step
                    && changed.is_float()
                    && vm.heap.as_int(current).is_some()
                    && let Some(property) = vm.static_of(path.base)?
                {
                    let property = &vm.static_properties[property as usize];
                    vm.check_typed_step(property.ty, property.declaring, property.name, up)?;
                }
                vm.heap.own(changed);
                let stored = vm.assign_base(path.base, place, changed);
                vm.or_drop(stored, changed)?;
                return Ok(changed);
            };
            let place = vm.walk(path, 1, true, held)?;
            let container = vm.heap.deref(vm.load(place));
            if container.is_object() {
                // What runs below can let go of the last other reference.
                held.push(vm.heap.own(container));
            }
            let is_property = matches!(last, Step::Property(_) | Step::DynamicProperty(_));
            if is_property {
                let name = vm.step_name(last, held)?;
                if !container.is_object() {
                    let message = format!(
                        "Attempt to assign property \"{}\" on {}",
                        vm.text(name),
                        vm.type_name(container)
                    );
                    return vm.throw_error("Error", message);
                }
                let current = vm.read_property(container, name, FetchMode::Read)?;
                let changed = change(vm, current);
                vm.drop_quietly(current);
                let changed = changed?;
                if let Some(up) = step
                    && changed.is_float()
                    && vm.heap.as_int(current).is_some()
                {
                    vm.check_property_step(container, name, up)?;
                }
                vm.heap.own(changed);
                let stored = vm.assign_property(container, name, changed);
                vm.or_drop(stored, changed)?;
                return Ok(changed);
            }
            if container.is_object() && step.is_none() {
                let index = match last {
                    Step::Index(index) => vm.peek(index.0),
                    _ => WordVal::NULL,
                };
                let current = vm.fetch_offset(container, index, FetchMode::Read)?;
                let changed = change(vm, current);
                vm.drop_quietly(current);
                let changed = changed?;
                let stored = vm.call_offset(container, "offsetset", &[index, changed]);
                let stored = vm.or_drop(stored, changed)?;
                vm.release(stored)?;
                return Ok(changed);
            }
            let problem = match step {
                Some(_) => "Cannot increment/decrement string offsets",
                None => "Cannot use assign-op operators with string offsets",
            };
            vm.refuse_character(place, last, problem)?;
            let place = vm.step_into(place, last, true, held)?;
            let current = vm.heap.deref(vm.load(place));
            let current = vm.heap.own(current);
            let changed = change(vm, current);
            vm.drop_quietly(current);
            let changed = changed?;
            if let Some(up) = step
                && changed.is_float()
                && vm.heap.as_int(current).is_some()
                && vm.load(place).is_ref()
            {
                vm.check_reference_step(vm.load(place), up)?;
            }
            vm.heap.own(changed);
            let stored = vm.store(place, changed);
            vm.or_drop(stored, changed)?;
            Ok(changed)
        })
    }

    pub(super) fn assign_op_path(
        &mut self,
        path: &Path,
        op: BinaryOp,
        operand: WordVal,
    ) -> Res<WordVal> {
        self.update_path(path, None, |vm, current| vm.binary(op, current, operand))
    }

    /// `<path>++`: what the expression is worth.
    pub(super) fn step_path(&mut self, path: &Path, mode: IncDec) -> Res<WordVal> {
        let up = matches!(mode, IncDec::PreIncrement | IncDec::PostIncrement);
        let mut before = WordVal::UNDEF;
        let after = self.update_path(path, Some(up), |vm, current| {
            before = vm.heap.own(current.or_null());
            vm.step(current, up)
        });
        let after = match after {
            Ok(after) => after,
            Err(error) => {
                self.drop_quietly(before);
                return Err(error);
            }
        };
        let (answer, other) = match mode {
            IncDec::PreIncrement | IncDec::PreDecrement => (after, before),
            IncDec::PostIncrement | IncDec::PostDecrement => (before, after),
        };
        self.drop_quietly(other);
        Ok(answer)
    }

    /// `&<path>`: the cell, which the caller owns too.
    pub(super) fn reference_path(&mut self, path: &Path) -> Res<WordVal> {
        self.with_held(|vm, held| {
            let place = vm.walk(path, 0, false, held)?;
            let cell = vm.bind_cell(place)?;
            Ok(vm.heap.own(cell))
        })
    }

    /// `<path> = &$cell`. The cell changes owner.
    pub(super) fn bind_path(&mut self, path: &Path, cell: WordVal) -> Res {
        debug_assert!(cell.is_ref());
        let old = self.with_held(|vm, held| {
            if path.steps.is_empty()
                && let Some(property) = vm.static_of(path.base)?
            {
                let static_ = &vm.static_properties[property as usize];
                if let Some(ty) = static_.ty {
                    vm.bind_typed(cell, ty, static_.declaring, static_.name)?;
                }
                let static_ = &mut vm.static_properties[property as usize];
                return Ok(std::mem::replace(&mut static_.cell, cell));
            }
            if let Some(Step::Index(_) | Step::Append) = path.steps.last() {
                let container = vm.walk(path, 1, false, held)?;
                let last = path.steps[path.steps.len() - 1];
                if vm.heap.deref(vm.load(container)).is_object() {
                    // PHP asks `offsetGet` for the place before it gives up.
                    vm.step_into(container, last, false, held)?;
                    let message = "Cannot assign by reference to an array dimension of an object";
                    return vm.throw_error("Error", message.into());
                }
                let problem = "Cannot create references to/from string offsets";
                vm.refuse_character(container, last, problem)?;
                let place = vm.step_into(container, last, false, held)?;
                return Ok(vm.replace(place, cell));
            }
            let place = vm.walk(path, 0, false, held)?;
            if !path.steps.is_empty()
                && let Place::Cell(answer) = place
                && held.contains(&answer)
            {
                // What `__get` answered is no property.
                let message = "Cannot assign by reference to overloaded object";
                return vm.throw_error("Error", message.into());
            }
            if let Some((ty, declaring, name)) = vm.typed_slot(place) {
                vm.bind_typed(cell, ty, declaring, name)?;
            }
            Ok(vm.replace(place, cell))
        });
        match old {
            Ok(old) => self.release(old),
            Err(error) => {
                self.drop_quietly(cell);
                Err(error)
            }
        }
    }

    /// `unset(<path>)`.
    pub(super) fn unset_path(&mut self, path: &Path) -> Res {
        let Some((&last, before)) = path.steps.split_last() else {
            if let PathBase::StaticProperty { class, .. } = path.base {
                let name = self.static_name(path.base)?;
                let class = self.class_operand(class)?;
                return self.refuse_static_unset(class, name);
            }
            if let PathBase::NamedStaticProperty { class, .. } = path.base {
                let name = self.static_name(path.base)?;
                let class = self.resolve_class(class)?;
                return self.refuse_static_unset(class, name);
            }
            let place = self.base_place(path.base)?;
            let old = self.replace(place, WordVal::UNDEF);
            return self.release(old);
        };
        // Nothing is made on the way: what is missing is unset already.
        let mut held = Vec::new();
        let mut place = self.base_place(path.base)?;
        let result = (|| {
            for step in before {
                let value = self.heap.deref(self.load(place));
                if let Step::Index(index) = *step
                    && value.is_array()
                {
                    let index = self.peek(index.0);
                    let key = self.key_without_notice(index);
                    let array = self.heap.array_ref(value);
                    let found = key
                        .zip(array)
                        .is_some_and(|(key, array)| array.find(key, &self.heap.strings).is_some());
                    if !found {
                        // For what converting the key has to report.
                        self.key_of(index)?;
                        return Ok(());
                    }
                } else if value.is_unset() {
                    return Ok(());
                }
                self.refuse_character(place, *step, "Cannot unset string offsets")?;
                place = self.step_into(place, *step, false, &mut held)?;
            }
            self.unset_step(place, last, &mut held)
        })();
        for value in held {
            self.drop_quietly(value);
        }
        result
    }

    fn unset_step(&mut self, place: Place, step: Step, held: &mut Vec<WordVal>) -> Res {
        let inner = self.load(place);
        let place = if inner.is_ref() {
            Place::Cell(inner)
        } else {
            place
        };
        let value = self.heap.deref(inner);
        match step {
            Step::Property(_) | Step::DynamicProperty(_) => {
                let name = self.step_name(step, held)?;
                if value.is_object() {
                    return self.unset_property(value, name);
                }
                Ok(())
            }
            Step::Append => self.throw_error("Error", "Cannot use [] for unsetting".into()),
            Step::Index(index) => {
                let index = self.peek(index.0);
                if value.is_object() {
                    let result = self.call_offset(value, "offsetunset", &[index])?;
                    return self.release(result);
                }
                if value.is_string() {
                    return self.throw_error("Error", "Cannot unset string offsets".into());
                }
                if !value.is_array() {
                    if value == WordVal::FALSE {
                        return self
                            .deprecated("Automatic conversion of false to array is deprecated");
                    }
                    if !value.is_unset() {
                        return self.throw_error(
                            "Error",
                            "Cannot unset offset in a non-array variable".into(),
                        );
                    }
                    return Ok(());
                }
                // `unset($array[null])` is the one use of null as a key that
                // is not deprecated.
                let key = if index.is_unset() {
                    self.key_without_notice(index)
                } else {
                    self.key_of(index)?
                };
                let Some(key) = key else {
                    return self.illegal_offset(index, "unset");
                };
                let present = self
                    .heap
                    .array_ref(value)
                    .is_some_and(|array| array.find(key, &self.heap.strings).is_some());
                if !present {
                    return Ok(());
                }
                let array = self.writable_array(place, value)? as usize;
                let Some(at) = self.heap.arrays.data[array].find(key, &self.heap.strings) else {
                    return Ok(());
                };
                let (key, old) = self.heap.arrays.data[array].remove_at(at);
                if let Some(key) = key.owned() {
                    self.drop_quietly(key);
                }
                self.release(old)
            }
        }
    }

    /// `$array[$key] = $value` on an array literal being built in a
    /// register. The value changes owner.
    pub(super) fn array_set(&mut self, register: Reg, key: WordVal, value: WordVal) -> Res {
        let found = self.key_of(key);
        let Some(found) = self.or_drop(found, value)? else {
            self.drop_quietly(value);
            return self.illegal_offset(key, "write");
        };
        let place = self.register_place(register);
        let array = self.writable_array(place, self.load(place));
        let array = self.or_drop(array, value)?;
        match self.heap.arrays.data[array as usize].find(found, &self.heap.strings) {
            Some(at) => {
                let old = self.replace(Place::Element(array, at as u32), value);
                self.release(old)
            }
            None => {
                self.insert(array, found, value);
                self.heap.arrays.data[array as usize].has_refs |= value.is_ref();
                Ok(())
            }
        }
    }

    /// `$array[] = $value`, likewise.
    pub(super) fn array_push(&mut self, register: Reg, value: WordVal) -> Res {
        let place = self.register_place(register);
        let array = self.writable_array(place, self.load(place));
        let array = self.or_drop(array, value)?;
        let target = &mut self.heap.arrays.data[array as usize];
        target.has_refs |= value.is_ref();
        if target.append(value).is_none() {
            self.drop_quietly(value);
            return self.throw_error(
                "Error",
                "Cannot add element to the array as the next element is already occupied".into(),
            );
        }
        Ok(())
    }

    /// `[...$source]`.
    pub(super) fn array_spread(&mut self, register: Reg, source: WordVal) -> Res {
        let mut result = Ok(());
        for (key, value) in self.collect(source, Gather::ForArray)? {
            if result.is_err() {
                self.drop_quietly(key);
                self.drop_quietly(value);
                continue;
            }
            result = if key.is_string() {
                self.array_set(register, key, value)
            } else {
                self.array_push(register, value)
            };
            self.drop_quietly(key);
        }
        result
    }

    /// The keys and values an array or `Traversable` gives. The caller owns
    /// both.
    pub(super) fn collect(
        &mut self,
        source: WordVal,
        gather: Gather,
    ) -> Res<Vec<(WordVal, WordVal)>> {
        if source.is_array() {
            let array = self.heap.array_ref(source);
            let elements: Vec<_> = array.into_iter().flat_map(WordArray::iter).collect();
            return Ok(elements
                .into_iter()
                .map(|(key, value)| {
                    let value = self.heap.deref(value);
                    (self.key_value(key), self.heap.own(value))
                })
                .collect());
        }
        let traversable = source.is_object() && {
            let class = &self.classes[self.heap.object(source).class as usize];
            class.is(is::ITERATOR) || class.is(is::AGGREGATE)
        };
        if !traversable {
            return self.refuse_to_unpack(source);
        }
        let iterator = self.iterator_of(source)?;
        let mut elements = Vec::new();
        let result = self.drain_iterator(iterator, gather, &mut elements);
        self.drop_quietly(iterator);
        if let Err(error) = result {
            for (key, value) in elements {
                self.drop_quietly(key);
                self.drop_quietly(value);
            }
            return Err(error);
        }
        Ok(elements)
    }

    /// The error of `[...$source]` and `f(...$source)`.
    pub(super) fn refuse_to_unpack<T>(&mut self, source: WordVal) -> Res<T> {
        let message = format!(
            "Only arrays and Traversables can be unpacked, {} given",
            self.type_name(source)
        );
        self.throw_error("TypeError", message)
    }

    fn drain_iterator(
        &mut self,
        iterator: WordVal,
        gather: Gather,
        out: &mut Vec<(WordVal, WordVal)>,
    ) -> Res {
        let result = self.call_iterator(iterator, "rewind")?;
        self.release(result)?;
        loop {
            let valid = self.call_iterator(iterator, "valid")?;
            let more = self.truthy(valid)?;
            self.release(valid)?;
            if !more {
                return Ok(());
            }
            out.push((WordVal::NULL, WordVal::NULL));
            let at = out.len() - 1;
            if gather != Gather::Count {
                out[at].1 = self.call_iterator(iterator, "current")?;
            }
            if !matches!(gather, Gather::Count | Gather::Values) {
                let key = self.call_iterator(iterator, "key")?;
                out[at].0 = key;
                let purpose = match gather {
                    Gather::ForArguments => Some("argument"),
                    Gather::ForArray => Some("array"),
                    _ => None,
                };
                if let Some(purpose) = purpose
                    && !key.is_string()
                    && self.heap.as_int(key).is_none()
                {
                    let message =
                        format!("Keys must be of type int|string during {purpose} unpacking");
                    return self.throw_error("Error", message);
                }
                let after_named = gather == Gather::ForArguments
                    && !key.is_string()
                    && out.iter().any(|(key, _)| key.is_string());
                if after_named {
                    return self.positional_after_named();
                }
            }
            let result = self.call_iterator(iterator, "next")?;
            self.release(result)?;
        }
    }

    /// An array of owned keys and values, later keys replacing earlier ones.
    pub(super) fn array_of_pairs(&mut self, pairs: Vec<(WordVal, WordVal)>) -> Res<WordVal> {
        let mut array = WordArray::with_capacity(pairs.len());
        let mut failed = None;
        for (key, value) in pairs {
            if key.is_null() && failed.is_none() {
                // Its notice comes between the steps of the iterator.
                failed = self.unsupported::<()>("a null key from an iterator").err();
            }
            let found = match failed {
                None => self.key_of(key),
                Some(error) => Err(error),
            };
            let found = match found {
                Ok(Some(found)) => found,
                refused => {
                    if refused.is_ok() {
                        let _ = self.illegal_offset::<()>(key, "write");
                    }
                    failed = Some(refused.err().unwrap_or(super::Unwind::Throw));
                    self.drop_quietly(key);
                    self.drop_quietly(value);
                    continue;
                }
            };
            match array.find(found, &self.heap.strings) {
                Some(at) => {
                    let old = std::mem::replace(array.at_mut(at), value);
                    self.drop_quietly(old);
                    self.drop_quietly(key);
                }
                None => {
                    array.insert_new(found, value);
                    if found.owned().is_none() {
                        self.drop_quietly(key);
                    }
                }
            }
        }
        let array = self.heap.array(array);
        match failed {
            None => Ok(array),
            Some(error) => {
                self.drop_quietly(array);
                Err(error)
            }
        }
    }
}
