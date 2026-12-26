//! Reads of a static property, in the interpreter loop.
//!
//! ```php
//! return static::$instance;                   // Fetch, Read
//! $alias = self::$aliases[$name] ?? null;     // Fetch, Quiet
//! if (isset(Facade::$resolved[$key])) { ... } // Fetch, Isset
//! ```
//!
//! Resolves the target class (`Post::`, `self::`, `static::`, `parent::`)
//! directly against its flat [`StaticPropTable`] indexed by case-sensitive
//! [`PropKey`], with zero per-instruction site cache, zero `RefCell` borrows,
//! and borrowed [`KeyRef`](phera_value::KeyRef) lookups for up to [`MOST_KEYS`] index steps.
//!
//! Everything else goes to the VM ([`Step::Slow`]):
//! - an undeclared class or property, a trait's own static (which deprecates),
//!   a visibility violation, or an uninitialized static slot;
//! - a missing element in a plain read, which warns;
//! - a level that is not an array, or a PHP reference on the way;
//! - a key that is not an integer or a string.

use phera_bytecode::name_keys::{key_parent, key_self, key_static};
use phera_bytecode::{FetchMode, PathBase, PathId, Reg, Step as PathStep};
use phera_value::Value;

use crate::calls::execution_loop::{Machine, Position, Step};
use crate::element_writes::MOST_KEYS;
use crate::unit_caches::PropSite;

