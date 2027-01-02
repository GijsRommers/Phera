//! Property and chained property/element reads, writes and increments that the
//! interpreter loop makes directly via each class's flat [`PropertyTable`].
//!
//! ```php
//! class Point {
//!     public function __construct(private int $x) {}
//!     public function x(): int { return $this->x; }              // Fetch $this->x
//!     public function field(string $k) {
//!         return $this->rsm->fieldMappings[$k];                  // Chained Fetch
//!     }
//!     public function move(int $by): void {
//!         $this->x = $this->x + $by;                             // AssignPath $this->x
//!         $this->moves++;                                        // IncDecPath $this->moves
//!     }
//! }
//! ```
//!
//! Every linked [`Class`] owns an immutable flat [`PropertyTable`] indexed by
//! process-interned case-sensitive [`PropKey`], packing slot index, visibility,
//! hooks, readonly and type-mask bits into a 16-byte `Copy` descriptor.
//! Single-property and chained property/element paths run on the very first
//! execution, across monomorphic and polymorphic receivers, with zero
//! per-instruction heap caches, zero `RefCell` site borrows, zero string
//! mangling and zero `WindowContext` reconstruction. Anything needing magic
//! methods, hooks, lazy initialization, coercions, dynamic property creation or
//! diagnostics answers [`Step::Slow`] with nothing changed.

use phera_value::Shared;

use phera_bytecode::{
    FetchMode, IncDec, Instruction, NameId, PathBase, PathId, Reg, Step as PathStep, TypeMask,
};
use phera_value::{ArrayKey, Object, SlotRead, StrRef, Value};

use super::fast_native_methods::quiet_env;
use crate::calls::execution_loop::{Machine, Position, Step};
use crate::calls::frame::Frame;
use crate::calls::path_reads::{path_read_step, property_element_step};
use crate::calls::prepared_call::CallKind;
use crate::classes::property_table::PackedProp;
use crate::classes::{Class, ClassIndex, ClassTable};
use crate::code_table::FunctionIndex;
use crate::fast::{ScalarStep, duplicate, frees_on_drop, store, store_integer};
use crate::fast_values::string_offset_element;
use crate::flat_paths::PathView;
use crate::function_facts::FunctionFacts;
use crate::magic_properties::PropertyHook;
use crate::undeclared_properties::{Undeclared, fill_undeclared, named_last};
use crate::unit_caches::{PropSite, PropSiteCell, SiteRecord};

/// Maximum path depth walked directly in the loop.
const MAX_CHAIN_STEPS: usize = 6;

/// Out-of-line `AssignProp` hit of anything but a number over a number of the
/// same kind, so `duplicate` + `drop(old)` stay off the fast path of those.
#[inline(never)]
fn assign_prop_over_other<const GUARDED: bool>(
    object: &Shared<Object>,
    source_val: &Value,
    cached: PropSite,
) -> ScalarStep {
    if source_val.is_reference() {
        return ScalarStep::Fallback;
    }
    if (cached.scope_flags & PropSite::PROP_UNTYPED) == 0
        && !cached
            .type_mask
            .intersects(crate::types::own_type(source_val))
    {
        return ScalarStep::Fallback;
    }
    let fill_missing = (cached.scope_flags & PropSite::PROP_FILLS_MISSING) != 0;
    let value = duplicate(source_val);
    match object.write_slot_plain_fast(cached.slot as usize, value, fill_missing) {
        Ok(old) => {
            let released = GUARDED && frees_on_drop(&old);
            drop(old);
            if released {
                ScalarStep::Released
            } else {
                ScalarStep::Complete
            }
        }
        Err(_) => ScalarStep::Fallback,
    }
}

/// `++` or `--` of the property that `site`, a writable one of `object`'s
/// class, describes; `None`, with nothing changed, for what is not an
/// integer before and after.
#[inline(always)]
fn inc_dec_through_site(object: &Shared<Object>, mode: IncDec, site: PropSite) -> Option<i64> {
    if (site.scope_flags & (PropSite::PROP_UNTYPED | PropSite::PROP_ALLOWS_INT)) == 0 {
        return None;
    }
    let delta = match mode {
        IncDec::PreIncrement | IncDec::PostIncrement => 1,
        IncDec::PreDecrement | IncDec::PostDecrement => -1,
    };
    let post = matches!(mode, IncDec::PostIncrement | IncDec::PostDecrement);
    object.inc_dec_slot_int_fast(site.slot as usize, delta, post)
}

/// The integer after `mode`'s step from `old`, and the one that the program
/// gets; `None` when it would no longer be an integer.
#[inline(always)]
pub(crate) fn stepped(old: i64, mode: IncDec) -> Option<(i64, i64)> {
    let new = match mode {
        IncDec::PreIncrement | IncDec::PostIncrement => old.checked_add(1)?,
        IncDec::PreDecrement | IncDec::PostDecrement => old.checked_sub(1)?,
    };
    let post = matches!(mode, IncDec::PostIncrement | IncDec::PostDecrement);
    Some((new, if post { old } else { new }))
}

/// Writes `value` to the property that `site`, a writable one of `object`'s
/// class, describes. `Fallback`, with nothing changed, for a type that must
/// be converted or refused, a PHP reference, and a slot without a value that
/// a write may not fill.
#[inline(always)]
pub(super) fn assign_through_site<const GUARDED: bool>(
    object: &Shared<Object>,
    value: &Value,
    site: PropSite,
) -> ScalarStep {
    let slot = site.slot as usize;
    let fill_missing = (site.scope_flags & PropSite::PROP_FILLS_MISSING) != 0;
    let takes_float = (site.scope_flags & PropSite::PROP_UNTYPED) != 0
        || site.type_mask.intersects(TypeMask::FLOAT);
    let written = match *value {
        Value::Int(integer)
            if (site.scope_flags & (PropSite::PROP_UNTYPED | PropSite::PROP_ALLOWS_INT)) != 0 =>
        {
            object.write_slot_int_fast(slot, integer, fill_missing)
        }
        // A `float` property makes a float of it: `Machine::write_at_site`.
        Value::Int(_) => return ScalarStep::Fallback,
        Value::Double(float) => {
            takes_float && object.write_slot_float_fast(slot, float.get(), fill_missing)
        }
        _ => false,
    };
    match written {
        true => ScalarStep::Complete,
        false => assign_prop_over_other::<GUARDED>(object, value, site),
    }
}

