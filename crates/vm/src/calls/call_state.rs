//! The full description of a callee: its name, its parameters and what runs.
//!
//! ```php
//! array_map('strtoupper', $words);   // a native function
//! $f = $point->move(...);            // a method, kept in a closure
//! ```
//!
//! Calls to PHP code are prepared without it (see `prepared_call`); a
//! [`Callee`] is made for everything the general path handles: native
//! functions, intrinsics, methods, callables resolved from values, and the
//! function a closure object wraps.

use phera_value::{Object, Shared};
use std::rc::Rc;

use phera_extension_api::NativeId;

use crate::classes::{Class, Invocation};
use crate::code_table::FunctionIndex;

/// A signature and target resolved once for a symbol in this request.
#[derive(Clone)]
pub(crate) struct Callee {
    pub(crate) argument_binding: crate::calls::callback_binding::ArgumentBinding,
    pub(crate) name: Rc<str>,
    pub(crate) parameters: Rc<[ParameterSpec]>,
    pub(crate) target: CallTarget,
}

thread_local! {
    static UNRESOLVED: Callee = Callee {
        argument_binding: Default::default(),
        name: "".into(),
        parameters: [].into(),
        target: CallTarget::User(FunctionIndex(u32::MAX)),
    };
}

impl Callee {
    /// What a native loop has before it knows the first method it calls.
    pub(crate) fn unresolved() -> Self {
        UNRESOLVED.with(Self::clone)
    }

    /// Turns a method that a native loop called into the same method of
    /// `object`. `false`, with nothing changed, when this is another method
    /// or one of another class.
    pub(crate) fn rebind(&mut self, object: &Shared<Object>, name: &str) -> bool {
        let CallTarget::Method { method, context } = &mut self.target else {
            return false;
        };
        let class = object.class.as_any().downcast_ref::<Class>();
        let same = class.is_some_and(|class| std::ptr::eq(class, &*context.called))
            && context.invocation == Invocation::Method
            && method.name.eq_ignore_ascii_case(name);
        if same {
            context.receiver = Some(object.clone());
        }
        same
    }

    /// Lets go of the object a method was called on, until the next
    /// [`Self::rebind`].
    pub(crate) fn release_receiver(&mut self) {
        if let CallTarget::Method { context, .. } = &mut self.target {
            context.receiver = None;
        }
    }
}

// A general call pushes its callee onto the callee stack and takes it off
// again (`CallStack::push_call`, `CallStack::pop_call`), so the record is
// kept to what a call reads: no native entry inline, no named arguments.
const _: () = assert!(std::mem::size_of::<CallTarget>() <= 40);
const _: () = assert!(std::mem::size_of::<Callee>() <= 80);

/// Named argument routing and PHP parameter binding modifiers.
#[derive(Clone)]
pub(crate) struct ParameterSpec {
    pub(crate) name: String,
    /// Immutable declared type lets Send test its mask without reopening the function table.
    pub(crate) ty: Option<phera_bytecode::Type>,
    pub(crate) by_reference: bool,
    pub(crate) requires_reference: bool,
    pub(crate) variadic: bool,
}

/// User bytecode, a native entry, or an intrinsic resolved at the call site.
#[derive(Clone)]
pub(crate) enum CallTarget {
    /// Bound methods retain lexical and called scopes throughout argument evaluation.
    Method {
        method: Rc<crate::classes::Method>,
        context: crate::classes::MethodContext,
    },
    Closure(Shared<phera_value::Object>),
    Magic(Rc<super::magic_dispatch::MagicCall>),
    /// A declared PHP function.
    User(crate::code_table::FunctionIndex),
    /// A registered native function, by its number in the registry
    /// (`Registry::function_at`): four bytes, where the entry itself is 56.
    Native(NativeId),
    Intrinsic(crate::intrinsics::Intrinsic),
}

impl ParameterSpec {
    /// User signatures are retained once, so sends need no unit or name-table lookup.
    pub(crate) fn user(
        unit: &phera_bytecode::CompiledUnit,
        parameter: &phera_bytecode::Parameter,
    ) -> Self {
        Self {
            name: unit.names[parameter.name.index()].clone(),
            ty: parameter.ty.map(|ty| unit.types[ty.index()].clone()),
            by_reference: parameter.by_reference,
            requires_reference: parameter.by_reference,
            variadic: parameter.variadic,
        }
    }

    /// Native signatures have their own coercion policy at the extension boundary.
    pub(crate) fn native(parameter: &phera_extension_api::Param) -> Self {
        Self {
            name: parameter.name.into(),
            ty: None,
            by_reference: parameter.by_ref,
            requires_reference: parameter.requires_ref(),
            variadic: parameter.variadic,
        }
    }
}