impl Machine<'_> {
    /// `Fetch` of a static property, or of an element of one, in `mode`.
    pub(super) fn fetch_static<const GUARDED: bool>(
        &mut self,
        position: Position,
        destination: Reg,
        (path, mode): (PathId, FetchMode),
    ) -> Step {
        let Some(body) = self
            .code
            .function(position.frame.function)
            .paths
            .get(path.index())
        else {
            return Step::Slow;
        };
        self.fetch_static_path::<GUARDED>(position, destination, body, mode)
    }

    /// The path dispatcher already resolved the path id.
    pub(super) fn fetch_static_path<const GUARDED: bool>(
        &mut self,
        position: Position,
        destination: Reg,
        body: &phera_bytecode::Path,
        mode: FetchMode,
    ) -> Step {
        let value = match (self.static_value(position, body), mode) {
            (Some(Some(value)), _) => value,
            (Some(None), FetchMode::Quiet | FetchMode::Isset | FetchMode::Empty) => Value::Null,
            _ => return Step::Slow,
        };
        self.store_path_read::<GUARDED>(position, destination, mode, value)
    }

    /// Remembers in the site of path `path`, `body`, which static property it
    /// starts from, for the steps of the innermost loop. Not of
    /// `static::$name`, which each called class answers.
    pub(super) fn fill_static_site(
        &mut self,
        position: Position,
        path: PathId,
        body: &phera_bytecode::Path,
    ) {
        let PathBase::NamedStaticProperty { class, .. } = body.base else {
            return;
        };
        let function = position.frame.function;
        if self.code.unit_symbol_key(function, class) == key_static() {
            return;
        }
        let scope = self.caller_scope_index(position);
        let bits = PropSite::scope_bits(scope);
        let Some(cell) = self.prop_sites_of(function).get(path.index()) else {
            return;
        };
        let known = cell.get();
        if (known.class == PropSite::STATIC && known.scope_flags & PropSite::SCOPE_MASK == bits)
            || (scope.is_some() && bits == PropSite::NO_SCOPE)
        {
            return;
        }
        if let Some(packed) = self.static_slot(function, body, scope, || None)
            && let Ok(slot) = u16::try_from(packed.slot().0)
        {
            cell.set(PropSite {
                class: PropSite::STATIC,
                scope_flags: bits | PropSite::PROP_READABLE,
                slot,
                type_mask: packed.direct_types(),
            });
            let class = self
                .static_class(function, body, scope, || None)
                .map(|class| class.index);
            self.code
                .cache(function)
                .note_classes(self.classes, class.into_iter().chain(scope));
        }
    }

    /// The value `path` names: `Some(None)` when a key on the way is
    /// missing, `None` for a path this does not take.
    pub(super) fn static_value(
        &self,
        position: Position,
        body: &phera_bytecode::Path,
    ) -> Option<Option<Value>> {
        let function = position.frame.function;
        self.with_static_property(
            function,
            body,
            self.caller_scope_index(position),
            || self.current_context()?.called_index(),
            |value| {
                if body.steps.is_empty() {
                    return Some(Some(value.clone()));
                }
                let Value::Array(array) = value else {
                    return None;
                };
                let (last, levels) = body.steps.split_last()?;
                let mut current = &**array;
                for step in levels {
                    let PathStep::Index(register) = *step else {
                        return None;
                    };
                    let key = self.array_key_ref(position, register)?;
                    current = match key.get(current) {
                        Some(Value::Array(inner)) => inner,
                        None => return Some(None),
                        Some(_) => return None,
                    };
                }
                let PathStep::Index(last_register) = *last else {
                    return None;
                };
                let last_key = self.array_key_ref(position, last_register)?;
                match last_key.get(current) {
                    Some(Value::Reference(_)) => None,
                    found => Some(found.cloned()),
                }
            },
        )
    }

    /// Borrow the current request's initialized slot for the complete read.
    /// The called class is needed only for a late-bound static property.
    pub(crate) fn with_static_property<T>(
        &self,
        function: crate::code_table::FunctionIndex,
        path: &phera_bytecode::Path,
        scope: Option<crate::classes::ClassIndex>,
        called: impl FnOnce() -> Option<crate::classes::ClassIndex>,
        read: impl FnOnce(&Value) -> Option<T>,
    ) -> Option<T> {
        let packed = self.static_slot(function, path, scope, called)?;
        let storage = self.class_states.existing_slot(packed.slot())?;
        if !storage.initialized.get() || !storage.value_initialized.get() {
            return None;
        }
        let cell = storage.reference.try_borrow().ok()?;
        let value = cell.try_borrow().ok()?;
        if value.is_reference() {
            return None;
        }
        read(&value)
    }

    /// A whole-slot assignment to an already initialized, unaliased
    /// static property.
    pub(super) fn write_static(
        &mut self,
        position: Position,
        path: PathId,
        src: Reg,
    ) -> Option<Step> {
        let function = position.frame.function;
        let id = path;
        let path = self.code.function(function).paths.get(path.index())?;
        self.fill_static_site(position, id, path);
        let (PathBase::NamedStaticProperty { scratch, .. }, []) =
            (path.base, path.steps.as_slice())
        else {
            return None;
        };
        let packed = self.static_slot(function, path, self.caller_scope_index(position), || {
            self.current_context()?.called_index()
        })?;
        let storage = self.class_states.existing_slot(packed.slot())?;
        if !storage.initialized.get() || !storage.value_initialized.get() {
            return None;
        }
        let base = position.frame.base();
        let value = self.registers.stored_at(base + src.index())?.as_ref()?;
        if !packed.accepts_write(crate::types::own_type(value)) {
            return None;
        }
        let value = value.clone();
        let cell = storage.reference.try_borrow().ok()?;
        // The VM's handlers keep the cell here for the length of one
        // instruction. Nothing reads it later.
        let scratch = base + scratch.index();
        if let Some(Some(Value::Reference(held))) = self.registers.stored_at(scratch)
            && std::rc::Rc::ptr_eq(held, &cell)
        {
            drop(self.registers.take(scratch));
        }
        if std::rc::Rc::strong_count(&cell) != 1 {
            return None;
        }
        let mut current = cell.try_borrow_mut().ok()?;
        if current.is_reference() {
            return None;
        }
        let replaced = std::mem::replace(&mut *current, value);
        drop(current);
        drop(replaced);
        Some(Step::Done(position.ip))
    }

    pub(super) fn static_slot(
        &self,
        function: crate::code_table::FunctionIndex,
        path: &phera_bytecode::Path,
        scope: Option<crate::classes::ClassIndex>,
        called: impl FnOnce() -> Option<crate::classes::ClassIndex>,
    ) -> Option<crate::classes::property_table::PackedStaticProp> {
        let PathBase::NamedStaticProperty { name, .. } = path.base else {
            return None;
        };
        if path.steps.len() > MOST_KEYS {
            return None;
        }
        let packed = self
            .static_class(function, path, scope, called)?
            .static_prop_table()
            .get(self.code.unit_prop_key(function, name))?;
        if !packed.visible_to(scope, self.classes) {
            return None;
        }
        Some(packed)
    }

    /// The class that `path`, a static property, names. Not a trait: using
    /// its own static is deprecated.
    pub(super) fn static_class(
        &self,
        function: crate::code_table::FunctionIndex,
        path: &phera_bytecode::Path,
        scope: Option<crate::classes::ClassIndex>,
        called: impl FnOnce() -> Option<crate::classes::ClassIndex>,
    ) -> Option<&crate::classes::Class> {
        let PathBase::NamedStaticProperty { class, .. } = path.base else {
            return None;
        };
        let key = self.code.unit_symbol_key(function, class);
        let target = if !key.is_relative() {
            self.code
                .unit_symbol_class(function, class, self.classes)?
                .as_ref()
        } else if key == key_self() {
            self.classes.class(scope?).as_ref()
        } else if key == key_parent() {
            self.classes.class(scope?).parent.as_deref()?
        } else {
            self.classes.class(called()?).as_ref()
        };
        (target.kind != phera_bytecode::ClassKind::Trait).then_some(target)
    }
}