impl Machine<'_> {
    /// Class scope index of the running frame without building a `WindowContext`.
    #[inline(always)]
    pub(crate) fn caller_scope_index(&self, position: Position) -> Option<ClassIndex> {
        self.scope_index_of(position.frame, self.code.facts(position.frame.function))
    }

    /// [`Self::caller_scope_index`] with the facts of `frame`'s function.
    #[inline(always)]
    pub(super) fn scope_index_of(&self, frame: Frame, facts: &FunctionFacts) -> Option<ClassIndex> {
        match frame.kind() {
            CallKind::Function => None,
            CallKind::Method | CallKind::Constructor => facts.class(),
            CallKind::Closure => self.closure_scope(frame),
        }
    }

    /// Resolve a declared property on `object` directly from its flat [`PropertyTable`].
    #[inline(always)]
    pub(super) fn resolve_prop<'a>(
        &self,
        position: Position,
        object: &'a Object,
        name: NameId,
        scope: Option<ClassIndex>,
    ) -> Option<(
        &'a crate::classes::property_table::PropertyTable,
        PackedProp,
    )> {
        self.resolve_prop_in(position.frame.function, object, name, scope)
    }

    /// [`Self::resolve_prop`] for property name `name` of `function`'s file.
    #[inline(always)]
    fn resolve_prop_in<'a>(
        &self,
        function: FunctionIndex,
        object: &'a Object,
        name: NameId,
        scope: Option<ClassIndex>,
    ) -> Option<(
        &'a crate::classes::property_table::PropertyTable,
        PackedProp,
    )> {
        if self.classes.has_lazy_objects && object.lazy().is_some() {
            return None;
        }
        let class = object.class.as_any().downcast_ref::<Class>()?;
        let table = class.property_table();
        let key = self.code.unit_prop_key(function, name);
        let packed = table.resolve(key, scope)?;
        if !packed.visible_to(scope, self.classes) {
            return None;
        }
        Some((table, packed))
    }

    /// Read a single declared (or plain dynamic) property directly from `object`.
    #[inline(always)]
    pub(super) fn read_prop_value(
        &self,
        position: Position,
        object: &Object,
        name: NameId,
        scope: Option<ClassIndex>,
        quiet: bool,
    ) -> Option<Value> {
        let Some((table, packed)) = self.resolve_prop(position, object, name, scope) else {
            return self.read_dynamic_prop_named(position, object, name, scope, quiet);
        };
        if !packed.is_plain_readable() {
            return None;
        }
        let slot = packed.slot();
        let found = object.with_properties(|properties| {
            properties.layout()?;
            Some(properties.slot(slot).map(|value| match value {
                Value::Reference(_) => value.deref().clone(),
                other => crate::fast::duplicate(other),
            }))
        })??;
        match found {
            Some(value) => Some(value),
            None if quiet && table.quiet_null_when_missing() => Some(Value::Null),
            None => None,
        }
    }

    /// Cold fallback for reading an undeclared dynamic property (`stdClass` or
    /// dynamic property stored in `object.properties`).
    #[cold]
    #[inline(never)]
    fn read_dynamic_prop_named(
        &self,
        position: Position,
        object: &Object,
        name: NameId,
        scope: Option<ClassIndex>,
        quiet: bool,
    ) -> Option<Value> {
        if self.classes.has_lazy_objects && object.lazy().is_some() {
            return None;
        }
        let class = object.class.as_any().downcast_ref::<Class>()?;
        let table = class.property_table();
        if !table.allows_dynamic_read() {
            return None;
        }
        let key = self.code.unit_prop_key(position.frame.function, name);
        if table.resolve(key, scope).is_some() {
            return None;
        }
        let name_str = self
            .code
            .unit(position.frame.function)
            .names
            .get(name.index())?;
        if name_str.starts_with('\0') {
            return None;
        }
        let array_key = self
            .code
            .cache(position.frame.function)
            .names
            .get(name.index())?;
        read_dynamic_key(object, &array_key.key, quiet)
    }

    /// Read a dynamic-name property `$obj->$name` directly in the loop.
    #[cold]
    #[inline(never)]
    fn read_dynamic_name_prop(
        &self,
        position: Position,
        base: PathBase,
        name_reg: Reg,
        quiet: bool,
    ) -> Option<Value> {
        let object = self.property_object(position, base)?;
        if self.classes.has_lazy_objects && object.lazy().is_some() {
            return None;
        }
        let (name_str, array_key) = self.dynamic_prop_name(position, name_reg)?;
        let reader = (&*self.classes, self.caller_scope_index(position));
        read_computed_property(reader, object, (name_str, &array_key), quiet)
    }

    /// [`Self::resolve_prop`] for a name that only the running code knows:
    /// `$object->{$name}`.
    #[inline(never)]
    pub(super) fn resolve_computed_prop(
        &self,
        position: Position,
        object: &Object,
        name: Reg,
        scope: Option<ClassIndex>,
    ) -> Option<PackedProp> {
        if self.classes.has_lazy_objects && object.lazy().is_some() {
            return None;
        }
        let name = self
            .registers
            .string_at(position.frame.base() + name.index())?;
        let name = std::str::from_utf8(name.as_bytes()).ok()?;
        let class = object.class.as_any().downcast_ref::<Class>()?;
        let table = class.property_table();
        if table.has_native_props() {
            return None;
        }
        let scope_name = scope.map(|scope| self.classes.class(scope).name.as_str());
        let slot = class.instance_property_named(name, scope_name)?;
        let packed = table.by_slot(slot)?;
        packed.visible_to(scope, self.classes).then_some(packed)
    }

    /// Borrow the UTF-8 name and non-normalized string [`ArrayKey`] from a
    /// `DynamicProperty` register, reading the register word once without
    /// decoding an immediate.
    #[inline]
    pub(super) fn dynamic_prop_name(
        &self,
        position: Position,
        name_reg: Reg,
    ) -> Option<(&str, ArrayKey)> {
        let name = self
            .registers
            .string_at(position.frame.base() + name_reg.index())?;
        let text = std::str::from_utf8(name.as_bytes()).ok()?;
        if text.starts_with('\0') {
            return None;
        }
        // A property name is never numeric-normalized: an interned or dynamic
        // string stays a string key even when its bytes spell an integer.
        let key = match name {
            StrRef::Interned(string) => ArrayKey::Interned(string),
            name => ArrayKey::String(name.to_php_string()),
        };
        Some((text, key))
    }

    /// Read a declared array property and walk trailing `Step::Index` steps in a
    /// single borrow of `object.properties` without cloning intermediate arrays
    /// or string keys.
    #[inline]
    fn read_prop_indexed(
        &self,
        position: Position,
        object: &Object,
        name: NameId,
        index_steps: &[PathStep],
        scope: Option<ClassIndex>,
        quiet: bool,
    ) -> Option<Value> {
        let (table, packed) = self.resolve_prop(position, object, name, scope)?;
        if !packed.is_plain_readable() {
            return None;
        }
        let slot = packed.slot();
        let quiet_null = quiet && table.quiet_null_when_missing();
        object
            .with_properties(|properties| {
                properties.layout()?;
                let Some(root) = properties.slot(slot) else {
                    return quiet_null.then_some(Value::Null);
                };
                // `array_pop($this->list)` leaves the property a reference.
                if let Value::Reference(cell) = root {
                    let root = cell.try_borrow().ok()?;
                    return self.walk_array_indices(position, &root, index_steps, quiet);
                }
                self.walk_array_indices(position, root, index_steps, quiet)
            })
            .flatten()
    }

    /// Walk one or more `Step::Index` steps starting from a borrowed `&Value`.
    #[inline]
    pub(super) fn walk_array_indices(
        &self,
        position: Position,
        root: &Value,
        steps: &[PathStep],
        quiet: bool,
    ) -> Option<Value> {
        let mut current = root;
        let base = position.frame.base();
        for (at, step) in steps.iter().enumerate() {
            let PathStep::Index(register) = *step else {
                return None;
            };
            let key = self.registers.array_key_at(base + register.index())?;
            match current {
                Value::Array(array) => match key.get(array) {
                    Some(Value::Reference(cell)) => {
                        let held = cell.try_borrow().ok()?;
                        return self.walk_array_indices(position, &held, &steps[at + 1..], quiet);
                    }
                    Some(element) => current = element,
                    None if quiet => return Some(Value::Null),
                    None => return None,
                },
                Value::Null if quiet => return Some(Value::Null),
                // `ord($this->text[$at])`
                Value::InternedStr(_) | Value::String(_) if at + 1 == steps.len() => {
                    let key = self.registers.value_at(base + register.index())?;
                    return string_offset_element(current.as_str_bytes()?, key, quiet);
                }
                _ => return None,
            }
        }
        // Only the root can be a reference with no step below it.
        if current.is_reference() {
            return None;
        }
        Some(current.clone())
    }

    /// Read a single-property or multi-step chained property/index path directly
    /// in the interpreter loop (e.g. `$this->x`, `$other->x`, `$this->a[$k]`,
    /// `$this->_rsm->fieldMappings[$k]`, `$class->fieldMappings[$f]->type`,
    /// `$rows[$k]->prop`).
    pub(super) fn read_path_fast(
        &self,
        position: Position,
        path: PathId,
        quiet: bool,
    ) -> Option<Value> {
        let body = self.code.function(position.frame.function);
        let path_body = body.paths.get(path.index())?;
        self.read_path_steps(position, path_body, quiet)
    }

    #[inline]
    fn read_path_steps(
        &self,
        position: Position,
        path_body: &phera_bytecode::Path,
        quiet: bool,
    ) -> Option<Value> {
        let steps = path_body.steps.as_slice();
        if steps.is_empty() || steps.len() > MAX_CHAIN_STEPS {
            return None;
        }
        // Single-step property read: hottest path in framework code.
        if let [PathStep::Property(name)] = steps {
            let object = self.property_object(position, path_body.base)?;
            let scope = self.caller_scope_index(position);
            return self.read_prop_value(position, object, *name, scope, quiet);
        }
        self.read_path_chain(position, path_body, steps, quiet)
    }

    /// Out-of-line multi-step and dynamic property path reader so
    /// [`Self::read_path_fast`] stays compact for single-step `$obj->prop` reads.
    #[inline(never)]
    fn read_path_chain(
        &self,
        position: Position,
        path_body: &phera_bytecode::Path,
        steps: &[PathStep],
        quiet: bool,
    ) -> Option<Value> {
        let base = position.frame.base();
        if let [PathStep::DynamicProperty(name_reg), rest @ ..] = steps {
            let value = self.read_dynamic_name_prop(position, path_body.base, *name_reg, quiet)?;
            return match rest {
                [] => Some(value),
                rest => self.walk_array_indices(position, &value, rest, quiet),
            };
        }
        // Keep a plain intermediate object borrowed until the second slot
        // has been read. Fall through for references and magic properties.
        if let [PathStep::Property(first), PathStep::Property(second)] = steps {
            let outer = self.property_object(position, path_body.base)?;
            let scope = self.caller_scope_index(position);
            if let Some((_, packed)) = self.resolve_prop(position, outer, *first, scope)
                && packed.is_plain_readable()
                && let Some(Some(value)) = outer.with_properties(|props| {
                    let Some(Value::Object(inner)) = props.slot_entry_fast(packed.slot())? else {
                        return None;
                    };
                    self.read_prop_value(position, inner, *second, scope, quiet)
                })
            {
                return Some(value);
            }
        }
        // `[Property, Index..]` directly on `$this` or register: single borrow, zero array clone.
        if let [PathStep::Property(name), rest @ ..] = steps
            && rest.iter().all(|step| matches!(step, PathStep::Index(_)))
        {
            let object = self.property_object(position, path_body.base)?;
            let scope = self.caller_scope_index(position);
            return self.read_prop_indexed(position, object, *name, rest, scope, quiet);
        }
        // `[Index, Property]` directly on an array register (e.g. `$items[$left]->key`):
        // borrow `&Object` straight out of the array with zero `Rc::clone` / `Rc::drop`.
        if let [PathStep::Index(index_reg), PathStep::Property(name)] = steps
            && let PathBase::Register(root) = path_body.base
        {
            let key = self.registers.array_key_at(base + index_reg.index())?;
            let operand = self.registers.one(base + root.index());
            let object = match operand.as_slice() {
                [Some(Value::Array(array))] => match key.get(array) {
                    Some(Value::Object(object)) => object,
                    Some(Value::Null) | None if quiet => return Some(Value::Null),
                    _ => return None,
                },
                [Some(Value::Null)] if quiet => return Some(Value::Null),
                _ => return None,
            };
            let scope = self.caller_scope_index(position);
            return self.read_prop_value(position, object, *name, scope, quiet);
        }
        // General chain with at least one Property step (e.g. `$this->a->b[$k]`,
        // `$class->fieldMappings[$f]->enumType`, `$rows[$k]->prop`).
        if !steps
            .iter()
            .any(|step| matches!(step, PathStep::Property(_)))
        {
            return None;
        }
        let scope = self.caller_scope_index(position);
        // Resolve step 0 directly from borrowed base without cloning `$this` or root array.
        let mut owned_current: Value = match (path_body.base, steps[0]) {
            (base, PathStep::Property(name)) => {
                let object = self.property_object(position, base)?;
                self.read_prop_value(position, object, name, scope, quiet)?
            }
            (PathBase::Register(root), PathStep::Index(index_reg)) => {
                let key = self.registers.array_key_at(base + index_reg.index())?;
                match self.registers.one(base + root.index()).as_slice() {
                    [Some(Value::Array(array))] => match key.get(array) {
                        Some(Value::Reference(_)) => return None,
                        Some(element) => element.clone(),
                        None if quiet => return Some(Value::Null),
                        None => return None,
                    },
                    [Some(Value::Null)] if quiet => return Some(Value::Null),
                    _ => return None,
                }
            }
            _ => return None,
        };
        let mut step_index = 1;

        while step_index < steps.len() {
            match steps[step_index] {
                PathStep::Property(name) => {
                    let Value::Object(object) = &owned_current else {
                        return if quiet && owned_current.is_null() {
                            Some(Value::Null)
                        } else {
                            None
                        };
                    };
                    let rest = &steps[step_index + 1..];
                    if !rest.is_empty()
                        && rest.iter().all(|step| matches!(step, PathStep::Index(_)))
                    {
                        return self.read_prop_indexed(position, object, name, rest, scope, quiet);
                    }
                    owned_current = self.read_prop_value(position, object, name, scope, quiet)?;
                    step_index += 1;
                }
                PathStep::Index(index_reg) => {
                    let key = self.registers.array_key_at(base + index_reg.index())?;
                    owned_current = match &owned_current {
                        Value::Array(array) => match key.get(array) {
                            Some(Value::Reference(_)) => return None,
                            Some(element) => element.clone(),
                            None if quiet => return Some(Value::Null),
                            None => return None,
                        },
                        Value::Null if quiet => return Some(Value::Null),
                        _ => return None,
                    };
                    step_index += 1;
                }
                _ => return None,
            }
        }
        Some(owned_current)
    }

    /// Walk prefix steps of a write/increment path to reach the target object.
    /// Objects are handles in PHP, so intermediate reads do not detach them.
    pub(super) fn resolve_target_object(
        &self,
        position: Position,
        base: PathBase,
        prefix: &[PathStep],
        scope: Option<ClassIndex>,
    ) -> Option<Shared<Object>> {
        if prefix.is_empty() {
            return self.property_object(position, base).cloned();
        }
        if prefix.len() >= MAX_CHAIN_STEPS {
            return None;
        }
        let frame_base = position.frame.base();
        let mut current: Value = match (base, prefix[0]) {
            (base, PathStep::Property(name)) => {
                let object = self.property_object(position, base)?;
                self.read_prop_value(position, object, name, scope, false)?
            }
            (PathBase::Register(root), PathStep::Index(index_reg)) => {
                let key = self
                    .registers
                    .array_key_at(frame_base + index_reg.index())?;
                match self.registers.one(frame_base + root.index()).as_slice() {
                    [Some(Value::Array(array))] => match key.get(array) {
                        Some(Value::Reference(_)) | None => return None,
                        Some(element) => element.clone(),
                    },
                    _ => return None,
                }
            }
            _ => return None,
        };
        for &step in &prefix[1..] {
            current = match step {
                PathStep::Property(name) => {
                    let Value::Object(object) = &current else {
                        return None;
                    };
                    self.read_prop_value(position, object, name, scope, false)?
                }
                PathStep::Index(index_reg) => {
                    let key = self
                        .registers
                        .array_key_at(frame_base + index_reg.index())?;
                    let Value::Array(array) = &current else {
                        return None;
                    };
                    match key.get(array) {
                        Some(Value::Reference(_)) | None => return None,
                        Some(element) => element.clone(),
                    }
                }
                _ => return None,
            };
        }
        match current {
            Value::Object(object) => Some(object),
            _ => None,
        }
    }

    /// Populate `prop_sites[path]` for a single-property access and run the
    /// read in-loop so the very next iteration hits the inline `run_simple` path.
    #[cold]
    #[inline(never)]
    pub(super) fn fill_and_fetch_prop<const GUARDED: bool>(
        &mut self,
        position: Position,
        destination: Reg,
        path: PathId,
        mode: FetchMode,
    ) -> Step {
        // A site that holds `__get` for this receiver is not filled again.
        let magic = if mode == FetchMode::Read {
            self.enter_magic_get(position, destination, path)
        } else {
            self.enter_magic_isset::<GUARDED>(position, destination, path, mode)
        };
        if let Some(step) = magic {
            return step;
        }
        self.try_fill_prop_site(position, path);
        if mode == FetchMode::Read {
            self.fetch_property::<GUARDED>(position, destination, path)
        } else {
            self.fetch_property_quietly::<GUARDED>(position, destination, (path, mode))
        }
    }

    #[inline(always)]
    pub(super) fn fast_frame_scope(&self, frame: Frame) -> u32 {
        self.scope_bits_of(frame, self.code.facts(frame.function))
    }

    /// [`Self::fast_frame_scope`] with the facts of `frame`'s function.
    #[inline(always)]
    fn scope_bits_of(&self, frame: Frame, facts: &FunctionFacts) -> u32 {
        match frame.kind() {
            CallKind::Function => PropSite::NO_SCOPE,
            CallKind::Method | CallKind::Constructor => PropSite::scope_bits(facts.class()),
            CallKind::Closure => PropSite::scope_bits(self.closure_scope(frame)),
        }
    }

    /// Fast out-of-line `FetchProp`: the path's site from the file's flat
    /// `prop_sites`, then the slot (zero `this_and_window_at`, zero
    /// `function_parts`, zero `PropertyTable` probe on hit). `facts` is what
    /// the loop knows of the running function.
    #[inline(never)]
    pub(crate) fn fetch_prop_fast<const GUARDED: bool>(
        &mut self,
        instruction: &Instruction,
        position: &Position,
        facts: &FunctionFacts,
    ) -> Step {
        let Instruction::FetchProp {
            dst,
            object: object_reg,
            path,
            mode,
            is_this,
        } = *instruction
        else {
            return Step::Slow;
        };
        let code = self.code;
        let Some(site_cell) = code.unit_cache(facts).prop_site(facts, path) else {
            return self.fill_and_fetch_prop::<GUARDED>(*position, dst, path, mode);
        };
        let base = position.frame.base();
        let receiver_idx = if is_this {
            if position.frame.kind() == CallKind::Function {
                return self.fill_and_fetch_prop::<GUARDED>(*position, dst, path, mode);
            }
            base - 1
        } else {
            base + object_reg.index()
        };
        let Some(Some(Value::Object(object))) = self.registers.stored_at(receiver_idx) else {
            return self.fill_and_fetch_prop::<GUARDED>(*position, dst, path, mode);
        };
        let site = site_cell.get();
        let expected = self.scope_bits_of(position.frame, facts) | PropSite::PROP_READABLE;
        if site.class != SiteRecord::address(&object.class)
            || (site.scope_flags & (PropSite::SCOPE_MASK | PropSite::PROP_READABLE)) != expected
            || (self.classes.has_lazy_objects && object.lazy().is_some())
        {
            return match site.is_magic() {
                true => self.fill_and_fetch_prop::<GUARDED>(*position, dst, path, mode),
                false => {
                    self.fetch_prop_past_site::<GUARDED>(*position, dst, path, mode, receiver_idx)
                }
            };
        }
        // Each kind of value leaves by itself: joining them first costs
        // every read a second look at what was read.
        match object.read_slot_fast(site.slot as usize) {
            SlotRead::Int(integer) => {
                let slots = &mut self.registers.tail_mut(base);
                if store_integer::<GUARDED, _>(slots, dst, integer) != ScalarStep::Fallback {
                    return Step::Done(position.ip);
                }
            }
            SlotRead::Value(value) if !GUARDED => {
                self.registers.put_fast(base + dst.index(), value);
                return Step::Done(position.ip);
            }
            read => {
                if self.store_slot::<GUARDED>(base + dst.index(), read, site, mode) {
                    return Step::Done(position.ip);
                }
            }
        }
        self.fill_and_fetch_prop::<GUARDED>(*position, dst, path, mode)
    }

    /// Stores what a property's slot gave in register `destination` of the
    /// stack; `false`, with nothing changed, for a read that the general
    /// path answers.
    #[inline(always)]
    fn store_slot<const GUARDED: bool>(
        &mut self,
        destination: usize,
        read: SlotRead,
        site: PropSite,
        mode: FetchMode,
    ) -> bool {
        let value = match read {
            SlotRead::Int(integer) => {
                let slots = &mut self.registers.tail_mut(destination);
                return store_integer::<GUARDED, _>(slots, Reg(0), integer) != ScalarStep::Fallback;
            }
            SlotRead::Float(float) => Value::Float(float),
            SlotRead::Value(value) => value,
            SlotRead::Missing
                if mode != FetchMode::Read
                    && (site.scope_flags & PropSite::PROP_QUIET_NULL) != 0 =>
            {
                Value::Null
            }
            SlotRead::Missing | SlotRead::Slow => return false,
        };
        if !GUARDED {
            self.registers.put_fast(destination, value);
            return true;
        }
        let slots = &mut self.registers.tail_mut(destination);
        store::<GUARDED, _>(slots, Reg(0), value) != ScalarStep::Fallback
    }

    /// [`Machine::fetch_prop_fast`] of an object that the path's site does
    /// not describe: one of another class than the last, or a property that
    /// the class does not declare.
    #[inline(never)]
    fn fetch_prop_past_site<const GUARDED: bool>(
        &mut self,
        position: Position,
        dst: Reg,
        path: PathId,
        mode: FetchMode,
        receiver: usize,
    ) -> Step {
        let function = position.frame.function;
        let destination = position.frame.base() + dst.index();
        let scope = self.fast_frame_scope(position.frame);
        let cell = self.prop_site(function, path);
        if let Some(cell) = cell
            && let last = cell.get()
            && !last.is_magic()
            && let Some(Some(Value::Object(object))) = self.registers.stored_at(receiver)
            && !(self.classes.has_lazy_objects && object.lazy().is_some())
        {
            let undeclared = (scope, PropSite::READS);
            if let Some(property) =
                self.undeclared_at_site(function, path, cell, object, undeclared)
            {
                let value = match property.read(object, |value| value.map(duplicate)) {
                    Some(None) if mode != FetchMode::Read => Some(Value::Null),
                    found => found.flatten(),
                };
                if let Some(value) = value {
                    let slots = &mut self.registers.tail_mut(destination);
                    if store::<GUARDED, _>(slots, Reg(0), value) != ScalarStep::Fallback {
                        return Step::Done(position.ip);
                    }
                }
                return self.fill_and_fetch_prop::<GUARDED>(position, dst, path, mode);
            }
            // Only `$this` is before the registers.
            let is_this = receiver < position.frame.base();
            let known = last.holds_for(object, is_this)
                && last.scope_flags & (PropSite::SCOPE_MASK | PropSite::PROP_READABLE)
                    == scope | PropSite::PROP_READABLE;
            let site = match known {
                true => Some(last),
                false => self.other_class_site(position, path, object, (last, scope)),
            };
            if let Some(site) = site
                && site.scope_flags & PropSite::PROP_READABLE != 0
            {
                let read = object.read_slot_fast(site.slot as usize);
                if self.store_slot::<GUARDED>(destination, read, site, mode) {
                    return Step::Done(position.ip);
                }
            } else if mode == FetchMode::Read
                && let Some(value) = self.read_native_field(function, path, receiver)
            {
                let slots = &mut self.registers.tail_mut(destination);
                if store::<GUARDED, _>(slots, Reg(0), value) != ScalarStep::Fallback {
                    return Step::Done(position.ip);
                }
            }
        }
        self.fill_and_fetch_prop::<GUARDED>(position, dst, path, mode)
    }

    /// `$this->y` of a `DateInterval`: a property that the built-in code of
    /// the object in register `receiver` keeps, and can read with nothing but
    /// the object, or by allocating one (`$node->firstChild`).
    #[inline(never)]
    fn read_native_field(
        &mut self,
        function: FunctionIndex,
        path: PathId,
        receiver: usize,
    ) -> Option<Value> {
        let Some(Some(Value::Object(object))) = self.registers.stored_at(receiver) else {
            return None;
        };
        let class = object.class.as_any().downcast_ref::<Class>()?;
        let hooks = class.hooks.as_ref()?;
        let (read, make) = (hooks.read_native_property, hooks.make_native_property);
        if read.is_none() && make.is_none() {
            return None;
        }
        let body = self.code.function(function).paths.get(path.index())?;
        let [PathStep::Property(name)] = body.steps.as_slice() else {
            return None;
        };
        let name = self.code.unit(function).names.get(name.index())?;
        if let Some(value) = read.and_then(|read| read(object, name)) {
            return Some(value);
        }
        let make = make.filter(|_| self.runs_lean())?;
        let object = object.clone();
        make(&mut quiet_env!(self, function), &object, name)
    }

    /// Fast out-of-line `AssignProp` using the file's flat `prop_sites`
    /// slice and direct slot access (zero `this_and_window_at`).
    #[inline(never)]
    pub(crate) fn assign_prop_fast<const GUARDED: bool>(
        &mut self,
        instruction: &Instruction,
        position: &Position,
        facts: &FunctionFacts,
    ) -> Step {
        let Instruction::AssignProp {
            object: object_reg,
            src,
            path,
            is_this,
        } = *instruction
        else {
            return Step::Slow;
        };
        let code = self.code;
        let Some(site_cell) = code.unit_cache(facts).prop_site(facts, path) else {
            return self.fill_and_assign_prop::<GUARDED>(*position, path, src);
        };
        let base = position.frame.base();
        let receiver_idx = if is_this {
            if position.frame.kind() == CallKind::Function {
                return self.fill_and_assign_prop::<GUARDED>(*position, path, src);
            }
            base - 1
        } else {
            base + object_reg.index()
        };
        let Some(Some(Value::Object(object))) = self.registers.stored_at(receiver_idx) else {
            return self.fill_and_assign_prop::<GUARDED>(*position, path, src);
        };
        let site = site_cell.get();
        let expected = self.scope_bits_of(position.frame, facts) | PropSite::PROP_WRITABLE;
        if site.class != SiteRecord::address(&object.class)
            || (site.scope_flags & (PropSite::SCOPE_MASK | PropSite::PROP_WRITABLE)) != expected
            || (self.classes.has_lazy_objects && object.lazy().is_some())
        {
            return self.assign_prop_past_site::<GUARDED>(*position, path, src, receiver_idx);
        }
        let operand = self.registers.slot_at(base + src.index());
        let Some(Some(source_val)) = operand.as_deref() else {
            return self.assign_prop_at_site::<GUARDED>(*position, path, (receiver_idx, src));
        };
        if assign_through_site::<GUARDED>(object, source_val, site) != ScalarStep::Fallback {
            return Step::Done(position.ip);
        }
        self.assign_prop_at_site::<GUARDED>(*position, path, (receiver_idx, src))
    }

    /// `AssignProp` to the object in register `receiver` when the property has
    /// a class type, or when not all code may write it:
    ///
    /// ```php
    /// private readonly int $id;             // nothing yet
    /// private LoggerInterface $logger;
    /// $this->id = $id;                      // the one write it gets
    /// $this->logger = $logger;              // an object of that class
    /// ```
    ///
    /// The path's site says where the property is and what it takes, as for
    /// the writes above. The general path has everything else.
    #[inline(never)]
    fn assign_prop_at_site<const GUARDED: bool>(
        &mut self,
        position: Position,
        path: PathId,
        (receiver, src): (usize, Reg),
    ) -> Step {
        match self.write_at_site(position, path, (receiver, src)) {
            Some(old) => {
                drop(old);
                Step::Done(position.ip)
            }
            None => self.assign_prop_generally::<GUARDED>(position, path, src),
        }
    }

    /// Makes the write of [`Self::assign_prop_at_site`] and gives what the
    /// property held. `None`, with nothing changed, for the general path.
    #[inline(always)]
    fn write_at_site(
        &mut self,
        position: Position,
        path: PathId,
        (receiver, src): (usize, Reg),
    ) -> Option<Option<Value>> {
        let function = position.frame.function;
        let mut site = self.prop_site(function, path)?.get();
        let Some(Some(Value::Object(object))) = self.registers.stored_at(receiver) else {
            return None;
        };
        if self.classes.has_lazy_objects && object.lazy().is_some() {
            return None;
        }
        if site.class != SiteRecord::address(&object.class)
            || (site.scope_flags & PropSite::SCOPE_MASK) != self.fast_frame_scope(position.frame)
        {
            let scope = self.caller_scope_index(position);
            site = self.fill_prop_site(function, path, object, scope)?;
        }
        if site.scope_flags & PropSite::PROP_DIRECT_ASSIGN == 0 {
            return None;
        }
        let operand = self.registers.slot_at(position.frame.base() + src.index());
        let source = operand.as_deref()?.as_ref()?;
        if source.is_reference() {
            return None;
        }
        let table = object
            .class
            .as_any()
            .downcast_ref::<Class>()?
            .property_table();
        let slot = usize::from(site.slot);
        let value = match source {
            _ if site.scope_flags & PropSite::PROP_UNTYPED != 0
                || site.type_mask.intersects(crate::types::own_type(source)) =>
            {
                duplicate(source)
            }
            Value::Int(integer) if site.type_mask.intersects(TypeMask::FLOAT) => {
                Value::Float(*integer as f64)
            }
            Value::Object(value)
                if site.scope_flags & PropSite::PROP_HAS_CLASS_TYPE != 0
                    && let Some(class) = value.class.as_any().downcast_ref::<Class>()
                    && table.allows_object_class(slot, class, self.classes) =>
            {
                duplicate(source)
            }
            _ => return None,
        };
        let fills_missing = site.scope_flags & PropSite::PROP_FILLS_MISSING != 0;
        // Not plainly writable: readonly, or with a set visibility that the
        // site found this scope to have.
        if site.scope_flags & PropSite::PROP_WRITABLE == 0
            && table.by_slot(slot)?.is_readonly()
            && (self.class_states.clone_scopes.covers(object) || !object.is_slot_missing(slot))
        {
            return None;
        }
        let widened = match (source, &value) {
            (Value::Int(_), Value::Double(float)) => Some(float.get()),
            _ => None,
        };
        let old = object
            .write_slot_plain_fast(slot, value, fills_missing)
            .ok()?;
        if let Some(widened) = widened {
            self.replace_operand(position, src, Value::Float(widened));
        }
        Some(old)
    }

    /// The operand of an assignment is also its result, so it becomes the
    /// value that a declared type made of it: `return $this->float = 1;`
    /// gives a float. A variable that is assigned keeps its value.
    #[inline(never)]
    pub(super) fn replace_operand(&mut self, position: Position, operand: Reg, value: Value) {
        let locals = self.code.function(position.frame.function).locals.len();
        if operand.index() >= locals {
            self.registers
                .put_fast(position.frame.base() + operand.index(), value);
        }
    }

    /// [`Machine::assign_prop_fast`] of an object that the path's site does
    /// not describe, as [`Machine::fetch_prop_past_site`].
    #[inline(never)]
    fn assign_prop_past_site<const GUARDED: bool>(
        &mut self,
        position: Position,
        path: PathId,
        src: Reg,
        receiver: usize,
    ) -> Step {
        let function = position.frame.function;
        let base = position.frame.base();
        let scope = self.fast_frame_scope(position.frame);
        let cell = self.prop_site(function, path);
        if let Some(cell) = cell
            && let last = cell.get()
            && let Some(Some(Value::Object(object))) = self.registers.stored_at(receiver)
            && !(self.classes.has_lazy_objects && object.lazy().is_some())
        {
            let undeclared = (scope, PropSite::WRITES);
            if let Some(property) =
                self.undeclared_at_site(function, path, cell, object, undeclared)
            {
                if let Some(value) = self.registers.value_at(base + src.index())
                    && property.write::<false>(object, duplicate(&value.deref()))
                {
                    return Step::Done(position.ip);
                }
            } else if let Some(site) =
                self.site_to_write(position, path, object, (last, scope), receiver < base)
            {
                let operand = self.registers.slot_at(base + src.index());
                if let Some(Some(value)) = operand.as_deref()
                    && assign_through_site::<GUARDED>(object, value, site) != ScalarStep::Fallback
                {
                    return Step::Done(position.ip);
                }
            }
        }
        self.assign_prop_at_site::<GUARDED>(position, path, (receiver, src))
    }

    /// The site to write property path `path` of `object` through: `last`
    /// when it also holds for this class, or a new one.
    #[inline(always)]
    fn site_to_write(
        &self,
        position: Position,
        path: PathId,
        object: &Object,
        (last, scope): (PropSite, u32),
        is_this: bool,
    ) -> Option<PropSite> {
        let known = last.holds_for(object, is_this)
            && last.scope_flags & (PropSite::SCOPE_MASK | PropSite::PROP_WRITABLE)
                == scope | PropSite::PROP_WRITABLE;
        match known {
            true => Some(last),
            false => self
                .other_class_site(position, path, object, (last, scope))
                .filter(|site| site.scope_flags & PropSite::PROP_WRITABLE != 0),
        }
    }

    /// Fast out-of-line `IncDecProp` using the file's flat `prop_sites`
    /// slice and direct slot access (zero `this_and_window_at`).
    #[inline(never)]
    pub(crate) fn inc_dec_prop_fast<const GUARDED: bool>(
        &mut self,
        position: &Position,
        mode: IncDec,
        dst: Reg,
        object_reg: Reg,
        path: PathId,
        is_this: bool,
    ) -> Step {
        let position = *position;
        let Some(site_cell) = self.prop_site(position.frame.function, path) else {
            return self.fill_and_inc_dec_prop::<GUARDED>(position, mode, dst, path);
        };
        let base = position.frame.base();
        let receiver_idx = if is_this {
            if position.frame.kind() == CallKind::Function {
                return self.fill_and_inc_dec_prop::<GUARDED>(position, mode, dst, path);
            }
            base - 1
        } else {
            base + object_reg.index()
        };
        let Some(Some(Value::Object(object))) = self.registers.stored_at(receiver_idx) else {
            return self.fill_and_inc_dec_prop::<GUARDED>(position, mode, dst, path);
        };
        let site = site_cell.get();
        let expected = self.fast_frame_scope(position.frame) | PropSite::PROP_WRITABLE;
        if site.class != SiteRecord::address(&object.class)
            || (site.scope_flags & (PropSite::SCOPE_MASK | PropSite::PROP_WRITABLE)) != expected
            || (self.classes.has_lazy_objects && object.lazy().is_some())
        {
            return self.inc_dec_prop_past_site::<GUARDED>(
                position,
                (mode, dst),
                path,
                receiver_idx,
            );
        }
        if let Some(result) = inc_dec_through_site(object, mode, site) {
            let slots = &mut self.registers.tail_mut(base);
            if store_integer::<GUARDED, _>(slots, dst, result) != ScalarStep::Fallback {
                return Step::Done(position.ip);
            }
        }
        self.fill_and_inc_dec_prop::<GUARDED>(position, mode, dst, path)
    }

    /// [`Machine::inc_dec_prop_fast`] of an object that the path's site does
    /// not describe, as [`Machine::fetch_prop_past_site`].
    #[inline(never)]
    fn inc_dec_prop_past_site<const GUARDED: bool>(
        &mut self,
        position: Position,
        (mode, dst): (IncDec, Reg),
        path: PathId,
        receiver: usize,
    ) -> Step {
        let base = position.frame.base();
        let scope = self.fast_frame_scope(position.frame);
        let function = position.frame.function;
        let cell = self.prop_site(function, path);
        if let Some(cell) = cell
            && let Some(Some(Value::Object(object))) = self.registers.stored_at(receiver)
            && !(self.classes.has_lazy_objects && object.lazy().is_some())
            && let undeclared = (scope, PropSite::READS | PropSite::WRITES)
            && let Some(result) =
                match self.undeclared_at_site(function, path, cell, object, undeclared) {
                    Some(property) => property.change_integer(object, |old| stepped(old, mode)),
                    None => self
                        .site_to_write(position, path, object, (cell.get(), scope), receiver < base)
                        .and_then(|site| inc_dec_through_site(object, mode, site)),
                }
        {
            let slots = &mut self.registers.tail_mut(base);
            if store_integer::<GUARDED, _>(slots, dst, result) != ScalarStep::Fallback {
                return Step::Done(position.ip);
            }
        }
        self.fill_and_inc_dec_prop::<GUARDED>(position, mode, dst, path)
    }

    /// Populate `prop_sites[path]` on an `AssignProp` miss and execute via `assign_property`.
    #[cold]
    #[inline(never)]
    pub(super) fn fill_and_assign_prop<const GUARDED: bool>(
        &mut self,
        position: Position,
        path: PathId,
        src: Reg,
    ) -> Step {
        // A site that holds `__set` for this receiver is not filled again.
        if self.site_holds_magic(position, path, PropertyHook::Set) {
            let step = self.assign_through_method::<GUARDED>(position, path, (src, None));
            if !matches!(step, Step::Slow) {
                return step;
            }
        }
        self.try_fill_prop_site(position, path);
        self.assign_prop_generally::<GUARDED>(position, path, src)
    }

    /// `AssignProp` without the path's site.
    #[cold]
    #[inline(never)]
    fn assign_prop_generally<const GUARDED: bool>(
        &mut self,
        position: Position,
        path: PathId,
        src: Reg,
    ) -> Step {
        match self.assign_property::<GUARDED>(position, path, (src, None)) {
            Step::Slow => self.assign_through_method::<GUARDED>(position, path, (src, None)),
            done => done,
        }
    }

    /// Populate `prop_sites[path]` on an `IncDecProp` miss and execute via `increment_property`.
    #[cold]
    #[inline(never)]
    pub(super) fn fill_and_inc_dec_prop<const GUARDED: bool>(
        &mut self,
        position: Position,
        mode: IncDec,
        destination: Reg,
        path: PathId,
    ) -> Step {
        self.try_fill_prop_site(position, path);
        self.increment_property::<GUARDED>(position, (mode, destination), path)
    }

    /// Cold resolver for single-property sites: looks up the property once in
    /// the class's flat [`PropertyTable`] and caches its 16-byte [`PropSite`].
    fn try_fill_prop_site(&self, position: Position, path: PathId) {
        let (body, _, _) = self.code.function_parts(position.frame.function);
        let Some(path_body) = body.paths.get(path.index()) else {
            return;
        };
        let Some(object) = self.property_object(position, path_body.base) else {
            return;
        };
        let scope = self.caller_scope_index(position);
        self.fill_prop_site(position.frame.function, path, object, scope);
    }

    /// The site of path `path` for `object`, when `last` is for another class
    /// or scope: a method of a base class reads `$this->name` of whichever
    /// subclass it runs on. `None` when `last` is what is known about this
    /// object's class.
    #[inline(never)]
    fn other_class_site(
        &self,
        position: Position,
        path: PathId,
        object: &Object,
        (last, scope): (PropSite, u32),
    ) -> Option<PropSite> {
        if last.class == SiteRecord::address(&object.class)
            && last.scope_flags & PropSite::SCOPE_MASK == scope
        {
            return None;
        }
        let scope = self.caller_scope_index(position);
        self.fill_prop_site(position.frame.function, path, object, scope)
    }

    /// Resolves the property of path `path` of `function` on `object`, as
    /// seen from class `scope`, and caches it in the path's [`PropSite`],
    /// which it answers. `None` when the path or the property is not one a
    /// site describes.
    pub(crate) fn fill_prop_site(
        &self,
        function: FunctionIndex,
        path: PathId,
        object: &Object,
        scope: Option<ClassIndex>,
    ) -> Option<PropSite> {
        let (body, cache, facts) = self.code.function_parts(function);
        let cell = cache.prop_site(facts, path)?;
        // A single property, or a property whose elements the path names
        // (`$this->items[$key]`): the site describes the property either way.
        let path_body = body.paths.get(path.index())?;
        let [PathStep::Property(name), rest @ ..] = path_body.steps.as_slice() else {
            return None;
        };
        if !rest
            .iter()
            .all(|step| matches!(step, PathStep::Index(_) | PathStep::Append))
        {
            return None;
        }
        let scope_bits = PropSite::scope_bits(scope);
        // The scope must fit below the 23-bit no-scope sentinel.
        if scope.is_some() && scope_bits == PropSite::NO_SCOPE {
            return None;
        }
        let Some((table, packed)) = self.resolve_prop_in(function, object, *name, scope) else {
            if rest.is_empty() && !(self.classes.has_lazy_objects && object.lazy().is_some()) {
                fill_undeclared(
                    (self.code, self.classes),
                    function,
                    object,
                    *name,
                    scope,
                    cell,
                );
            }
            return None;
        };
        let class = SiteRecord::address(&object.class);
        let mut site = table.site(packed, class, scope_bits)?;
        if packed.is_direct_assignable()
            && (!packed.has_set_visibility() || packed.set_visible_to(scope, self.classes))
        {
            site.scope_flags |= PropSite::PROP_DIRECT_ASSIGN;
        }
        // `$this->name` in a method that several classes inherit. Only in a
        // method is `$this` sure to be an object of the scope's class: a
        // closure can be bound to one of any class, for any scope.
        if matches!(path_body.base, PathBase::This { .. })
            && site.scope_flags & (PropSite::PROP_READABLE | PropSite::PROP_WRITABLE) != 0
            && table.is_plain()
            && let Some(scope) = scope
            && facts.class() == Some(scope)
        {
            let declared = self.classes.class(scope).property_table();
            let key = self.code.unit_prop_key(function, *name);
            if declared.is_plain()
                && declared
                    .resolve(key, Some(scope))
                    .is_some_and(|own| own.slot() == packed.slot())
            {
                site.scope_flags |= PropSite::PROP_INHERITED;
            }
        }
        cell.set(site);
        cache.note_receiver(self.classes, crate::unit_caches::classes_of(object, scope));
        Some(site)
    }

    /// The undeclared property that is the whole of path `path`, when the
    /// path's site, `cell`, says that `scope` can reach it with `accesses`
    /// ([`PropSite::READS`], [`PropSite::WRITES`]) in objects of this class.
    #[inline(always)]
    fn undeclared_at_site<'s>(
        &'s self,
        function: FunctionIndex,
        path: PathId,
        cell: &'s PropSiteCell,
        object: &Object,
        (scope, accesses): (u32, u16),
    ) -> Option<Undeclared<'s>> {
        let site = cell.get();
        if !site.is_undeclared(SiteRecord::address(&object.class), scope, accesses) {
            return None;
        }
        let (body, cache, _) = self.code.function_parts(function);
        let name = named_last(&body.paths.get(path.index())?.steps)?;
        Undeclared::new(cache, name, cell, site)
    }

    /// `Fetch` of what a path names, in any mode. An element of a declared
    /// array property comes first and is read right here:
    /// `isset($this->bindings[$id])`, `$this->items[$group][$key] ?? $default`,
    /// `return $this->instances[$id]`. Any other path, and a read that
    /// [`property_element_step`] declines, goes to
    /// [`Machine::fetch_other_path`].
    #[inline(never)]
    pub(super) fn fetch_path<const GUARDED: bool>(
        &mut self,
        instruction: &Instruction,
        position: &Position,
        facts: &FunctionFacts,
    ) -> Step {
        let Instruction::Fetch { dst, path, mode } = *instruction else {
            return Step::Slow;
        };
        let read = (dst, path, mode);
        match self.code.short_path(facts, path) {
            Some(path) => self.fetch_from::<GUARDED>(instruction, position, facts, path, read),
            None => self.fetch_long_path::<GUARDED>(instruction, position, facts, read),
        }
    }

    /// [`Machine::fetch_path`] of a path with many steps.
    #[cold]
    #[inline(never)]
    fn fetch_long_path<const GUARDED: bool>(
        &mut self,
        instruction: &Instruction,
        position: &Position,
        facts: &FunctionFacts,
        read: (Reg, PathId, FetchMode),
    ) -> Step {
        match self.code.long_path(facts, read.1) {
            Some(path) => self.fetch_from::<GUARDED>(instruction, position, facts, path, read),
            None => Step::Slow,
        }
    }

    #[inline(always)]
    fn fetch_from<const GUARDED: bool>(
        &mut self,
        instruction: &Instruction,
        position: &Position,
        facts: &FunctionFacts,
        path_body: PathView<'_>,
        read: (Reg, PathId, FetchMode),
    ) -> Step {
        if matches!(path_body.base, PathBase::NamedStaticProperty { .. }) {
            let step = self.fetch_static_property::<GUARDED>(position, facts, path_body, read);
            if let Some(step) = step {
                return step;
            }
        }
        if let (
            base @ (PathBase::This { .. } | PathBase::Register(_)),
            [PathStep::Property(_), steps @ ..],
        ) = (path_body.base, path_body.steps)
            && !steps.is_empty()
        {
            let running = self.running(position, facts);
            let slots = self.registers.frame_mut(position.frame.base());
            let next = property_element_step::<GUARDED, _>(
                read,
                (base, steps),
                &running,
                slots,
                position.ip,
            );
            if let Some(next) = next {
                return Step::Done(next);
            }
        }
        self.fetch_other_path::<GUARDED>(instruction, position, path_body)
    }

    /// The rest of [`Machine::fetch_path`], out of its way.
    #[inline(never)]
    fn fetch_other_path<const GUARDED: bool>(
        &mut self,
        instruction: &phera_bytecode::Instruction,
        position: &Position,
        path_body: PathView<'_>,
    ) -> Step {
        let position = *position;
        let phera_bytecode::Instruction::Fetch {
            dst: destination,
            path,
            mode,
        } = *instruction
        else {
            return Step::Slow;
        };
        // What the steps below decline is asked for first: a decline costs
        // as much as a read.
        let in_one_walk = match (path_body.base, path_body.steps) {
            (PathBase::GlobalNamed { .. }, _) => {
                let step = self.fetch_global::<GUARDED>(position, destination, path_body, mode);
                if let Some(step) = step {
                    return step;
                }
                false
            }
            (_, [PathStep::Index(_) | PathStep::DynamicProperty(_), ..]) => true,
            _ => false,
        };
        if in_one_walk {
            let read = self.access(position, |running, slots, ip| {
                path_read_step::<GUARDED, _>(instruction, path_body, running, slots, ip)
            });
            if let Some(step) = read {
                return step;
            }
        }
        // Only a read of a local asks for the function itself.
        let code = self.code;
        let function = || code.function(position.frame.function);
        match (path_body.base, path_body.steps) {
            (PathBase::This { .. }, []) if mode == FetchMode::Read => {
                return self.fetch_this(&position, destination);
            }
            (
                PathBase::Register(register),
                steps @ ([PathStep::Index(_)] | [PathStep::Index(_), PathStep::Index(_)]),
            ) if (!function().dynamic_scope || register.index() >= function().locals.len())
                && let Some(Some(Value::Array(array))) = self
                    .registers
                    .stored_at(position.frame.base() + register.index())
                && let Some(value) = self.read_short_indices(
                    position,
                    array,
                    steps,
                    matches!(mode, FetchMode::Quiet | FetchMode::Isset | FetchMode::Empty),
                ) =>
            {
                return self.store_path_read::<GUARDED>(position, destination, mode, value);
            }
            (PathBase::Register(register), [])
                if matches!(mode, FetchMode::Quiet | FetchMode::Isset | FetchMode::Empty) =>
            {
                // A quiet local followed by a null test and a clear only
                // needs the discriminant. Do not retain the local for that test.
                if !function().dynamic_scope
                    && mode != FetchMode::Empty
                    && let Some(next) = self.test_local_null(position, register, destination)
                {
                    return Step::Done(next);
                }
                let Some(value) = self.quiet_local(position, register, function()) else {
                    return Step::Slow;
                };
                return self.store_path_read::<GUARDED>(position, destination, mode, value);
            }
            _ => {}
        }
        if mode != FetchMode::Destructure
            && let Some(value) =
                self.read_property_elements(position, path, path_body, mode != FetchMode::Read)
        {
            return self.store_path_read::<GUARDED>(position, destination, mode, value);
        }
        // `$this->values[$object]` of a `WeakMap`, which the read above
        // declines: tried once it has, so that the read stays as it is.
        if self.classes.has_dimensions
            && mode != FetchMode::Destructure
            && let Some(step) = self.fetch_native_elements::<GUARDED>(
                position,
                destination,
                (path, mode != FetchMode::Read),
            )
        {
            return step;
        }
        match self.further_step::<GUARDED>(instruction, &position) {
            Step::Slow if self.classes.has_dimensions => {
                self.enter_offset_path(position, destination, (path, mode))
            }
            done => done,
        }
    }

    /// Consume only the taken edge's clear. A coalesce whose value
    /// survives the branch must still materialize the result.
    #[inline]
    fn test_local_null(&self, position: Position, register: Reg, dst: Reg) -> Option<usize> {
        let base = position.frame.base();
        let operand = self.registers.slot_at(base + register.index());
        let value = operand.as_deref()?.as_ref().unwrap_or(&Value::Null);
        if value.is_reference()
            || self
                .registers
                .slot_at(base + dst.index())
                .as_deref()?
                .is_some()
        {
            return None;
        }
        let code = self.code.instructions(position.frame.function);
        let (next, clear) = null_successor(code, position.ip, dst, value)?;
        clear.then_some(next + 1)
    }

    /// Read one or two dimensions without materializing the intermediate
    /// array. Validate both keys before taking a quiet missing-key shortcut.
    #[inline]
    fn read_short_indices(
        &self,
        position: Position,
        root: &phera_value::PhpArray,
        steps: &[PathStep],
        quiet: bool,
    ) -> Option<Value> {
        let base = position.frame.base();
        let (array, key) = match steps {
            [PathStep::Index(key)] => (root, self.registers.array_key_at(base + key.index())?),
            [PathStep::Index(first), PathStep::Index(second)] => {
                let key = self.registers.array_key_at(base + second.index())?;
                match self.registers.array_key_at(base + first.index())?.get(root) {
                    Some(Value::Array(inner)) => (inner.as_ref(), key),
                    None if quiet => return Some(Value::Null),
                    _ => return None,
                }
            }
            _ => return None,
        };
        match key.get(array) {
            Some(value) => Some(value.try_deref().ok()?.clone()),
            None if quiet => Some(Value::Null),
            None => None,
        }
    }

    /// The element that a `[Property, Index, ..]` path names, through the
    /// path's property site; `None` when the fast read does not apply.
    #[inline(always)]
    fn read_property_elements(
        &mut self,
        position: Position,
        path: PathId,
        path_body: PathView<'_>,
        quiet: bool,
    ) -> Option<Value> {
        let function = position.frame.function;
        let [PathStep::Property(_), indices @ ..] = path_body.steps else {
            return None;
        };
        if indices.is_empty() || indices.len() >= MAX_CHAIN_STEPS {
            return None;
        }
        let site_cell = self.prop_site(function, path)?;
        let object = self.property_object(position, path_body.base)?;
        let address = SiteRecord::address(&object.class);
        let expected = self.fast_frame_scope(position.frame) | PropSite::PROP_READABLE;
        let mut cached = site_cell.get();
        if cached.class != address
            || (cached.scope_flags & (PropSite::SCOPE_MASK | PropSite::PROP_READABLE)) != expected
        {
            // A site already filled for this class and scope that is not
            // readable directly (a hook, a native property) stays slow.
            if cached.class == address
                && (cached.scope_flags & PropSite::SCOPE_MASK) == (expected & PropSite::SCOPE_MASK)
            {
                return None;
            }
            let scope = self.caller_scope_index(position);
            cached = self.fill_prop_site(function, path, object, scope)?;
            if cached.class != address
                || (cached.scope_flags & (PropSite::SCOPE_MASK | PropSite::PROP_READABLE))
                    != expected
            {
                return None;
            }
        }
        if self.classes.has_lazy_objects && object.lazy().is_some() {
            return None;
        }
        let quiet_null = quiet && (cached.scope_flags & PropSite::PROP_QUIET_NULL) != 0;
        object
            .with_properties(|properties| {
                match properties.slot_entry_fast(cached.slot as usize)? {
                    Some(root) => self.walk_array_indices(position, root, indices, quiet),
                    None => quiet_null.then_some(Value::Null),
                }
            })
            .flatten()
    }

    /// The object that `body`, path `path`, starts from and the site of its
    /// first step, a declared property that a plain write can change: not
    /// readonly, hooked, or of a lazy object. `cell` is the path's site,
    /// filled if need be.
    #[inline(always)]
    pub(super) fn writable_site(
        &self,
        position: Position,
        (path, cell): (PathId, &PropSiteCell),
        body: &phera_bytecode::Path,
    ) -> Option<(&Shared<Object>, PropSite)> {
        let object = self.property_object(position, body.base)?;
        let address = SiteRecord::address(&object.class);
        let expected = self.fast_frame_scope(position.frame) | PropSite::PROP_WRITABLE;
        let hit = |site: PropSite| {
            site.class == address
                && (site.scope_flags & (PropSite::SCOPE_MASK | PropSite::PROP_WRITABLE)) == expected
        };
        let mut site = cell.get();
        if !hit(site) {
            let scope = self.caller_scope_index(position);
            site = self.fill_prop_site(position.frame.function, path, object, scope)?;
            if !hit(site) {
                return None;
            }
        }
        if self.classes.has_lazy_objects && object.lazy().is_some() {
            return None;
        }
        Some((object, site))
    }

    /// `Fetch` in read mode of a property or chained property/index path.
    #[inline(never)]
    pub(super) fn fetch_property<const GUARDED: bool>(
        &mut self,
        position: Position,
        destination: Reg,
        path: PathId,
    ) -> Step {
        let Some(body) = self
            .code
            .function(position.frame.function)
            .paths
            .get(path.index())
        else {
            return Step::Slow;
        };
        // A computed name cannot have a fixed property site. Check the
        // dynamic magic target before resolving the same name as a plain
        // read. A miss still needs the ordinary visibility and hook checks.
        if matches!(body.steps.as_slice(), [PathStep::DynamicProperty(_)])
            && let Some(step) = self.enter_magic_get(position, destination, path)
        {
            return step;
        }
        let Some(value) = self.read_path_steps(position, body, false) else {
            return self.read_magic_or_slow(position, destination, path);
        };
        let slots = &mut self.registers.tail_mut(position.frame.base());
        match store::<GUARDED, _>(slots, destination, value) {
            ScalarStep::Complete | ScalarStep::Released => Step::Done(position.ip),
            ScalarStep::Fallback => Step::Slow,
        }
    }

    /// `Fetch` of a property or chained property/index path in a quiet mode
    /// (`??`, `isset`, `empty`).
    #[inline(never)]
    pub(super) fn fetch_property_quietly<const GUARDED: bool>(
        &mut self,
        position: Position,
        destination: Reg,
        (path, mode): (PathId, FetchMode),
    ) -> Step {
        let Some(value) = self.read_path_fast(position, path, true) else {
            return self.quiet_magic_or_slow::<GUARDED>(position, destination, (path, mode));
        };
        let slots = &mut self.registers.tail_mut(position.frame.base());
        match store::<GUARDED, _>(slots, destination, value) {
            ScalarStep::Complete | ScalarStep::Released => Step::Done(position.ip),
            ScalarStep::Fallback => Step::Slow,
        }
    }

    /// `AssignPath`, or with `result` `AssignPathFromLocal`, of a value to
    /// a declared or plain dynamic property (single or chained: `$this->x = $v`,
    /// `$this->a->b = $v`, `$obj->$name = $v`).
    #[inline(never)]
    pub(super) fn assign_property<const GUARDED: bool>(
        &mut self,
        position: Position,
        path: PathId,
        (source, result): (Reg, Option<Reg>),
    ) -> Step {
        let body = self.code.function(position.frame.function);
        let Some(path_body) = body.paths.get(path.index()) else {
            return Step::Slow;
        };
        let Some((last_step, prefix)) = path_body.steps.split_last() else {
            return Step::Slow;
        };
        if !matches!(
            *last_step,
            PathStep::Property(_) | PathStep::DynamicProperty(_)
        ) {
            return Step::Slow;
        }
        let base = position.frame.base();
        // Once the property is written, the value must be stored.
        if result.is_some_and(|result| {
            self.registers
                .one(base + result.index())
                .as_slice()
                .is_empty()
        }) {
            return Step::Slow;
        }
        let mut value = match self.registers.one(base + source.index()).as_slice() {
            [Some(Value::Reference(_))] => return Step::Slow,
            [Some(value)] => Some(crate::fast::duplicate(value)),
            _ => return Step::Slow,
        };
        let result_value = result.map(|_| crate::fast::duplicate(value.as_ref().unwrap()));
        let scope = self.caller_scope_index(position);
        let written = match *last_step {
            PathStep::Property(last_name) => {
                if prefix.is_empty() {
                    let Some(object) = self.property_object(position, path_body.base) else {
                        return Step::Slow;
                    };
                    self.write_declared_or_dynamic_prop(
                        position, object, last_name, scope, &mut value,
                    )
                } else {
                    let Some(object) =
                        self.resolve_target_object(position, path_body.base, prefix, scope)
                    else {
                        return Step::Slow;
                    };
                    self.write_declared_or_dynamic_prop(
                        position, &object, last_name, scope, &mut value,
                    )
                }
            }
            PathStep::DynamicProperty(name_reg) => {
                if prefix.is_empty() {
                    let Some(object) = self.property_object(position, path_body.base) else {
                        return Step::Slow;
                    };
                    self.write_dynamic_name_prop(position, object, name_reg, scope, &mut value)
                } else {
                    let Some(object) =
                        self.resolve_target_object(position, path_body.base, prefix, scope)
                    else {
                        return Step::Slow;
                    };
                    self.write_dynamic_name_prop(position, &object, name_reg, scope, &mut value)
                }
            }
            _ => return Step::Slow,
        };
        if !written {
            return Step::Slow;
        }
        if let (Some(result), Some(result_value)) = (result, result_value) {
            // If int->float widening occurred, `value` is None and the slot holds
            // the widened float; preserve exact PHP semantics by using the widened
            // value if present (only float-widened int differs from result_value).
            let stored = match value {
                Some(widened) => widened,
                None => result_value,
            };
            let _ = store::<GUARDED, _>(&mut self.registers.tail_mut(base), result, stored);
        } else if let Some(widened) = value {
            self.replace_operand(position, source, widened);
        }
        Step::Done(position.ip)
    }

    /// Write a declared property via [`PropertyTable`] (including `readonly`
    /// first-time init, asymmetric `set_visibility`, lossless `int->float`
    /// widening, and class-typed object assignments), or a plain dynamic property.
    #[inline(always)]
    fn write_declared_or_dynamic_prop(
        &self,
        position: Position,
        object: &Object,
        name: NameId,
        scope: Option<ClassIndex>,
        value: &mut Option<Value>,
    ) -> bool {
        if self.classes.has_lazy_objects && object.lazy().is_some() {
            return false;
        }
        let Some(class) = object.class.as_any().downcast_ref::<Class>() else {
            return false;
        };
        let table = class.property_table();
        let key = self.code.unit_prop_key(position.frame.function, name);
        let Some(packed) = table
            .resolve(key, scope)
            .filter(|packed| packed.visible_to(scope, self.classes))
        else {
            return self.write_dynamic_prop_named(position, object, name, scope, value);
        };
        self.write_packed_prop(object, table, packed, scope, value)
    }

    #[inline(always)]
    fn write_packed_prop(
        &self,
        object: &Object,
        table: &crate::classes::property_table::PropertyTable,
        packed: PackedProp,
        scope: Option<ClassIndex>,
        value: &mut Option<Value>,
    ) -> bool {
        let writer = PropertyWriter {
            classes: self.classes,
            states: self.class_states,
        };
        writer.write(object, (table, packed), scope, value)
    }

    /// Cold fallback for writing an undeclared dynamic property on `stdClass`
    /// or any `#[AllowDynamicProperties]` class without `__set`.
    #[cold]
    #[inline(never)]
    fn write_dynamic_prop_named(
        &self,
        position: Position,
        object: &Object,
        name: NameId,
        scope: Option<ClassIndex>,
        value: &mut Option<Value>,
    ) -> bool {
        if self.classes.has_lazy_objects && object.lazy().is_some() {
            return false;
        }
        let Some(class) = object.class.as_any().downcast_ref::<Class>() else {
            return false;
        };
        let table = class.property_table();
        if !table.allows_dynamic_write() {
            return false;
        }
        let key = self.code.unit_prop_key(position.frame.function, name);
        if table.resolve(key, scope).is_some() {
            return false;
        }
        let Some(name_str) = self
            .code
            .unit(position.frame.function)
            .names
            .get(name.index())
        else {
            return false;
        };
        if name_str.starts_with('\0') {
            return false;
        }
        let Some(key) = self
            .code
            .cache(position.frame.function)
            .names
            .get(name.index())
        else {
            return false;
        };
        write_dynamic_key(object, key.key.clone(), value)
    }

    /// Cold handler for `$obj->$name = $value` (`PathStep::DynamicProperty`).
    #[cold]
    #[inline(never)]
    fn write_dynamic_name_prop(
        &self,
        position: Position,
        object: &Object,
        name_reg: Reg,
        scope: Option<ClassIndex>,
        value: &mut Option<Value>,
    ) -> bool {
        if self.classes.has_lazy_objects && object.lazy().is_some() {
            return false;
        }
        let Some((name_str, array_key)) = self.dynamic_prop_name(position, name_reg) else {
            return false;
        };
        let Some(class) = object.class.as_any().downcast_ref::<Class>() else {
            return false;
        };
        let table = class.property_table();
        if table.has_native_props() {
            return false;
        }
        let scope_name = scope.map(|s| self.classes.class(s).name.as_str());
        if let Some(slot_idx) = class.instance_property_named(name_str, scope_name) {
            let Some(packed) = table.by_slot(slot_idx) else {
                return false;
            };
            if !packed.visible_to(scope, self.classes) {
                return false;
            }
            return self.write_packed_prop(object, table, packed, scope, value);
        }
        if !table.allows_dynamic_write() {
            return false;
        }
        write_dynamic_key(object, array_key, value)
    }

    /// `$this->values[$object] = $value` of a `WeakMap` property, single or
    /// chained.
    pub(super) fn write_native_property_element(
        &self,
        position: Position,
        path: &phera_bytecode::Path,
        value: Value,
    ) -> Option<Value> {
        let steps = path.steps.as_slice();
        let property = steps
            .iter()
            .rposition(|step| matches!(step, PathStep::Property(_)))?;
        let PathStep::Property(name) = *steps.get(property)? else {
            return None;
        };
        let below = steps.get(property + 1..)?;
        let scope = self.caller_scope_index(position);
        let holder =
            self.resolve_target_object(position, path.base, steps.get(..property)?, scope)?;
        self.write_native_elements(position, &holder, name, below, value)
    }

    /// `IncDecPath` of one declared integer property (single or chained).
    #[inline(never)]
    pub(super) fn increment_property<const GUARDED: bool>(
        &mut self,
        position: Position,
        (mode, destination): (IncDec, Reg),
        path: PathId,
    ) -> Step {
        let slot_reg = position.frame.base() + destination.index();
        match self.registers.one(slot_reg).as_slice() {
            [_] => {}
            _ => return Step::Slow,
        }
        let body = self.code.function(position.frame.function);
        let Some(path_body) = body.paths.get(path.index()) else {
            return Step::Slow;
        };
        let Some((PathStep::Property(last_name), prefix)) = path_body.steps.split_last() else {
            return Step::Slow;
        };
        let scope = self.caller_scope_index(position);
        let owned_target;
        let target: &Object = if prefix.is_empty() {
            let Some(object) = self.property_object(position, path_body.base) else {
                return Step::Slow;
            };
            object
        } else {
            let Some(object) = self.resolve_target_object(position, path_body.base, prefix, scope)
            else {
                return Step::Slow;
            };
            owned_target = object;
            &owned_target
        };
        let Some((_, packed)) = self.resolve_prop(position, target, *last_name, scope) else {
            return Step::Slow;
        };
        if !packed.is_plain_writable() || !packed.allows_int() {
            return Step::Slow;
        }
        let prop_slot = packed.slot();
        let Some(value) = target
            .update(|properties| {
                properties.layout()?;
                let Some(Value::Int(slot)) = properties.slot_mut(prop_slot) else {
                    return None;
                };
                let old = *slot;
                let delta = if matches!(mode, IncDec::PreIncrement | IncDec::PostIncrement) {
                    1
                } else {
                    -1
                };
                let new = old.checked_add(delta)?;
                *slot = new;
                Some(Value::Int(
                    if matches!(mode, IncDec::PostIncrement | IncDec::PostDecrement) {
                        old
                    } else {
                        new
                    },
                ))
            })
            .flatten()
        else {
            return Step::Slow;
        };
        let slots = &mut self.registers.tail_mut(position.frame.base());
        match store::<GUARDED, _>(slots, destination, value) {
            ScalarStep::Complete | ScalarStep::Released => Step::Done(position.ip),
            ScalarStep::Fallback => Step::Slow,
        }
    }

    /// The object a property path starts from.
    #[inline(always)]
    pub(super) fn property_object(
        &self,
        position: Position,
        base: PathBase,
    ) -> Option<&Shared<Object>> {
        match base {
            PathBase::This { .. } => {
                if position.frame.kind() == CallKind::Function {
                    return None;
                }
                match self.registers.stored_at(position.frame.base() - 1) {
                    Some(Some(Value::Object(object))) => Some(object),
                    _ => None,
                }
            }
            PathBase::Register(register) => {
                match self
                    .registers
                    .stored_at(position.frame.base() + register.index())
                {
                    Some(Some(Value::Object(object))) => Some(object),
                    _ => None,
                }
            }
            _ => None,
        }
    }
}

