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
//!   ([`PropSite::PROP_MAGIC_GET`]). A read at the site then enters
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
use crate::classes::property_facts::PropertyFacts;
use crate::classes::{Class, Method, MethodBody};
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
        if self.fill_magic_get_site(position, path)
            && let Some(step) = self.enter_magic_get(position, destination, path)
        {
            return step;
        }
        if let Some(target) = self.dynamic_magic_target(position, path)
            && let Some(step) = self.enter_magic_get_target(position, destination, target)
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
        if self.fill_magic_get_site(position, path)
            && let Some(step) = self.enter_magic_isset::<GUARDED>(position, destination, path, mode)
        {
            return step;
        }
        if let Some(target) = self.dynamic_magic_target(position, path)
            && let Some(step) =
                self.enter_magic_isset_target::<GUARDED>(position, destination, mode, target)
        {
            return step;
        }
        Step::Slow
    }

    /// Fills the site of read path `path` with the `__get` of the object its
    /// last step reads, when PHP calls that for the read: the class has no
    /// native property handler, and the name is no property the scope may
    /// access (undeclared, or private or protected out of scope) and no
    /// static property. Says whether the site changed.
    fn fill_magic_get_site(&mut self, position: Position, path: PathId) -> bool {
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
        if (filled.class == address && filled.scope_flags == scope_bits | PropSite::PROP_MAGIC_GET)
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
        let Some(function) = plain_magic_get(self.code, class) else {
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
        let scope = scope.map(|scope| &**self.classes.class(scope));
        if let Ok((_, Some(_))) =
            crate::properties::resolve_property_key_in(self.classes, scope, &object, name)
        {
            // A declared property this scope may access: read, never `__get`.
            return false;
        }
        cell.set(PropSite::magic_get(address, scope_bits, function));
        true
    }

    /// The receiver and name of a read at a `__get` site, when PHP would
    /// call a magic method for it now: the site holds that `__get` for
    /// this receiver and scope, the object has no dynamic property of that
    /// name (which is read instead) and is not lazy, and the frame limit
    /// leaves room.
    fn magic_site_target(
        &mut self,
        position: Position,
        path: PathId,
    ) -> Option<(Rc<Object>, ArrayKey, FunctionIndex)> {
        let function = position.frame.function;
        let site = self.prop_sites_of(function).get(path.index())?.get();
        if site.scope_flags & PropSite::PROP_MAGIC_GET == 0 {
            return None;
        }
        let (object, name) = self.magic_get_receiver(position, path)?;
        if site.class != SiteRecord::address(&object.class)
            || (site.scope_flags & PropSite::SCOPE_MASK) != self.fast_frame_scope(position.frame)
            || (self.classes.has_lazy_objects && object.lazy().is_some())
            || self.stack.depth() >= self.frame_limit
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

    /// The receiver, name and `__get` of a read whose last step names the
    /// property at run time, `$this->$name` or `$this->resource->{$key}`,
    /// when PHP would call `__get` for it now. The checks
    /// [`Machine::fill_magic_get_site`] and [`Machine::magic_site_target`]
    /// make once per site and per read are made here on every read, as the
    /// name may differ each time: the class has a plain `__get` and no
    /// native property handler, the object is not lazy, the name is a
    /// non-empty string that is no property the scope may access, no
    /// static property and no dynamic property the object has, and the
    /// frame limit leaves room. Anything else goes to the VM.
    #[cold]
    #[inline(never)]
    fn dynamic_magic_target(
        &self,
        position: Position,
        path: PathId,
    ) -> Option<(Rc<Object>, ArrayKey, FunctionIndex)> {
        let path_body = self
            .code
            .function(position.frame.function)
            .paths
            .get(path.index())?;
        let (PathStep::DynamicProperty(name_reg), before) = path_body.steps.split_last()? else {
            return None;
        };
        if self.stack.depth() >= self.frame_limit {
            return None;
        }
        let scope = self.caller_scope_index(position);
        let object = self.resolve_target_object(position, path_body.base, before, scope)?;
        if self.classes.has_lazy_objects && object.lazy().is_some() {
            return None;
        }
        let class = object.class.as_any().downcast_ref::<Class>()?;
        if class.property_access.is_some() {
            return None;
        }
        let function = plain_magic_get(self.code, class)?;
        let (name, key) = self.dynamic_prop_name(position, *name_reg)?;
        if name.is_empty()
            || class
                .static_properties
                .iter()
                .any(|property| property.name == name)
        {
            return None;
        }
        let scope = scope.map(|scope| &**self.classes.class(scope));
        if self.accessible_declared(class, scope, name) {
            // A declared property this scope may access: read, never `__get`.
            return None;
        }
        let dynamic = object.with_properties(|properties| {
            properties
                .others()
                .is_some_and(|others| others.get(&key).is_some())
        })?;
        (!dynamic).then_some((object, key, function))
    }

    /// Whether `class` declares an instance property `name` that code in
    /// `scope` may access, as `properties::resolve_property_key_in`
    /// decides it for a name that is no static property, without making
    /// the key it returns: a private property of another class is not
    /// seen at all, and one the scope may not access is read through
    /// `__get` as an undeclared one is.
    fn accessible_declared(&self, class: &Class, scope: Option<&Class>, name: &str) -> bool {
        let Some(index) =
            class.instance_property_named(name, scope.map(|scope| scope.name.as_str()))
        else {
            return false;
        };
        let property = &class.defaults[index];
        match property.visibility {
            Visibility::Public => true,
            Visibility::Private => scope.is_some_and(|scope| scope.name == property.declaring),
            Visibility::Protected => scope.is_some_and(|scope| {
                let owner = property
                    .hooks
                    .as_ref()
                    .map_or(property.declaring.as_str(), |hooks| &hooks.prototype);
                self.classes
                    .get_ref(owner)
                    .is_some_and(|declaring| scope.is_related_to(declaring))
            }),
        }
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
        let target = self.magic_site_target(position, path)?;
        self.enter_magic_get_target(position, destination, target)
    }

    /// Enters `__get($name)` for a target found at a `__get` site or for a
    /// dynamic name ([`Machine::dynamic_magic_target`]), unless the guard
    /// for the same object and name is set (the read inside `__get`
    /// itself), which the VM answers.
    fn enter_magic_get_target(
        &mut self,
        position: Position,
        destination: Reg,
        (object, key, callee): (Rc<Object>, ArrayKey, FunctionIndex),
    ) -> Option<Step> {
        if !self.property_guards.is_empty()
            && crate::magic_properties::guarded(
                self.property_guards,
                &object,
                &key,
                PropertyHook::Get,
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
        let target = self.magic_site_target(position, path)?;
        self.enter_magic_isset_target::<GUARDED>(position, destination, mode, target)
    }

    /// [`Machine::enter_magic_isset`] for a target already found.
    fn enter_magic_isset_target<const GUARDED: bool>(
        &mut self,
        position: Position,
        destination: Reg,
        mode: FetchMode,
        target: (Rc<Object>, ArrayKey, FunctionIndex),
    ) -> Option<Step> {
        let class = target.0.class.as_any().downcast_ref::<Class>()?;
        let Some(callee) = plain_magic_isset(self.code, class) else {
            if mode == FetchMode::Quiet {
                return self.enter_magic_get_target(position, destination, target);
            }
            // No `__isset`: the property is not set, and empty.
            let slots = self.registers.tail_mut(position.frame.base());
            return match crate::fast::store::<GUARDED, _>(slots, destination, Value::Null) {
                crate::fast::ScalarStep::Fallback => None,
                _ => Some(Step::Done(position.ip)),
            };
        };
        let (object, key, _) = target;
        if crate::magic_properties::guarded(
            self.property_guards,
            &object,
            &key,
            PropertyHook::Isset,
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
        let registers = (self.code.facts(callee).registers as usize).max(1);
        let start = self.registers.len();
        let first = start + CallKind::Method.prefix();
        self.registers.grow_to(first + registers);
        self.registers.put(first, name.to_name_value());
        self.property_guards.push(PropertyGuard {
            object: Rc::downgrade(&object),
            name,
            hook,
        });
        self.registers.put(start, Value::Object(object));
        self.publish(position.ip);
        self.enter_magic_frame(callee, first, destination, MagicFrame::Property(isset))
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
        let [Some(Value::Object(original))] = self.registers.window(base + source.index(), 1)
        else {
            return Step::Slow;
        };
        if (self.classes.has_lazy_objects && original.lazy().is_some())
            || crate::magic_properties::has_unset_properties(self.unset_typed_properties, original)
        {
            return Step::Slow;
        }
        let Some(class) = self.classes.for_object(original) else {
            return Step::Slow;
        };
        if class.kind != ClassKind::Class
            || class.is_throwable
            || class.origin == ClassOrigin::Closure
            || class
                .magic
                .as_ref()
                .is_some_and(|magic| magic.destruct.is_some())
        {
            return Step::Slow;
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
            _ => return Step::Slow,
        }
        let Some(hook) = plain_magic_clone(self.code, &class) else {
            return Step::Slow;
        };
        if hook.is_some() && self.stack.depth() >= self.frame_limit {
            return Step::Slow;
        }
        // A reference among the properties is detached or tracked by the VM.
        let Some(copied) = original.with_properties(|properties| {
            (!properties.values().any(Value::is_reference)).then(|| properties.clone())
        }) else {
            return Step::Slow;
        };
        let Some(copied) = copied else {
            return Step::Slow;
        };
        let original = original.clone();
        let cloned = self.classes.allocate_with_properties(class, copied);
        let copy = match policy {
            Some(NativeClone::Copy(copy)) => copy(&original, &cloned),
            Some(NativeClone::CopyWithHandle(copy)) => copy(&original, &cloned),
            _ => Ok(()),
        };
        drop(original);
        if copy.is_err() {
            // The VM clones again and throws the error; no destructor runs
            // for this copy, and its id goes back to be taken again.
            return Step::Slow;
        }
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
        self.enter_magic_frame(callee, first, destination, MagicFrame::Clone)
    }

    /// Pushes the frame of a magic method whose window (`$this` at
    /// `first - 1`, the arguments from `first`) is ready, and marks its
    /// side-table entry: a `__get` or `__isset` guard to pop (and what an
    /// `__isset`'s result becomes), or a `__clone` whose result is its
    /// `$this`.
    fn enter_magic_frame(
        &mut self,
        function: FunctionIndex,
        first: usize,
        destination: Reg,
        kind: MagicFrame,
    ) -> Step {
        self.stack.push(Frame::of_kind(
            function,
            CallKind::Method,
            first,
            Some(destination),
        ));
        let extras = self.stack.current_extras_mut();
        match kind {
            MagicFrame::Property(isset) => {
                extras.magic_guards = 1;
                extras.isset = isset;
            }
            MagicFrame::Clone => extras.returns_this = true,
        }
        let Some(&frame) = self.stack.current() else {
            return Step::Slow;
        };
        if self.spend_work() {
            return Step::Yield;
        }
        Step::Switched(Position { frame, ip: 0 })
    }
}

/// What kind of magic method frame the loop enters.
#[derive(Clone, Copy)]
enum MagicFrame {
    /// `__get` or `__isset`, with its guard.
    Property(IssetEntry),
    /// `__clone`, whose result is the copy.
    Clone,
}
