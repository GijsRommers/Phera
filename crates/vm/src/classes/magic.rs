//! Linked magic handlers are consulted after ordinary lookup misses.
//!
//! `$object->missing()` uses the receiver's __call when it has one.

use std::rc::Rc;

use phera_bytecode::{TypeMask, Visibility};

use super::{Method, MethodBody, methods_in_order::Methods};
use crate::code_table::{CodeTable, FunctionIndex};
use crate::function_facts::FunctionShape;

/// The function of a `__call` or `__callStatic` that takes a name and a list
/// as they are: public, written in PHP, with two plain parameters.
#[cold]
pub(crate) fn plain_handler(code: &CodeTable, handler: &Method) -> Option<FunctionIndex> {
    let MethodBody::User(function) = handler.body else {
        return None;
    };
    let facts = code.facts(function);
    let masks = code.parameter_masks(function);
    let takes = |index: usize, kind: TypeMask| {
        !facts.is_typed(index) || masks.get(index).is_some_and(|mask| mask.intersects(kind))
    };
    (handler.visibility == Visibility::Public
        && facts.shape() == FunctionShape::Plain
        && facts.parameters == 2
        && facts.takes_values_only()
        && takes(0, TypeMask::STRING)
        && takes(1, TypeMask::ARRAY))
    .then_some(function)
}

/// What a call site of an instance method that `class` does not let `scope`
/// call does instead: enter the class's plain PHP `__call`, or leave the call
/// to the VM (no `__call`, one that needs more than its two arguments
/// written down, or a private method of the scope that PHP calls first).
/// Both tiers fill the same site records, so both ask this.
#[cold]
#[inline(never)]
pub(crate) fn missing_method_site(
    code: &CodeTable,
    classes: &super::ClassTable,
    class: &super::Class,
    scope: Option<&Rc<super::Class>>,
    key: phera_bytecode::NameKey,
) -> crate::unit_caches::SiteOutcome {
    use crate::unit_caches::SiteOutcome;
    if class.origin == super::class::ClassOrigin::Closure
        && key == phera_bytecode::name_keys::key("__invoke")
    {
        return SiteOutcome::Closure(crate::calls::closure_sites::ClosureSite::Invoke);
    }
    let forwards = class
        .hooks
        .as_ref()
        .is_some_and(|hooks| hooks.forward_method.is_some());
    if class.name == phera_extension_api::serialization::INCOMPLETE_CLASS
        || forwards
        || scope.is_some_and(|scope| classes.method_table(scope).private(key).is_some())
    {
        return SiteOutcome::Vm;
    }
    class
        .magic
        .as_deref()
        .and_then(|magic| magic.call.as_ref())
        .and_then(|handler| plain_handler(code, handler))
        .map_or(SiteOutcome::Vm, SiteOutcome::MagicCall)
}

/// Classes without magic methods carry only an empty option.
#[derive(Default)]
pub(crate) struct MagicMethods {
    pub(crate) call: Option<Rc<Method>>,
    pub(crate) call_static: Option<Rc<Method>>,
    pub(crate) clone: Option<Rc<Method>>,
    /// Runs when the last reference to an instance goes away; see
    /// `crate::destructors`.
    pub(crate) destruct: Option<Rc<Method>>,
    pub(crate) get: Option<Rc<Method>>,
    pub(crate) set: Option<Rc<Method>>,
    pub(crate) isset: Option<Rc<Method>>,
    pub(crate) unset: Option<Rc<Method>>,
    pub(crate) to_string: Option<Rc<Method>>,
    pub(crate) debug_info: Option<Rc<Method>>,
    pub(crate) invoke: Option<Rc<Method>>,
}

impl MagicMethods {
    pub(super) fn is_linked_magic(name: &str) -> bool {
        matches!(
            name.to_ascii_lowercase().as_str(),
            "__call"
                | "__callstatic"
                | "__clone"
                | "__destruct"
                | "__get"
                | "__set"
                | "__isset"
                | "__unset"
                | "__tostring"
                | "__debuginfo"
                | "__invoke"
        )
    }

    pub(crate) fn has_properties(&self) -> bool {
        self.get.is_some() || self.set.is_some() || self.isset.is_some() || self.unset.is_some()
    }

    pub(super) fn link(methods: &Methods) -> Option<Box<Self>> {
        let linked = Self {
            call: methods.get("__call").cloned(),
            call_static: methods.get("__callstatic").cloned(),
            clone: methods.get("__clone").cloned(),
            destruct: methods.get("__destruct").cloned(),
            get: methods.get("__get").cloned(),
            set: methods.get("__set").cloned(),
            isset: methods.get("__isset").cloned(),
            unset: methods.get("__unset").cloned(),
            to_string: methods.get("__tostring").cloned(),
            debug_info: methods.get("__debuginfo").cloned(),
            invoke: methods.get("__invoke").cloned(),
        };
        if linked.call.is_some()
            || linked.call_static.is_some()
            || linked.invoke.is_some()
            || linked.clone.is_some()
            || linked.destruct.is_some()
            || linked.debug_info.is_some()
            || linked.to_string.is_some()
            || linked.has_properties()
        {
            Some(Box::new(linked))
        } else {
            None
        }
    }
}
