//! `__get` and `clone` entered from the interpreter loop, without the VM.
//!
//! ```php
//! class Model {
//!     protected array $attributes = [];
//!     public function __get($key) { return $this->attributes[$key] ?? null; }
//! }
//! echo $chirp->user;      // FetchProp: `user` is not declared, so `__get('user')`
//!
//! final class Date extends DateTimeImmutable {
//!     public ?int $id = null;
//!     public function __clone(): void { $this->id = spl_object_id($this); }
//! }
//! $copy = clone $date;    // Clone: copy the object, then run `__clone`
//! ```
//!
//! Both used to leave the loop for the VM's general handlers, which reach
//! the method through an awaited call. Here the loop pushes the method's
//! frame itself and goes on running it:
//!
//! - A property site ([`PropSite`]) that found no property the reading scope
//!   may read, on a class with a plain PHP `__get`, holds that `__get`
//!   ([`PropSite::PROP_MAGIC`]). A read at the site then enters
//!   `__get($name)` with the recursion guard PHP keeps per object and name
//!   (`magic_properties::PropertyGuard`); the frame's side-table entry says
//!   so (`FrameExtras::magic_guards`), and whichever way the frame ends (the
//!   loop's return, the VM's return, an exception) pops the guard.
//! - `clone` of an object whose copy needs no PHP code but its plain public
//!   `__clone` copies the properties and the native state here, then enters
//!   `__clone` with the copy as `$this`; the frame's side-table entry
//!   (`FrameExtras::returns_this`) makes its result the copy, which is what
//!   `clone` evaluates to.
//!
//! Anything else (a guard already set, a dynamic property of that name, a
//! lazy object, `clone` with properties, a native copy that may run PHP, a
//! destructor, references among the properties) stays with the VM, which
//! does the same thing the general way.

use std::rc::Rc;

use phera_bytecode::{ClassKind, FetchMode, NameId, PathId, Reg, Step as PathStep, Visibility};
use phera_extension_api::NativeClone;
use phera_value::{ArrayKey, Object, Value};

use crate::calls::execution_loop::{Machine, Position, Step};
use crate::calls::frame::Frame;
use crate::calls::frame_extras::IssetEntry;
use crate::calls::prepared_call::CallKind;
use crate::classes::class::ClassOrigin;
use crate::classes::offsets::plain_engine_method;
use crate::classes::property_facts::PropertyFacts;
use crate::classes::{Class, ClassTable, Method, MethodBody};
use crate::closures::ClosureState;
use crate::code_table::{CodeTable, FunctionIndex, FunctionShape};
use crate::magic_properties::{PropertyGuard, PropertyHook};
use crate::unit_caches::{PropSite, SiteRecord};

/// The `__get` of `class` when the loop may enter it for a property read:
/// a public PHP method, not a generator, with one parameter taken by value
/// that accepts a string, which returns by value. Anything else is called
/// by the VM.
pub(crate) fn plain_magic_get(code: &CodeTable, class: &Class) -> Option<FunctionIndex> {
    plain_property_method(code, class.magic.as_deref()?.get.as_ref()?)
}

/// The `__isset` of `class` when the loop may enter it for `isset()`,
/// `empty()` or `??` of a property: a method as [`plain_magic_get`] takes.
fn plain_magic_isset(code: &CodeTable, class: &Class) -> Option<FunctionIndex> {
    plain_property_method(code, class.magic.as_deref()?.isset.as_ref()?)
}

/// The `__set` or `__unset` of `class` when the loop may enter it: a public
/// PHP method, not a generator, that takes the name (and for `__set` the
/// value, whose type is still to be checked) by value.
fn plain_magic_write(code: &CodeTable, class: &Class, hook: PropertyHook) -> Option<FunctionIndex> {
    let magic = class.magic.as_deref()?;
    let function = match hook {
        PropertyHook::Set => plain_engine_method(code, magic.set.as_ref()?, 2)?,
        PropertyHook::Unset => plain_engine_method(code, magic.unset.as_ref()?, 1)?,
        PropertyHook::Get | PropertyHook::Isset => return None,
    };
    let takes_name = !code.facts(function).is_typed(0)
        || code
            .parameter_masks(function)
            .first()
            .is_some_and(|mask| mask.intersects(phera_bytecode::TypeMask::STRING));
    takes_name.then_some(function)
}

