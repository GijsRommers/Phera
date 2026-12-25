//! The four `ArrayAccess` methods of a class, found once at linking.
//!
//! ```php
//! class Container implements ArrayAccess { public function offsetGet($id): mixed { ... } }
//! $app['router'];      // offsetGet('router')
//! ```

use std::rc::Rc;

use foldhash::HashMap;
use phera_bytecode::Visibility;

use super::operations::{ClassOperations, NativeDimension};
use super::{Class, Method, MethodBody};
use crate::code_table::{CodeTable, FunctionIndex, FunctionShape};

/// What `$object[...]` calls on an object with `ArrayAccess`.
pub(crate) struct OffsetMethods {
    get: Option<Rc<Method>>,
    exists: Option<Rc<Method>>,
    set: Option<Rc<Method>>,
    unset: Option<Rc<Method>>,
}

impl OffsetMethods {
    /// The methods of a class with these `methods`; none for a class
    /// without `ArrayAccess`.
    pub(super) fn link(
        operations: ClassOperations,
        methods: &HashMap<String, Rc<Method>>,
    ) -> Option<Box<Self>> {
        operations.has(ClassOperations::ARRAY_ACCESS).then(|| {
            Box::new(Self {
                get: methods.get("offsetget").cloned(),
                exists: methods.get("offsetexists").cloned(),
                set: methods.get("offsetset").cloned(),
                unset: methods.get("offsetunset").cloned(),
            })
        })
    }
}

/// The method that `kind` of `$object[...]` calls on an object of `class`,
/// when the interpreter loop may enter it with the engine's arguments: a
/// public PHP method, not a generator, that takes exactly those, by value,
/// and returns by value. Anything else, and an operation the class leaves to
/// native code, is the VM's.
pub(crate) fn plain_offset_method(
    code: &CodeTable,
    class: &Class,
    kind: NativeDimension,
) -> Option<FunctionIndex> {
    if class.operations.has(kind.bit()) {
        return None;
    }
    let methods = class.offsets.as_deref()?;
    let (method, parameters) = match kind {
        NativeDimension::Get => (&methods.get, 1),
        NativeDimension::Exists => (&methods.exists, 1),
        NativeDimension::Set => (&methods.set, 2),
        NativeDimension::Unset => (&methods.unset, 1),
    };
    plain_engine_method(code, method.as_ref()?, parameters)
}

/// A method PHP itself calls, when the loop may push its frame with exactly
/// `parameters` arguments (see [`plain_offset_method`]). The arguments'
/// types are still to be checked.
pub(crate) fn plain_engine_method(
    code: &CodeTable,
    method: &Method,
    parameters: u16,
) -> Option<FunctionIndex> {
    if method.visibility != Visibility::Public || method.is_abstract || method.is_static {
        return None;
    }
    let MethodBody::User(function) = method.body else {
        return None;
    };
    let facts = code.facts(function);
    let body = code.function(function);
    (facts.shape == FunctionShape::Plain
        && facts.parameters == parameters
        && facts.takes_values_only()
        && !body.returns_reference
        && !body.is_generator)
        .then_some(function)
}