/// What assigning a declared property takes.
pub(crate) struct PropertyWriter<'a> {
    pub(crate) classes: &'a crate::classes::ClassTable,
    pub(crate) states: &'a crate::classes::class_state::ClassStates,
}

impl PropertyWriter<'_> {
    /// Assigns the declared property `key` as code in `scope` does, when
    /// that takes no conversion, hook or error.
    pub(crate) fn write_declared(
        self,
        object: &Object,
        key: phera_bytecode::name_keys::PropKey,
        scope: Option<ClassIndex>,
        value: &mut Option<Value>,
    ) -> bool {
        let Some(class) = object.class.as_any().downcast_ref::<Class>() else {
            return false;
        };
        let table = class.property_table();
        table
            .resolve(key, scope)
            .filter(|packed| packed.visible_to(scope, self.classes))
            .is_some_and(|packed| self.write(object, (table, packed), scope, value))
    }

    /// Apply visibility, type, and readonly checks for a resolved [`PackedProp`]
    /// and move `value` directly into `object`'s property slot (zero second clone).
    #[inline(always)]
    fn write(
        &self,
        object: &Object,
        (table, packed): (&crate::classes::property_table::PropertyTable, PackedProp),
        scope: Option<ClassIndex>,
        value: &mut Option<Value>,
    ) -> bool {
        if !packed.is_direct_assignable() {
            return false;
        }
        if packed.has_set_visibility() && !packed.set_visible_to(scope, self.classes) {
            return false;
        }
        let Some(current) = value.as_mut() else {
            return false;
        };
        let mut widened_float = None;
        let type_ok = if packed.allows_type(crate::types::own_type(current)) {
            true
        } else if let Value::Int(integer) = *current
            && packed.allows_type(TypeMask::FLOAT)
        {
            let float = Value::Float(integer as f64);
            *current = float.clone();
            widened_float = Some(float);
            true
        } else if packed.has_class_type()
            && let Value::Object(val_obj) = current
            && let Some(val_class) = val_obj.class.as_any().downcast_ref::<Class>()
            && table.allows_object_class(packed.slot(), val_class, self.classes)
        {
            true
        } else {
            false
        };
        if !type_ok {
            return false;
        }
        let ok = if packed.is_readonly() {
            table.fills_missing_directly()
                && !self.states.clone_scopes.covers(object)
                && write_readonly_init_direct(object, packed.slot(), value)
        } else {
            write_slot_direct(object, packed.slot(), value, table.fills_missing_directly())
        };
        if ok && let Some(float) = widened_float {
            *value = Some(float);
        }
        ok
    }
}