/// A magic property method (`__get`, `__isset`) the loop may enter with
/// the name as its one argument.
fn plain_property_method(code: &CodeTable, method: &Method) -> Option<FunctionIndex> {
    if method.visibility != Visibility::Public {
        return None;
    }
    let MethodBody::User(function) = method.body else {
        return None;
    };
    let body = code.function(function);
    if body.returns_reference || body.is_generator {
        return None;
    }
    let facts = code.facts(function);
    if facts.shape != FunctionShape::Plain || facts.parameters != 1 || !facts.takes_values_only() {
        return None;
    }
    if facts.is_typed(0)
        && !code
            .parameter_masks(function)
            .first()
            .is_some_and(|mask| mask.intersects(phera_bytecode::TypeMask::STRING))
    {
        return None;
    }
    Some(function)
}

/// The `__clone` of `class` when the loop may enter it: a public PHP
/// method without parameters that is no generator, on a class without
/// readonly properties
/// (which `__clone` may set once, through the VM's clone scope).
/// `Some(None)` when the class has no `__clone`; `None` when the VM must
/// clone.
fn plain_magic_clone(code: &CodeTable, class: &Class) -> Option<Option<FunctionIndex>> {
    let Some(method) = class
        .magic
        .as_deref()
        .and_then(|magic| magic.clone.as_ref())
    else {
        return Some(None);
    };
    if method.visibility != Visibility::Public
        || class.property_facts().has(PropertyFacts::READONLY)
    {
        return None;
    }
    let MethodBody::User(function) = method.body else {
        return None;
    };
    let facts = code.facts(function);
    if code.function(function).is_generator
        || facts.shape != FunctionShape::Plain
        || facts.parameters != 0
    {
        return None;
    }
    Some(Some(function))
}

/// A copy of `original`, where that needs no PHP code but the `__clone` it
/// answers, which `allows` has agreed to. `None` leaves the clone, and any
/// error, to the VM.
#[inline]
pub(crate) fn copy_plain(
    (code, classes, unset_typed_properties): (
        &CodeTable,
        &mut ClassTable,
        &foldhash::HashMap<u32, crate::magic_properties::UnsetProperties>,
    ),
    original: &Rc<Object>,
    allows: impl FnOnce(Option<FunctionIndex>) -> bool,
) -> Option<(Rc<Object>, Option<FunctionIndex>)> {
    if (classes.has_lazy_objects && original.lazy().is_some())
        || crate::magic_properties::has_unset_properties(unset_typed_properties, original)
    {
        return None;
    }
    let class = classes.for_object(original)?;
    if class.kind != ClassKind::Class
        || class.is_throwable
        || class
            .magic
            .as_ref()
            .is_some_and(|magic| magic.destruct.is_some())
    {
        return None;
    }
    if class.origin == ClassOrigin::Closure {
        let native = original.native.try_borrow().ok()?;
        let state = native.as_ref()?.downcast_ref::<ClosureState>()?.duplicate();
        let cloned = crate::closures::allocate(classes, class, Box::new(state));
        return Some((cloned, None));
    }
    // The native state: copied by a plain function, or none to copy
    // (`stdClass`); the VM refuses a native object that holds state its
    // class cannot copy.
    let policy = class.hooks.as_ref().and_then(|hooks| hooks.clone);
    match policy {
        Some(NativeClone::Copy(_) | NativeClone::CopyWithHandle(_)) => {}
        None if !class.has_native_layout
            || matches!(
                crate::reference_holders::has_extension_state(original),
                Ok(false)
            ) => {}
        _ => return None,
    }
    let hook = plain_magic_clone(code, &class)?;
    if !allows(hook) {
        return None;
    }
    // A reference among the properties is detached or tracked by the VM.
    let copied = original.with_properties(|properties| {
        (!properties.values().any(Value::is_reference)).then(|| properties.clone())
    })??;
    let original = original.clone();
    let cloned = classes.allocate_with_properties(class, copied);
    let copy = match policy {
        Some(NativeClone::Copy(copy)) => copy(&original, &cloned),
        Some(NativeClone::CopyWithHandle(copy)) => copy(&original, &cloned),
        _ => Ok(()),
    };
    // After an error the VM clones again and throws it; no destructor runs
    // for this copy, and its id goes back to be taken again.
    copy.is_ok().then_some((cloned, hook))
}

