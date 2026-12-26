//! `Post::LIMIT`, read in the interpreter loop when the constant is ready.
//!
//! ```php
//! $type = ClassMetadata::GENERATOR_TYPE_NONE;  // FetchNamedClassConstant
//! ```
//!
//! This is the ready path of `Vm::fetch_named_class_constant`:
//! - the class the source names is found by its symbol's name key;
//! - the constant is public and not deprecated;
//! - the class is not an enum;
//! - its value is known: a native constant's, a literal's
//!   (`const LIMIT = 10;`), or one this request has already evaluated.
//!
//! Then the value is read through borrows and stored. Every other case
//! (the first read, which evaluates the initializer; a protected or private
//! constant; an enum case; a deprecation; an undeclared class) goes to the
//! VM's handler ([`Step::Slow`]).

use phera_bytecode::{ClassKind, NameId, PropKey, Reg, SymbolId};
use phera_value::Value;

use crate::calls::execution_loop::{Machine, Position, Step};
use crate::classes::Class;
use crate::classes::class::{ConstantInitializer, ConstantState};
use crate::fast::{ScalarStep, store};

impl Machine<'_> {
    /// `FetchNamedClassConstant`, when the constant is ready (including
    /// `self::`, `static::`, `parent::`, private/protected constants in scope,
    /// and validated backed enums).
    pub(super) fn fetch_named_class_constant<const GUARDED: bool>(
        &mut self,
        position: Position,
        destination: Reg,
        (class, name): (SymbolId, NameId),
    ) -> Step {
        let Some(value) = self.ready_named_class_constant(position, class, name) else {
            return Step::Slow;
        };
        let slots = &mut self.registers.tail_mut(position.frame.base());
        match store::<GUARDED, _>(slots, destination, value) {
            ScalarStep::Complete | ScalarStep::Released => Step::Done(position.ip),
            ScalarStep::Fallback => Step::Slow,
        }
    }

    /// `FetchClassConstant` (`$object::CONST`, `$class::CONST`, `$object::class`).
    pub(super) fn fetch_class_constant<const GUARDED: bool>(
        &mut self,
        position: Position,
        destination: Reg,
        (class_reg, name): (Reg, NameId),
    ) -> Step {
        let Some(value) = self.ready_class_constant(position, class_reg, name) else {
            return Step::Slow;
        };
        let slots = &mut self.registers.tail_mut(position.frame.base());
        match store::<GUARDED, _>(slots, destination, value) {
            ScalarStep::Complete | ScalarStep::Released => Step::Done(position.ip),
            ScalarStep::Fallback => Step::Slow,
        }
    }

    fn ready_class_constant(
        &self,
        position: Position,
        class_reg: Reg,
        name: NameId,
    ) -> Option<Value> {
        let function = position.frame.function;
        let name_str = self.code.unit(function).names.get(name.index())?;
        let slot = position.frame.base() + class_reg.index();
        let operand = self.registers.one(slot);
        let [Some(target)] = operand.as_slice() else {
            return None;
        };
        let target = target.deref();
        if name_str.eq_ignore_ascii_case("class") {
            let Value::Object(object) = &*target else {
                return None;
            };
            return if let Some(linked) = object.class.as_any().downcast_ref::<Class>() {
                Some(linked.name_value.clone())
            } else {
                Some(Value::from(object.class.name()))
            };
        }
        let linked = match &*target {
            Value::Object(object) => object.class.as_any().downcast_ref::<Class>()?,
            Value::InternedStr(class_name) => match self.context_class_named(class_name) {
                Some(class) => class,
                None => {
                    let class_name = std::str::from_utf8(class_name.as_bytes()).ok()?;
                    self.classes.get_ref(class_name)?.as_ref()
                }
            },
            Value::String(class_name) => {
                let class_name = std::str::from_utf8(class_name.as_bytes()).ok()?;
                self.classes.get_ref(class_name)?.as_ref()
            }
            _ => return None,
        };
        let prop_key = self.code.unit_prop_key(function, name);
        self.read_linked_constant(self.caller_scope_index(position), linked, prop_key)
    }

    /// The running frame's called class or class scope, when `name` is
    /// that class's own interned name: `static::CONST` and `self::CONST`
    /// reach this through `FetchClassName`, which stores exactly that
    /// string. An interned string is the only one with its bytes, so the
    /// same address is the same name, found without hashing it.
    #[inline]
    fn context_class_named(&self, name: &'static phera_value::InternedStr) -> Option<&Class> {
        let named = |class: &Class| matches!(&class.name_value, Value::InternedStr(own) if std::ptr::eq(*own, name));
        let context = self.current_context()?;
        if let Some(index) = context.called_index() {
            let called = self.classes.class(index);
            if named(called) {
                return Some(called);
            }
        }
        let scope = context.scope()?;
        named(scope).then_some(scope.as_ref())
    }

    fn ready_named_class_constant(
        &self,
        position: Position,
        class: SymbolId,
        name: NameId,
    ) -> Option<Value> {
        let function = position.frame.function;
        let prop_key = self.code.unit_prop_key(function, name);
        if let Some(linked) = self.code.unit_symbol_class(function, class, self.classes) {
            return self.read_linked_constant(self.caller_scope_index(position), linked, prop_key);
        }
        let written = &self.code.unit(function).symbols.get(class.index())?.written;
        match written.as_str() {
            "self" => {
                let scope = self.caller_scope(position)?;
                self.read_linked_constant(self.caller_scope_index(position), scope, prop_key)
            }
            "parent" => {
                let parent = self.caller_scope(position)?.parent.as_deref()?;
                self.read_linked_constant(self.caller_scope_index(position), parent, prop_key)
            }
            "static" => {
                let called = self.current_context()?.called()?;
                self.read_linked_constant(self.caller_scope_index(position), &called, prop_key)
            }
            _ => None,
        }
    }

    /// `Foo::BAR`, `self::BAR`, `parent::BAR` or `static::BAR` of a direct
    /// form (`crate::native_aot::direct`) running as `function`, whose class
    /// scope is `scope` and called class `called`: the ready value, as
    /// [`Self::fetch_named_class_constant`] reads it, or `None`.
    pub(crate) fn direct_named_class_constant(
        &self,
        function: crate::code_table::FunctionIndex,
        (class, name): (SymbolId, NameId),
        scope: Option<crate::classes::ClassIndex>,
        called: Option<crate::classes::ClassIndex>,
    ) -> Option<Value> {
        let prop_key = self.code.unit_prop_key(function, name);
        if let Some(linked) = self.code.unit_symbol_class(function, class, self.classes) {
            return self.read_linked_constant(scope, linked, prop_key);
        }
        let written = &self.code.unit(function).symbols.get(class.index())?.written;
        let linked: &Class = match written.as_str() {
            "self" => self.classes.class(scope?),
            "parent" => self.classes.class(scope?).parent.as_deref()?,
            "static" => self.classes.class(called?),
            _ => return None,
        };
        self.read_linked_constant(scope, linked, prop_key)
    }

    /// `static::BAR`, `$class::BAR` or `$object::BAR` of a direct form
    /// running as `function` (scope `scope`, called class `called`), with
    /// the class value `target` already computed: the ready value, as
    /// [`Self::fetch_class_constant`] reads it, or `None` (a class not
    /// declared yet restarts: the canonical read autoloads it).
    pub(crate) fn direct_class_constant_of(
        &self,
        function: crate::code_table::FunctionIndex,
        target: &Value,
        name: NameId,
        (scope, called): (
            Option<crate::classes::ClassIndex>,
            Option<crate::classes::ClassIndex>,
        ),
    ) -> Option<Value> {
        let name_str = self.code.unit(function).names.get(name.index())?;
        if name_str.eq_ignore_ascii_case("class") {
            let Value::Object(object) = target else {
                return None;
            };
            return if let Some(linked) = object.class.as_any().downcast_ref::<Class>() {
                Some(linked.name_value.clone())
            } else {
                Some(Value::from(object.class.name()))
            };
        }
        let linked: &Class = match target {
            Value::Object(object) => object.class.as_any().downcast_ref::<Class>()?,
            Value::InternedStr(class_name) => {
                let own = [called, scope]
                    .into_iter()
                    .flatten()
                    .map(|index| self.classes.class(index))
                    .find(|class| {
                        matches!(&class.name_value, Value::InternedStr(own) if std::ptr::eq(*own, *class_name))
                    });
                match own {
                    Some(class) => class,
                    None => {
                        let class_name = std::str::from_utf8(class_name.as_bytes()).ok()?;
                        self.classes.get_ref(class_name)?.as_ref()
                    }
                }
            }
            Value::String(class_name) => {
                let class_name = std::str::from_utf8(class_name.as_bytes()).ok()?;
                self.classes.get_ref(class_name)?.as_ref()
            }
            _ => return None,
        };
        let prop_key = self.code.unit_prop_key(function, name);
        self.read_linked_constant(scope, linked, prop_key)
    }

    #[inline]
    pub(super) fn read_linked_constant(
        &self,
        scope: Option<crate::classes::ClassIndex>,
        linked: &Class,
        key: PropKey,
    ) -> Option<Value> {
        let reader = ConstantReader {
            classes: self.classes,
            states: self.class_states,
            cases: self.enum_cases,
        };
        reader.read(scope, linked, key)
    }
}