/// A property no class declares, of an object without `__get`.
#[cold]
#[inline(never)]
pub(crate) fn read_dynamic_property(
    code: &crate::code_table::CodeTable,
    (function, name): (crate::code_table::FunctionIndex, NameId),
    object: &Object,
    table: &crate::classes::property_table::PropertyTable,
    quiet: bool,
) -> Option<Value> {
    if !table.allows_dynamic_read()
        || code
            .unit(function)
            .names
            .get(name.index())?
            .starts_with('\0')
    {
        return None;
    }
    let key = code.cache(function).names.get(name.index())?;
    read_dynamic_key(object, &key.key, quiet)
}

/// `$object->{$name}` of an object that is not lazy, read by `scope`. `None`
/// for anything but a plain read.
pub(crate) fn read_computed_property(
    (classes, scope): (&ClassTable, Option<ClassIndex>),
    object: &Object,
    (name, key): (&str, &ArrayKey),
    quiet: bool,
) -> Option<Value> {
    let class = object.class.as_any().downcast_ref::<Class>()?;
    let table = class.property_table();
    let scope_name = scope.map(|scope| classes.class(scope).name.as_str());
    let Some(slot) = class.instance_property_named(name, scope_name) else {
        if !table.allows_dynamic_read() {
            return None;
        }
        return read_dynamic_key(object, key, quiet);
    };
    let packed = table.by_slot(slot)?;
    if !packed.visible_to(scope, classes) || !packed.is_plain_readable() {
        return None;
    }
    let found = object.with_properties(|properties| {
        properties.layout()?;
        Some(properties.slot(packed.slot()).map(|v| v.deref().clone()))
    })??;
    match found {
        Some(value) => Some(value),
        None if quiet && table.quiet_null_when_missing() => Some(Value::Null),
        None => None,
    }
}

