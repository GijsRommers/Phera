//! Class constants evaluate once in their declaring scope and reject dependency cycles.

use crate::{
    Vm,
    classes::{
        Class, ConstantState, LinkedConstant,
        class::{ClassOrigin, ConstantInitializer},
        class_state::ConstantSlot,
        shared_values::{Evaluated, Sources, read_into},
    },
    initializer_tasks::{CaseLookup, ConstantLookup, Continuation, InitializerTask, Progress},
};
use phera_bytecode::{ClassKind, Reg, TypeMask, Visibility};
use phera_extension_api::{NativeError, NativeResult};
use phera_source::deprecations::ItemKind;
use phera_value::Value;
use std::rc::Rc;

/// Nested initializers finish in diagnostic order. A handler that throws
/// drops only the publications still waiting for it or a later diagnostic.
#[derive(Default)]
pub(crate) struct PendingConstants(std::collections::VecDeque<(usize, ConstantSlot, Value)>);

impl PendingConstants {
    pub(crate) fn publish(&mut self, vm: &mut Vm, index: usize) {
        while let Some((_, slot, value)) = self.0.pop_front_if(|(at, ..)| *at == index) {
            vm.class_states
                .set_constant(slot, ConstantState::Ready(value));
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum ConstantAccess {
    Read,
    Defined,
    Reflect,
}

impl Vm {
    /// Both objects and strings are valid dynamic class targets.
    pub(crate) fn class_target(&mut self, register: Reg) -> Result<String, NativeError> {
        match self.read_local(register) {
            Value::Object(object) => Ok(object.class.name().to_owned()),
            Value::InternedStr(name) => Ok(name.to_string_lossy()),
            Value::String(name) => Ok(name.to_string_lossy()),
            _ => Err(NativeError::error(
                "Class name must be a valid object or a string",
            )),
        }
    }

    pub(crate) fn fetch_dynamic_class_constant(
        &mut self,
        destination: Reg,
        class: Reg,
        name: Reg,
    ) -> Result<(), NativeError> {
        let class = self.class_target(class)?;
        let linked = self.classes.get(&class).ok_or_else(|| {
            if let Some(name) = self.read_local(name).str_ref() {
                Self::class_member_miss(&class, ItemKind::ClassConstant, &name.to_string_lossy())
            } else {
                Self::class_miss(&class, "Class")
            }
        })?;
        let name = constant_name(self.read_local(name))?;
        let value = if name.eq_ignore_ascii_case("class") {
            linked.name_value.clone()
        } else {
            self.class_constant(&class, &name)?
        };
        self.set(destination, value);
        Ok(())
    }

    /// Resolve inherited constants while retaining the scope of their original declaration.
    pub(crate) fn class_constant(&mut self, class: &str, name: &str) -> NativeResult {
        self.class_constant_with_access(class, name, ConstantAccess::Read)
    }

    pub(crate) fn class_constant_with_access(
        &mut self,
        class: &str,
        name: &str,
        access: ConstantAccess,
    ) -> NativeResult {
        let linked = self.classes.get(class);
        self.class_constant_resolved(linked, class, name, access)
    }

    /// [`Vm::class_constant_with_access`] of a class looked up already.
    pub(crate) fn class_constant_resolved(
        &mut self,
        linked: Option<Rc<crate::classes::Class>>,
        class: &str,
        name: &str,
        access: ConstantAccess,
    ) -> NativeResult {
        let (linked, constant) = self.resolve_class_constant_from(linked, class, name, access)?;
        // A linked value can return directly. The dependency stack is needed
        // only for unfinished initializers or the initial backing-table build.
        if !linked
            .as_ref()
            .is_some_and(|class| self.needs_enum_backing(class))
            && let Some(value) = self.ready_value(&constant.initializer)
        {
            let accessed = linked.as_ref().map(|class| class.name.as_str());
            self.check_constant_access((accessed, &constant), name, access)?;
            return Ok(value);
        }
        self.run_unresolved_constant(class, name, access)
    }

    #[cold]
    fn run_unresolved_constant(
        &mut self,
        class: &str,
        name: &str,
        access: ConstantAccess,
    ) -> NativeResult {
        let evaluated = self.run_initializer(InitializerTask::Constant(ConstantLookup {
            class: class.to_owned(),
            name: name.to_owned(),
            spelling: None,
            access,
        }))?;
        Ok(evaluated.value)
    }

    pub(crate) fn start_class_constant(
        &mut self,
        lookup: ConstantLookup,
    ) -> Result<Progress, NativeError> {
        let ConstantLookup {
            class,
            name,
            spelling,
            access,
        } = &lookup;
        let (linked, constant) = self.resolve_class_constant(class, name, *access)?;
        if let Some(linked) = &linked
            && self.needs_enum_backing(linked)
        {
            return Ok(Progress::Await(
                InitializerTask::ValidateEnum(linked.clone()),
                Continuation::AfterValidation(lookup, self.initializer_scope.clone()),
            ));
        }
        let accessed = linked.as_ref().map(|class| class.name.as_str());
        self.check_constant_access((accessed, &constant), name, *access)?;
        // An expression that reads the constant depends on its class too.
        let class_sources = linked
            .as_deref()
            .and_then(|linked| Self::class_sources(linked, class, &constant));
        let read = |value: &Value, sources: Option<&Sources>| Evaluated {
            value: value.clone(),
            sources: joined(class_sources.clone(), sources),
        };
        match &constant.initializer {
            ConstantInitializer::EnumCase { name, backing, .. } => {
                let class = linked.ok_or_else(|| internal_error!("unlinked enum"))?;
                Ok(Progress::Next(InitializerTask::Case(CaseLookup {
                    class,
                    name: name.clone(),
                    initializer: *backing,
                    spelling: spelling.clone(),
                })))
            }
            ConstantInitializer::Value(value) => {
                Ok(Progress::Done(read(value, Some(&Sources::default()))))
            }
            ConstantInitializer::Compiled {
                function,
                slot,
                shared,
            } => {
                let kept = shared.evaluated_now(&self.classes, &self.constants);
                match self.class_states.constant(*slot) {
                    ConstantState::Ready(value) => {
                        let sources = kept.map(|(_, sources)| sources);
                        return Ok(Progress::Done(read(value, sources)));
                    }
                    ConstantState::Evaluating => {
                        let receiver = spelling.as_deref().unwrap_or(&constant.declaring);
                        return Err(NativeError::error(format!(
                            "Cannot declare self-referencing constant {receiver}::{name}"
                        )));
                    }
                    ConstantState::Uninitialized => {}
                }
                // A containing initializer can read the same dependency twice
                // before the instruction yields to a queued warning handler.
                for (_, pending, value) in &self.error_handlers.constants.0 {
                    if pending == slot {
                        return Ok(Progress::Done(Evaluated::of_request(value.clone())));
                    }
                }
                if let Some((value, sources)) = kept {
                    // It stays this value, whatever is defined after this.
                    if !sources.last() {
                        self.class_states
                            .set_constant(*slot, ConstantState::Ready(value.clone()));
                    }
                    return Ok(Progress::Done(read(value, Some(sources))));
                }
                self.class_states
                    .set_constant(*slot, ConstantState::Evaluating);
                let initializer =
                    InitializerTask::Expression(*function, constant.declaring.clone());
                Ok(Progress::Await(
                    initializer,
                    Continuation::Constant(constant, name.to_owned(), class_sources),
                ))
            }
        }
    }

    /// What an expression that reads `constant` of `class` by `name` has as
    /// its sources for that, or `None` if it stays with this request.
    pub(crate) fn class_sources(
        class: &crate::classes::Class,
        name: &str,
        constant: &LinkedConstant,
    ) -> Option<Sources> {
        // A deprecation is reported by every request that evaluates it, the
        // cases of an enum are checked by each, and an alias is its own.
        if constant.deprecated.is_some()
            || class.kind == ClassKind::Enum
            || !class.name.eq_ignore_ascii_case(name)
        {
            return None;
        }
        let mut sources = Sources::default();
        sources.add_class(class);
        Some(sources)
    }

    /// The sources of a constant that [`Vm::ready_linked_constant`] gives
    /// the value of.
    pub(crate) fn ready_sources(
        &self,
        class: &crate::classes::Class,
        name: &str,
        key: phera_bytecode::PropKey,
    ) -> Option<Sources> {
        let constant = &class.constant_table().get(key)?.constant;
        let of_value = match &constant.initializer {
            ConstantInitializer::Value(_) => &Sources::default(),
            ConstantInitializer::Compiled { shared, .. } => {
                let kept = shared.evaluated_now(&self.classes, &self.constants);
                kept?.1
            }
            ConstantInitializer::EnumCase { .. } => return None,
        };
        joined(Self::class_sources(class, name, constant), Some(of_value))
    }

    fn resolve_class_constant(
        &self,
        class: &str,
        name: &str,
        access: ConstantAccess,
    ) -> Result<(Option<Rc<crate::classes::Class>>, Rc<LinkedConstant>), NativeError> {
        self.resolve_class_constant_from(self.classes.get(class), class, name, access)
    }

    fn resolve_class_constant_from(
        &self,
        linked: Option<Rc<crate::classes::Class>>,
        class: &str,
        name: &str,
        access: ConstantAccess,
    ) -> Result<(Option<Rc<crate::classes::Class>>, Rc<LinkedConstant>), NativeError> {
        let (display, constants) = if let Some(linked) = &linked {
            (&linked.name, &linked.constants)
        } else if let Some(pending) = self
            .initializer_class
            .as_ref()
            .filter(|pending| pending.name.eq_ignore_ascii_case(class))
        {
            (&pending.name, &pending.constants)
        } else {
            return Err(Self::class_member_miss(
                class,
                ItemKind::ClassConstant,
                name,
            ));
        };
        let constant = constants.get(name).cloned().ok_or_else(|| {
            linked
                .as_ref()
                .and_then(|class| {
                    crate::unsupported_items::omitted_native_member(
                        ItemKind::ClassConstant,
                        class,
                        name,
                    )
                })
                .unwrap_or_else(|| {
                    let display = phera_value::class_display_name(display);
                    NativeError::error(format!("Undefined constant {display}::{name}"))
                })
        })?;
        if let Some(linked) = &linked
            && linked.kind == ClassKind::Trait
            && access != ConstantAccess::Reflect
        {
            return Err(NativeError::error(format!(
                "Cannot access trait constant {display}::{name} directly"
            )));
        }
        Ok((linked, constant))
    }

    fn check_constant_access(
        &mut self,
        (accessed, constant): (Option<&str>, &LinkedConstant),
        name: &str,
        access: ConstantAccess,
    ) -> Result<(), NativeError> {
        if access != ConstantAccess::Reflect && !self.can_read_class_constant(constant) {
            let visibility = if constant.visibility == Visibility::Private {
                "private"
            } else {
                "protected"
            };
            // Named by the class it was read through: `Child::HIDDEN`.
            let class = accessed.unwrap_or(&constant.declaring);
            return Err(NativeError::error(format!(
                "Cannot access {visibility} constant {class}::{name}"
            )));
        }
        if access == ConstantAccess::Read
            && let Some(message) = &constant.deprecated
        {
            let own = self
                .classes
                .get_ref(&constant.declaring)
                .is_none_or(|class| matches!(class.origin, ClassOrigin::User));
            self.deprecation(if own { 16384 } else { 8192 }, message.clone());
        }
        Ok(())
    }

    pub(crate) fn can_read_class_constant(
        &self,
        constant: &crate::classes::LinkedConstant,
    ) -> bool {
        if self.initializer_scope.as_deref() == Some(constant.declaring.as_str()) {
            return true;
        }
        let scope = self
            .initializer_scope
            .as_ref()
            .and_then(|name| self.classes.get(name))
            .or_else(|| self.current().and_then(|frame| frame.scope().cloned()));
        match constant.visibility {
            Visibility::Public => true,
            Visibility::Private => scope.is_some_and(|scope| scope.name == constant.declaring),
            Visibility::Protected => scope.is_some_and(|scope| {
                self.classes
                    .get_ref(&constant.declaring)
                    .is_some_and(|declaring| scope.is_related_to(declaring))
            }),
        }
    }

    pub(crate) fn finish_class_constant(
        &mut self,
        constant: &LinkedConstant,
        name: &str,
        class_sources: Option<Sources>,
        Evaluated { value, sources }: Evaluated,
    ) -> Result<Evaluated, NativeError> {
        let ConstantInitializer::Compiled { slot, shared, .. } = &constant.initializer else {
            return Err(internal_error!("class constant completion"));
        };
        let result = if let Some(declaration_type) = &constant.ty {
            // `self` and `parent` are those of the class that declares the
            // constant, wherever it is read.
            let declaring = self.classes.get_ref(&constant.declaring).map(Rc::as_ref);
            let parent = declaring
                .and_then(|class| class.parent.as_ref())
                .map(|parent| parent.name.clone());
            let class = match &value {
                Value::Object(object) => object.class.as_any().downcast_ref::<Class>(),
                _ => None,
            };
            let accepted = class.map(|class| {
                crate::types::accepts_as_is(&value, declaration_type)
                    || declaration_type.mask.intersects(TypeMask::ITERABLE) && value.is_iterable()
                    || self.matches_class_declaration(class, declaration_type, declaring, None)
            });
            let actual = value.type_name();
            match accepted {
                Some(true) => Ok(value),
                Some(false) => Err(()),
                None => crate::types::coerce(
                    value,
                    declaration_type,
                    crate::types::TypeChecking::Strict,
                    self,
                )
                .map_err(drop),
            }
            .map_err(|()| {
                let written = crate::types::php_type_display(declaration_type).into_owned();
                // PHP compiles a trait before it knows the class that uses it.
                let shown = if constant.from_trait {
                    written
                } else {
                    crate::property_mutation::resolved_type_display(
                        &written,
                        &constant.declaring,
                        parent.as_deref(),
                    )
                };
                NativeError::type_error(format!(
                    "Cannot assign {actual} to class constant {}::{name} of type {shown}",
                    constant.declaring,
                ))
            })
        } else {
            Ok(value)
        };
        if let Some(index) = self.error_handlers.pending.len().checked_sub(1) {
            // Leave the slot retryable until the last handler this value
            // depends on returns. A parent expression can still warn later.
            self.class_states
                .set_constant(*slot, ConstantState::Uninitialized);
            let value = result?;
            self.error_handlers
                .constants
                .0
                .push_back((index, *slot, value.clone()));
            return Ok(Evaluated::of_request(value));
        }
        // A class that is still being linked may yet fail to be.
        let sources = sources.filter(|_| self.initializer_class.is_none());
        let state = match &result {
            Ok(value) if !shared.keep(value, sources.as_ref()) => {
                ConstantState::Ready(value.clone())
            }
            _ => ConstantState::Uninitialized,
        };
        self.class_states.set_constant(*slot, state);
        Ok(Evaluated {
            value: result?,
            sources: joined(class_sources, sources.as_ref()),
        })
    }

    pub(crate) fn cancel_class_constant(&mut self, constant: &LinkedConstant) {
        if let ConstantInitializer::Compiled { slot, .. } = &constant.initializer {
            self.class_states
                .set_constant(*slot, ConstantState::Uninitialized);
        }
    }

    /// A constant's value if it needs no evaluation, or was evaluated in
    /// this request already.
    /// The value of a constant that needs no evaluation, for the named fetch.
    pub(crate) fn ready_constant_value(&self, initializer: &ConstantInitializer) -> Option<Value> {
        self.ready_value(initializer)
    }

    fn ready_value(&self, initializer: &ConstantInitializer) -> Option<Value> {
        if let ConstantInitializer::Compiled { shared, .. } = initializer
            && let Some(value) = shared.get(&self.classes)
        {
            return Some(value.clone());
        }
        match initializer {
            ConstantInitializer::Value(value) => Some(value.clone()),
            ConstantInitializer::Compiled { slot, .. }
            | ConstantInitializer::EnumCase {
                slot: Some(slot), ..
            } => match self.class_states.constant(*slot) {
                ConstantState::Ready(value) => Some(value.clone()),
                _ => None,
            },
            ConstantInitializer::EnumCase { slot: None, .. } => None,
        }
    }
}

pub(crate) fn constant_name(name: Value) -> Result<String, NativeError> {
    match name {
        Value::InternedStr(name) => Ok(name.to_string_lossy()),
        Value::String(name) => Ok(name.to_string_lossy()),
        value => Err(NativeError::type_error(format!(
            "Cannot use value of type {} as class constant name",
            value.type_name(),
        ))),
    }
}

fn joined(mut sources: Option<Sources>, other: Option<&Sources>) -> Option<Sources> {
    read_into(&mut sources, other, "");
    sources
}