impl Machine<'_> {
    /// A read path whose last step is a named property, `$object->name`:
    /// the object that step reads (`$object` itself, or what the steps
    /// before reach, read plainly), and the name. `None` for any other
    /// shape, or when a step before needs more than a plain read.
    fn magic_get_receiver(&self, position: Position, path: PathId) -> Option<(Rc<Object>, NameId)> {
        let path_body = self
            .code
            .function(position.frame.function)
            .paths
            .get(path.index())?;
        let (PathStep::Property(name), before) = path_body.steps.split_last()? else {
            return None;
        };
        let object = if before.is_empty() {
            self.property_object(position, path_body.base)?.clone()
        } else {
            let scope = self.caller_scope_index(position);
            self.resolve_target_object(position, path_body.base, before, scope)?
        };
        Some((object, *name))
    }

    /// A read (`FetchProp` or `Fetch` in read mode) that no plain read
    /// answered: enters `__get` when the path's site holds it for the
    /// receiver, filling the site first if it does not; otherwise the VM
    /// reads.
    #[cold]
    #[inline(never)]
    pub(super) fn read_magic_or_slow(
        &mut self,
        position: Position,
        destination: Reg,
        path: PathId,
    ) -> Step {
        if let Some(step) = self.enter_magic_get(position, destination, path) {
            return step;
        }
        if self.fill_magic_site(position, path, PropertyHook::Get)
            && let Some(step) = self.enter_magic_get(position, destination, path)
        {
            return step;
        }
        Step::Slow
    }

    /// A quiet read (`isset()`, `empty()`, `??`) that no plain read
    /// answered: enters `__isset` or `__get` as
    /// [`Machine::enter_magic_isset`] does, filling the site first if it
    /// does not hold the `__get`; otherwise the VM reads.
    #[cold]
    #[inline(never)]
    pub(super) fn quiet_magic_or_slow<const GUARDED: bool>(
        &mut self,
        position: Position,
        destination: Reg,
        (path, mode): (PathId, FetchMode),
    ) -> Step {
        if let Some(step) = self.enter_magic_isset::<GUARDED>(position, destination, path, mode) {
            return step;
        }
        if self.fill_magic_site(position, path, PropertyHook::Get)
            && let Some(step) = self.enter_magic_isset::<GUARDED>(position, destination, path, mode)
        {
            return step;
        }
        Step::Slow
    }

    /// Fills the site of path `path` with the magic method `hook` of the
    /// object its last step accesses, when PHP calls that for the access:
    /// the class has no native property handler, and the name is no property
    /// the scope may access (undeclared, or private or protected out of
    /// scope) and no static property. Says whether the site changed.
    fn fill_magic_site(&mut self, position: Position, path: PathId, hook: PropertyHook) -> bool {
        let Some((object, name)) = self.magic_get_receiver(position, path) else {
            return false;
        };
        let scope = self.caller_scope_index(position);
        let scope_bits = PropSite::scope_bits(scope);
        // If `ClassIndex` ever exceeded 23 bits, the site is not filled.
        if scope.is_some() && scope_bits == PropSite::NO_SCOPE {
            return false;
        }
        let Some(cell) = self
            .prop_sites_of(position.frame.function)
            .get(path.index())
        else {
            return false;
        };
        let address = SiteRecord::address(&object.class);
        let filled = cell.get();
        if (filled.class == address
            && filled.scope_flags == scope_bits | PropSite::magic_bits(hook))
            || (self.classes.has_lazy_objects && object.lazy().is_some())
        {
            return false;
        }
        let Some(class) = object.class.as_any().downcast_ref::<Class>() else {
            return false;
        };
        if class.property_access.is_some() {
            return false;
        }
        let function = match hook {
            PropertyHook::Get => plain_magic_get(self.code, class),
            PropertyHook::Isset => plain_magic_isset(self.code, class),
            PropertyHook::Set | PropertyHook::Unset
                if phera_value::ClassHandle::has_native_properties(class) =>
            {
                None
            }
            PropertyHook::Set => plain_magic_write(self.code, class, PropertyHook::Set),
            PropertyHook::Unset => plain_magic_write(self.code, class, PropertyHook::Unset),
        };
        let Some(function) = function else {
            return false;
        };
        let Some(name) = self
            .code
            .unit(position.frame.function)
            .names
            .get(name.index())
        else {
            return false;
        };
        if name.starts_with('\0')
            || class
                .static_properties
                .iter()
                .any(|property| property.name == *name)
        {
            return false;
        }
        let caller = scope;
        let scope = scope.map(|scope| &**self.classes.class(scope));
        if let Ok((_, Some(_))) =
            crate::properties::resolve_property_key_in(self.classes, scope, &object, name)
        {
            // A declared property this scope may access: read, never `__get`.
            return false;
        }
        cell.set(PropSite::magic(address, scope_bits, hook, function));
        self.code.cache(position.frame.function).note_classes(
            self.classes,
            crate::unit_caches::classes_of(&object, caller),
        );
        true
    }

    /// The receiver and name of an access at a site that holds magic method
    /// `hook`, when PHP would call a magic method for it now: the site is
    /// for this receiver and scope, the object has no dynamic property of
    /// that name (which is accessed instead) and is not lazy, and the frame
    /// limit leaves room.
    fn magic_site_target(
        &mut self,
        position: Position,
        path: PathId,
        hook: PropertyHook,
    ) -> Option<(Rc<Object>, ArrayKey, FunctionIndex)> {
        let function = position.frame.function;
        let site = self.prop_sites_of(function).get(path.index())?.get();
        if site.scope_flags & !PropSite::SCOPE_MASK != PropSite::magic_bits(hook) {
            return None;
        }
        let (object, name) = self.magic_get_receiver(position, path)?;
        if site.class != SiteRecord::address(&object.class)
            || (site.scope_flags & PropSite::SCOPE_MASK) != self.fast_frame_scope(position.frame)
            || (self.classes.has_lazy_objects && object.lazy().is_some())
            || self.stack.depth() >= self.frame_limit
            || self.stack.nests_too_deep(self.code)
        {
            return None;
        }
        let key = self
            .code
            .cache(function)
            .names
            .get(name.index())?
            .key
            .clone();
        let dynamic = object.with_properties(|properties| {
            properties
                .others()
                .is_some_and(|others| others.get(&key).is_some())
        })?;
        (!dynamic).then_some((object, key, site.magic_function()))
    }

    /// A computed name cannot share a named property's site. Recheck the
    /// live name and object on every read, and enter only for a missing key.
    #[inline(never)]
    fn dynamic_magic_target(
        &self,
        position: Position,
        path: PathId,
    ) -> Option<(Rc<Object>, ArrayKey, FunctionIndex)> {
        let path = self
            .code
            .function(position.frame.function)
            .paths
            .get(path.index())?;
        let [PathStep::DynamicProperty(reg)] = path.steps.as_slice() else {
            return None;
        };
        let object = self.property_object(position, path.base)?;
        let class = object.class.as_any().downcast_ref::<Class>()?;
        if self.stack.depth() >= self.frame_limit
            || (self.classes.has_lazy_objects && object.lazy().is_some())
            || class.property_access.is_some()
            || self.stack.nests_too_deep(self.code)
        {
            return None;
        }
        let callee = plain_magic_get(self.code, class)?;
        let (name, key) = self.dynamic_prop_name(position, *reg)?;
        let scope = self.caller_scope(position).map(|scope| scope.name.as_str());
        if class.instance_property_named(name, scope).is_some()
            || class
                .static_properties
                .iter()
                .any(|property| property.name == name)
            || object.with_properties(|properties| {
                properties
                    .others()
                    .is_some_and(|others| others.get(&key).is_some())
            })?
        {
            return None;
        }
        Some((object.clone(), key, callee))
    }

    /// A read at a `__get` site: enters `__get($name)` on the receiver with
    /// the read's register as its result. `None` when the site does not
    /// hold a `__get` for this receiver and scope, or when PHP would not
    /// call it now: a guard for the same object and name is set (the read
    /// inside `__get` itself), the object has a dynamic property of that
    /// name, or it is lazy.
    #[cold]
    #[inline(never)]
    pub(super) fn enter_magic_get(
        &mut self,
        position: Position,
        destination: Reg,
        path: PathId,
    ) -> Option<Step> {
        let (object, key, callee) = self
            .magic_site_target(position, path, PropertyHook::Get)
            .or_else(|| self.dynamic_magic_target(position, path))?;
        if !self.property_guards.is_empty()
            && crate::magic_properties::guarded(
                self.property_guards,
                &object,
                &key,
                PropertyHook::Get,
                self.classes.has_lazy_objects,
            )
        {
            return None;
        }
        Some(self.enter_magic_property(
            position,
            (callee, PropertyHook::Get, IssetEntry::None),
            (object, key),
            destination,
        ))
    }

    /// A quiet read (`isset()`, `empty()`, `??`) of an inaccessible
    /// property of a class with a plain `__get`, as `Vm::read_property_mode`
    /// makes it:
    ///
    /// ```php
    /// isset($model->name);      // __isset('name'), as a bool
    /// empty($model->name);      // __isset('name'), then __get('name') if true
    /// $model->name ?? 'none';   // the same; just __get('name') without __isset
    /// ```
    ///
    /// Without an `__isset`, `isset()` and `empty()` read null. `None`
    /// leaves the read to the VM, as [`Machine::enter_magic_get`] does.
    #[cold]
    #[inline(never)]
    pub(super) fn enter_magic_isset<const GUARDED: bool>(
        &mut self,
        position: Position,
        destination: Reg,
        path: PathId,
        mode: FetchMode,
    ) -> Option<Step> {
        let (object, key, _) = self.magic_site_target(position, path, PropertyHook::Get)?;
        let class = object.class.as_any().downcast_ref::<Class>()?;
        let Some(callee) = plain_magic_isset(self.code, class) else {
            if mode == FetchMode::Quiet {
                return self.enter_magic_get(position, destination, path);
            }
            // No `__isset`: the property is not set, and empty.
            let slots = &mut self.registers.tail_mut(position.frame.base());
            return match crate::fast::store::<GUARDED, _>(slots, destination, Value::Null) {
                crate::fast::ScalarStep::Fallback => None,
                _ => Some(Step::Done(position.ip)),
            };
        };
        if crate::magic_properties::guarded(
            self.property_guards,
            &object,
            &key,
            PropertyHook::Isset,
            self.classes.has_lazy_objects,
        ) {
            return None;
        }
        let then = match mode {
            FetchMode::Isset => IssetEntry::Isset,
            FetchMode::Empty => IssetEntry::Empty,
            _ => IssetEntry::Coalesce,
        };
        Some(self.enter_magic_property(
            position,
            (callee, PropertyHook::Isset, then),
            (object, key),
            destination,
        ))
    }

    /// Enters `__get($name)` or `__isset($name)` on `object`, with the
    /// recursion guard PHP keeps for that object, name and method.
    fn enter_magic_property(
        &mut self,
        position: Position,
        (callee, hook, isset): (FunctionIndex, PropertyHook, IssetEntry),
        (object, name): (Rc<Object>, ArrayKey),
        destination: Reg,
    ) -> Step {
        let argument = name.to_name_value();
        self.property_guards.push(PropertyGuard {
            object: Rc::downgrade(&object),
            name,
            hook,
        });
        let kind = MagicFrame::Property(isset, 1);
        self.enter_engine_method(
            position,
            callee,
            (object, argument, None),
            kind,
            Some(destination),
        )
    }

    /// Enters `callee`, a method PHP itself calls (`__get`, `__set`,
    /// `offsetGet`), with its one or two arguments, whose types it takes.
    #[inline(always)]
    pub(super) fn enter_engine_method(
        &mut self,
        position: Position,
        callee: FunctionIndex,
        (object, argument, second): (Rc<Object>, Value, Option<Value>),
        kind: MagicFrame,
        destination: Option<Reg>,
    ) -> Step {
        let registers = (self.code.facts(callee).registers as usize).max(2);
        let start = self.registers.len();
        let first = start + CallKind::Method.prefix();
        self.registers.grow_to(first + registers);
        self.registers.put_empty(start, Value::Object(object));
        self.registers.put_empty(first, argument);
        if let Some(second) = second {
            self.registers.put_empty(first + 1, second);
        }
        self.publish(position.ip);
        self.enter_magic_frame(callee, first, destination, kind)
    }

    /// Whether one more frame of a method PHP itself calls fits.
    pub(super) fn may_enter_engine_method(&self) -> bool {
        self.stack.depth() < self.frame_limit && !self.stack.nests_too_deep(self.code)
    }

    /// Whether `function` takes `value` as argument `index` as it is.
    pub(super) fn takes_engine_argument(
        &self,
        function: FunctionIndex,
        index: usize,
        value: &Value,
    ) -> bool {
        self.accepts_argument(function, index, value)
            || (value.is_object() && self.accepts_object_argument(function, index, value))
    }

    /// `$object->name = $value` that no plain write took: enters
    /// `__set($name, $value)` when PHP calls that for it. The caller has
    /// seen to the register the assignment gives its value to.
    #[cold]
    #[inline(never)]
    pub(super) fn enter_magic_set(
        &mut self,
        position: Position,
        path: PathId,
        source: Reg,
    ) -> Option<Step> {
        let (object, name, callee) = self.magic_write_target(position, path, PropertyHook::Set)?;
        let operand = self
            .registers
            .slot_at(position.frame.base() + source.index());
        let value = operand.as_deref()?.as_ref()?.try_deref().ok()?.clone();
        if !self.takes_engine_argument(callee, 1, &value) {
            return None;
        }
        Some(self.enter_magic_write(
            position,
            callee,
            (object, name),
            PropertyHook::Set,
            Some(value),
        ))
    }

    /// `unset($object->name)` that no plain step took: enters
    /// `__unset($name)` when PHP calls that for it.
    #[cold]
    #[inline(never)]
    pub(super) fn enter_magic_unset(&mut self, position: Position, path: PathId) -> Option<Step> {
        let (object, name, callee) =
            self.magic_write_target(position, path, PropertyHook::Unset)?;
        Some(self.enter_magic_write(position, callee, (object, name), PropertyHook::Unset, None))
    }

    /// The receiver, name and method of a write that `hook` takes, unless
    /// that method already runs for the same object and name.
    fn magic_write_target(
        &mut self,
        position: Position,
        path: PathId,
        hook: PropertyHook,
    ) -> Option<(Rc<Object>, ArrayKey, FunctionIndex)> {
        let target = match self.magic_site_target(position, path, hook) {
            Some(target) => target,
            None if self.fill_magic_site(position, path, hook) => {
                self.magic_site_target(position, path, hook)?
            }
            None => return None,
        };
        let guarded = crate::magic_properties::guarded(
            self.property_guards,
            &target.0,
            &target.1,
            hook,
            self.classes.has_lazy_objects,
        );
        (!guarded).then_some(target)
    }

    fn enter_magic_write(
        &mut self,
        position: Position,
        callee: FunctionIndex,
        (object, name): (Rc<Object>, ArrayKey),
        hook: PropertyHook,
        value: Option<Value>,
    ) -> Step {
        let argument = name.to_name_value();
        self.property_guards.push(PropertyGuard {
            object: Rc::downgrade(&object),
            name,
            hook,
        });
        let kind = MagicFrame::Property(IssetEntry::None, 1);
        self.enter_engine_method(position, callee, (object, argument, value), kind, None)
    }

    /// The return of an `__isset` or `offsetExists` that the loop entered
    /// for `empty()` or `??`: null when its result is falsy, otherwise
    /// `__get` or `offsetGet` runs next and gives the value.
    /// `Vm::finish_return_value` does the same for a frame that ends there.
    #[cold]
    #[inline(never)]
    pub(super) fn leave_isset<const GUARDED: bool>(
        &mut self,
        frame: Frame,
        caller: Frame,
        (source, destination): (Option<Reg>, Reg),
    ) -> Step {
        let set = match source {
            Some(source) => {
                let result = self.registers.take(frame.base() + source.index());
                phera_value::to_bool(&result)
            }
            None => false,
        };
        let this = match self.registers.stored_at(frame.start()) {
            Some(Some(Value::Object(this))) => Some(this.clone()),
            _ => None,
        };
        let extras = self.stack.current_extras_mut();
        let isset = std::mem::take(&mut extras.isset);
        let offset = extras.offset.take();
        let guards = extras.take_magic_guards();
        // `empty()` keeps the `__isset` guard while `__get` runs.
        let kept = usize::from(set && isset == IssetEntry::Empty).min(guards);
        let guard = (guards > 0)
            .then(|| self.property_guards.last().map(|guard| guard.name.clone()))
            .flatten();
        self.pop_guards(guards - kept);
        self.stack.pop_for_return();
        if GUARDED {
            self.registers
                .release_frame(self.ids, frame.start(), frame.base());
        } else {
            self.registers.release_returned(frame.start(), frame.base());
        }
        let position = Position {
            frame: caller,
            ip: caller.ip(),
        };
        let next = match this {
            Some(this) if set => match (offset, guard) {
                (Some(offset), _) => self.offset_get_target(&this).map(|callee| {
                    let arguments = (this, offset, None);
                    self.enter_engine_method(
                        position,
                        callee,
                        arguments,
                        MagicFrame::Plain,
                        Some(destination),
                    )
                }),
                (None, Some(name)) => {
                    self.enter_get_after_isset(position, (this, name), kept, destination)
                }
                (None, None) => None,
            },
            _ => None,
        };
        next.unwrap_or_else(|| {
            self.pop_guards(kept);
            self.registers
                .put_fast(caller.base() + destination.index(), Value::Null);
            Step::Switched(caller.ip())
        })
    }

    /// `__get($name)` after an `__isset($name)` that said yes, unless that
    /// `__get` already runs: then the property is read, and is not there.
    fn enter_get_after_isset(
        &mut self,
        position: Position,
        (object, name): (Rc<Object>, ArrayKey),
        kept: usize,
        destination: Reg,
    ) -> Option<Step> {
        let class = object.class.as_any().downcast_ref::<Class>()?;
        let callee = plain_magic_get(self.code, class)?;
        if crate::magic_properties::guarded(
            self.property_guards,
            &object,
            &name,
            PropertyHook::Get,
            self.classes.has_lazy_objects,
        ) {
            return None;
        }
        let argument = name.to_name_value();
        self.property_guards.push(PropertyGuard {
            object: Rc::downgrade(&object),
            name,
            hook: PropertyHook::Get,
        });
        let guards = 1 + u8::try_from(kept).unwrap_or(u8::MAX - 1);
        let kind = MagicFrame::Property(IssetEntry::None, guards);
        Some(self.enter_engine_method(
            position,
            callee,
            (object, argument, None),
            kind,
            Some(destination),
        ))
    }

    /// Pops the last `count` property guards.
    pub(super) fn pop_guards(&mut self, count: usize) {
        let kept = self.property_guards.len().saturating_sub(count);
        self.property_guards.truncate(kept);
    }

    /// `clone $object` (no properties to set): copies the object as the VM
    /// does (`Vm::copy_clone`) when that needs no PHP code but a plain
    /// `__clone`, and enters that. Only in the plain loop, where no
    /// destructor is due; a class with a destructor is cloned by the VM, as
    /// `new` of one is.
    #[cold]
    #[inline(never)]
    pub(super) fn clone_object(
        &mut self,
        position: Position,
        destination: Reg,
        source: Reg,
    ) -> Step {
        let base = position.frame.base();
        let operand = self.registers.one(base + source.index());
        let [Some(Value::Object(original))] = operand.as_slice() else {
            return Step::Slow;
        };
        let vm = (self.code, &mut *self.classes, self.unset_typed_properties);
        let fits = |hook: Option<_>| {
            hook.is_none()
                || self.stack.depth() < self.frame_limit && !self.stack.nests_too_deep(self.code)
        };
        let Some((cloned, hook)) = copy_plain(vm, original, fits) else {
            return Step::Slow;
        };
        let Some(callee) = hook else {
            self.registers
                .put_fast(base + destination.index(), Value::Object(cloned));
            return Step::Done(position.ip);
        };
        let registers = (self.code.facts(callee).registers as usize).max(1);
        let start = self.registers.len();
        let first = start + CallKind::Method.prefix();
        self.registers.grow_to(first + registers);
        self.registers.put(start, Value::Object(cloned));
        self.publish(position.ip);
        self.enter_magic_frame(callee, first, Some(destination), MagicFrame::Clone)
    }

    /// Pushes the frame of a magic method whose window (`$this` at
    /// `first - 1`, the arguments from `first`) is ready, and marks what
    /// its side-table entry holds, if `kind` needs one. Without a
    /// `destination` the frame's result is thrown away.
    #[inline(always)]
    fn enter_magic_frame(
        &mut self,
        function: FunctionIndex,
        first: usize,
        destination: Option<Reg>,
        kind: MagicFrame,
    ) -> Step {
        let mut frame = Frame::of_kind(function, CallKind::Method, first, destination);
        if destination.is_none() {
            frame.discard_result();
        }
        self.stack.push(frame);
        match kind {
            MagicFrame::Plain => {}
            MagicFrame::Property(isset, guards) => {
                let extras = self.stack.current_extras_mut();
                extras.magic_guards = guards;
                extras.isset = isset;
            }
            MagicFrame::OffsetExists(isset, offset) => {
                let extras = self.stack.current_extras_mut();
                extras.isset = isset;
                extras.offset = offset;
            }
            MagicFrame::Clone => self.stack.current_extras_mut().returns_this = true,
        }
        if self.spend_work() {
            return Step::Yield;
        }
        Step::Switched(0)
    }
}

/// What kind of magic method frame the loop enters.
pub(super) enum MagicFrame {
    /// `offsetGet`, `offsetSet` or `offsetUnset`: an ordinary call.
    Plain,
    /// `__get`, `__set`, `__unset` or `__isset`, with the number of guards
    /// it pops, and what an `__isset`'s result becomes.
    Property(IssetEntry, u8),
    /// `offsetExists`, what its result becomes, and the offset for the
    /// `offsetGet` that may follow.
    OffsetExists(IssetEntry, Option<Value>),
    /// `__clone`, whose result is the copy.
    Clone,
}