/// What reading an evaluated class constant takes.
pub(crate) struct ConstantReader<'a> {
    pub(crate) classes: &'a crate::classes::ClassTable,
    pub(crate) states: &'a crate::classes::class_state::ClassStates,
    pub(crate) cases: &'a crate::classes::enums::EnumCases,
}

impl ConstantReader<'_> {
    /// The constant's value, when it is ready, visible and not deprecated.
    #[inline]
    pub(crate) fn read(
        self,
        scope: Option<crate::classes::ClassIndex>,
        linked: &Class,
        key: PropKey,
    ) -> Option<Value> {
        if linked.kind == ClassKind::Trait {
            return None;
        }
        let entry = linked.constant_table().get(key)?;
        let constant = &entry.constant;
        if constant.deprecated.is_some() || !entry.visible_to(scope, self.classes) {
            return None;
        }
        match &constant.initializer {
            ConstantInitializer::EnumCase {
                slot: Some(slot), ..
            } => match self.states.constant(*slot) {
                ConstantState::Ready(value) => Some(value.clone()),
                _ => None,
            },
            _ if self.cases.needs_backing(linked) => None,
            ConstantInitializer::Value(value) => Some(value.clone()),
            ConstantInitializer::Compiled { slot, .. } => match self.states.constant(*slot) {
                ConstantState::Ready(value) => Some(value.clone()),
                _ => None,
            },
            ConstantInitializer::EnumCase { slot: None, .. } => None,
        }
    }
}