/// Moves `value` into a declared property's slot, or says `false` so that
/// the general path does it: for a reference in the slot, and for an empty
/// slot unless `fill_missing` (see `PropertyTable::fills_missing_directly`).
#[inline(always)]
pub(crate) fn write_slot_direct(
    object: &Object,
    slot: usize,
    value: &mut Option<Value>,
    fill_missing: bool,
) -> bool {
    object
        .update(|properties| {
            properties.layout()?;
            match properties.slot_mut(slot) {
                Some(destination) => {
                    if destination.is_reference()
                        && !crate::typed_references::dissolve_property(object, destination)
                    {
                        return Some(false);
                    }
                    if let Some(moved) = value.take() {
                        *destination = moved;
                        Some(true)
                    } else {
                        Some(false)
                    }
                }
                None if fill_missing => {
                    if let Some(moved) = value.take() {
                        properties.set_slot(slot, moved);
                        Some(true)
                    } else {
                        Some(false)
                    }
                }
                None => Some(false),
            }
        })
        .flatten()
        .unwrap_or(false)
}

/// Initializes an uninitialized `readonly` property slot; returns `false` if
/// already initialized so the VM handles the error or `__clone` reinitialization.
#[inline(always)]
fn write_readonly_init_direct(object: &Object, slot: usize, value: &mut Option<Value>) -> bool {
    object
        .update(|properties| {
            properties.layout()?;
            if properties.slot(slot).is_some() {
                return Some(false);
            }
            if let Some(moved) = value.take() {
                properties.set_slot(slot, moved);
                Some(true)
            } else {
                Some(false)
            }
        })
        .flatten()
        .unwrap_or(false)
}

#[inline]
fn read_dynamic_key(object: &Object, key: &ArrayKey, quiet: bool) -> Option<Value> {
    let found = object.with_properties(|properties| match properties.get(key) {
        Some(Value::Reference(_)) => None,
        Some(value) => Some(Some(crate::fast::duplicate(value))),
        None => Some(None),
    })??;
    match found {
        Some(value) => Some(value),
        None if quiet => Some(Value::Null),
        None => None,
    }
}

#[inline]
fn write_dynamic_key(object: &Object, key: ArrayKey, value: &mut Option<Value>) -> bool {
    object
        .update(|properties| {
            if matches!(properties.get(&key), Some(Value::Reference(_))) {
                return false;
            }
            if let Some(moved) = value.take() {
                properties.insert(key, moved);
                true
            } else {
                false
            }
        })
        .unwrap_or(false)
}

impl Machine<'_> {
    /// A quiet read is often followed by the null branch for isset or ??.
    /// The compiler can clear the index temporary between them. Only move a
    /// clear of a scalar, and only across a forward null test.
    pub(super) fn store_path_read<const GUARDED: bool>(
        &mut self,
        position: Position,
        dst: Reg,
        mode: FetchMode,
        value: Value,
    ) -> Step {
        if matches!(mode, FetchMode::Quiet | FetchMode::Isset) {
            self.store_and_test_null::<GUARDED>(position, dst, value)
        } else {
            self.store_quiet::<GUARDED>(position, dst, value)
        }
    }

    #[inline(never)]
    fn store_and_test_null<const GUARDED: bool>(
        &mut self,
        position: Position,
        dst: Reg,
        value: Value,
    ) -> Step {
        use phera_bytecode::Instruction as I;
        let code = self.code.instructions(position.frame.function);
        let mut branch = position.ip;
        let base = position.frame.base();
        let clear = match code.get(branch) {
            Some(I::Clear { reg })
                if *reg != dst
                    && matches!(
                        self.registers.slot_at(base + reg.index()).as_deref(),
                        Some(Some(
                            Value::Int(_) | Value::String(_) | Value::InternedStr(_)
                        ))
                    ) =>
            {
                branch += 1;
                Some(*reg)
            }
            _ => None,
        };
        if let Some((next, discard)) = null_successor(code, branch, dst, &value)
            && matches!(
                self.registers.slot_at(base + dst.index()).as_deref(),
                Some(None)
            )
        {
            if let Some(reg) = clear {
                drop(self.registers.take_defined(base + reg.index()));
            }
            if discard {
                return Step::Done(next + 1);
            }
            self.registers.put_fast(base + dst.index(), value);
            return Step::Done(next);
        }
        self.store_quiet::<GUARDED>(position, dst, value)
    }
}

/// A forward null test on the fetched register, and whether the selected
/// edge immediately discards its value. Back edges require work accounting.
#[inline]
fn null_successor(
    code: &[phera_bytecode::Instruction],
    branch: usize,
    dst: Reg,
    value: &Value,
) -> Option<(usize, bool)> {
    use phera_bytecode::Instruction as I;
    let test @ (I::JumpIfNull {
        value: operand,
        target,
        ..
    }
    | I::JumpIfNotNull {
        value: operand,
        target,
        ..
    }) = code.get(branch)?
    else {
        return None;
    };
    if *operand != dst || target.index() <= branch {
        return None;
    }
    let next = if value.is_null() == matches!(test, I::JumpIfNull { .. }) {
        target.index()
    } else {
        branch + 1
    };
    Some((
        next,
        matches!(code.get(next), Some(I::Clear { reg }) if *reg == dst),
    ))
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use phera_extension_api::{Extension, Registry};

    async fn run_php(source: &str) -> (i32, String) {
        let mut registry = Registry::new();
        phera_ext_core::Core.register(&mut registry);
        let unit = Arc::new(phera_compiler::compile(source, "fast_props_test.php").unwrap());
        let mut vm = crate::Vm::new(Arc::new(registry));
        let status = vm.run(unit).await;
        (status, String::from_utf8_lossy(&vm.output).into_owned())
    }

    #[tokio::test]
    async fn readonly_asymmetric_dynamic_and_nested_array_fast_paths() {
        let source = r#"<?php
readonly class Product {
    public function __construct(
        public int $id,
        public float $price,
    ) {}
}
$p = new Product(7, 12);
echo $p->id, ':', gettype($p->price), ':', $p->price, "\n";
try {
    $p->id = 9;
    echo "FAIL\n";
} catch (Error $e) {
    echo "RO_ERR\n";
}

class Holder {
    public private(set) int $count = 0;
    public float $ratio = 0.0;
    public array $nested = [];
    public function bump(): void {
        $this->count = 5;
        $v = 3;
        $r = ($this->ratio = $v);
        echo gettype($r), ':', gettype($this->ratio), ':', $r, "\n";
        $this->nested['a']['b'] = 42;
        $this->nested['list'][] = 99;
    }
}
$h = new Holder();
$h->bump();
echo $h->count, ':', $h->nested['a']['b'], ':', $h->nested['list'][0], "\n";
try {
    $h->count = 10;
    echo "FAIL2\n";
} catch (Error $e) {
    echo "ASYM_ERR\n";
}

#[\AllowDynamicProperties]
class Bag {
    public int $fixed = 1;
}
$bag = new Bag();
$bag->dyn = 'hi';
$k1 = 'fixed';
$k2 = 'dyn';
$k3 = 'fresh';
$bag->$k1 = 2;
$bag->$k3 = 'ok';
echo $bag->$k1, ':', $bag->$k2, ':', $bag->$k3, ':', ($bag->missing ?? 'null'), "\n";

$arr = [];
$arr['x']['y'] = 11;
$arr['z'][] = 22;
echo $arr['x']['y'], ':', $arr['z'][0], "\n";
"#;
        let (status, out) = run_php(source).await;
        assert_eq!(status, 0, "output: {out}");
        assert_eq!(
            out,
            "7:double:12\nRO_ERR\ndouble:double:3\n5:42:99\nASYM_ERR\n2:hi:ok:null\n11:22\n"
        );
    }
}
