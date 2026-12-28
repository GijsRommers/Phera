//! Method calls reuse argument routing and push user bodies onto the VM heap stack.

use phera_value::Shared;
use std::rc::Rc;

use phera_bytecode::{NameId, Reg, Visibility};
use phera_extension_api::NativeError;
use phera_value::{Object, Value};

use super::{
    Class, Invocation, Method, MethodContext, class::ClassOrigin, magic_calls::MethodSyntax,
};
use crate::Vm;
use crate::calls::call_state::{CallTarget, Callee};
use crate::calls::prepared_call::{CallFlags, CallKind};

impl Vm {
    /// Receiver errors precede argument evaluation, matching ordinary PHP calls.
    pub(crate) fn init_method_call<const TRACK_GENERATORS: bool>(
        &mut self,
        receiver: Reg,
        method: NameId,
    ) -> Result<(), NativeError> {
        let unit = self
            .current()
            .ok_or_else(|| internal_error!("method frame"))?
            .unit()
            .clone();
        let name = unit
            .names
            .get(method.index())
            .ok_or_else(|| internal_error!("method name"))?;
        let value = self.read_local(receiver);
        let Value::Object(object) = value else {
            return Err(NativeError::error(format!(
                "Call to a member function {name}() on {}",
                value.value_name()
            )));
        };
        let class = self
            .classes
            .for_object(&object)
            .ok_or_else(|| internal_error!("receiver class"))?;
        if TRACK_GENERATORS && class.origin == ClassOrigin::Native && class.name == "Generator" {
            self.discard_generator_temporary(receiver);
        }
        self.prepare_method(class, Some(object), name, Invocation::Method)
    }

    /// Snapshot a bound target so nested calls during argument sends cannot replace the receiver.
    pub(crate) fn prepare_method(
        &mut self,
        class: Rc<Class>,
        receiver: Option<Shared<Object>>,
        name: &str,
        invocation: Invocation,
    ) -> Result<(), NativeError> {
        if class.name == "Closure" && name.eq_ignore_ascii_case("__invoke") {
            let receiver = receiver.ok_or_else(|| {
                NativeError::error("Call to undefined method Closure::__invoke()")
            })?;
            let instruction = self
                .current()
                .and_then(|frame| frame.function().instructions.get(frame.ip()));
            let usage = match instruction {
                Some(phera_bytecode::Instruction::MakeCallable { .. }) => {
                    crate::callables::CallableUse::FirstClass
                }
                _ => crate::callables::CallableUse::Callback,
            };
            let callee = self.resolve_callable_for(&Value::Object(receiver.clone()), usage)?;
            let mut callee = callee;
            callee.name = "Closure::__invoke".into();
            callee.argument_binding = crate::calls::callback_binding::ArgumentBinding::Internal;
            self.prepare_call(callee)?;
            if let Some(call) = self.call_stack.last_call()
                && call.flags.contains(CallFlags::TRACED_INVOKE)
                && call.kind != CallKind::Closure
            {
                self.call_stack.top_named_mut()?.invoked = Some(receiver);
            }
            return Ok(());
        }
        let resolved = self.find_method(&class, name, invocation);
        if invocation == Invocation::Method {
            let syntax = if receiver.is_some() {
                MethodSyntax::Instance
            } else {
                MethodSyntax::Static
            };
            return self.prepare_method_lookup(class, receiver, name, syntax, resolved);
        }
        let Some(super::method_lookup::ResolvedMethod { method, scope }) = resolved? else {
            if invocation == Invocation::Constructor {
                let object = receiver.ok_or_else(|| internal_error!("constructor receiver"))?;
                self.prepare_constructed_object(object);
                return Ok(());
            }
            return Err(crate::unsupported_items::undefined_method(&class, name));
        };
        self.prepare_resolved_method(
            class,
            receiver,
            super::method_lookup::ResolvedMethod { method, scope },
            invocation,
        )
    }

    /// Bind a validated lookup to this call's receiver without repeating resolution.
    pub(crate) fn prepare_resolved_method(
        &mut self,
        class: Rc<Class>,
        receiver: Option<Shared<Object>>,
        resolved: super::method_lookup::ResolvedMethod,
        invocation: Invocation,
    ) -> Result<(), NativeError> {
        let super::method_lookup::ResolvedMethod { method, scope } = resolved;
        if method.is_abstract {
            return Err(NativeError::error(format!(
                "Cannot call abstract method {}::{}()",
                method.declaring, method.name
            )));
        }
        if !method.is_static && receiver.is_none() {
            return Err(NativeError::error(format!(
                "Non-static method {}::{}() cannot be called statically",
                method.declaring, method.name
            )));
        }
        let signature = method.signature(&self.code);
        let call_name = signature.name.clone();
        let parameters = signature.parameters.clone();
        let needs_receiver = !method.is_static
            || matches!(&method.body, super::class::MethodBody::Native(entry) if entry.uses_instance_receiver);
        let context = MethodContext {
            receiver: if needs_receiver { receiver } else { None },
            scope,
            called: class,
            invocation,
        };
        let callee = Callee {
            argument_binding: crate::calls::callback_binding::ArgumentBinding::Caller,
            name: call_name,
            parameters,
            target: CallTarget::Method { method, context },
        };
        self.prepare_call(callee)
    }

    /// Visibility is checked against the lexical scope, never the receiver's class alone.
    pub(crate) fn check_method_visibility(&self, method: &Method) -> Result<(), NativeError> {
        self.check_invocation_visibility(method, Invocation::Method)
    }

    pub(crate) fn check_invocation_visibility(
        &self,
        method: &Method,
        invocation: Invocation,
    ) -> Result<(), NativeError> {
        if method.visibility == Visibility::Public {
            return Ok(());
        }
        self.check_visibility_in_scope(method, invocation, self.visibility_scope())
    }

    /// The class whose private and protected methods the running code may use.
    pub(crate) fn visibility_scope(&self) -> Option<&Rc<Class>> {
        self.initializer_scope
            .as_ref()
            .and_then(|name| self.classes.get_ref(name))
            .or_else(|| self.current().and_then(|frame| frame.scope()))
    }

    /// Whether code in the class `scope` may call `method`.
    pub(crate) fn is_method_visible(&self, method: &Method, scope: Option<&Rc<Class>>) -> bool {
        self.classes.is_method_visible(method, scope)
    }

    pub(super) fn check_visibility_in_scope(
        &self,
        method: &Method,
        invocation: Invocation,
        scope: Option<&Rc<Class>>,
    ) -> Result<(), NativeError> {
        if self.is_method_visible(method, scope) {
            return Ok(());
        }
        let visibility = if method.visibility == Visibility::Private {
            "private"
        } else {
            "protected"
        };
        let from = scope
            .map(|scope| format!("scope {}", phera_value::class_display_name(&scope.name)))
            .unwrap_or_else(|| "global scope".into());
        let kind = if invocation == Invocation::Constructor {
            ""
        } else {
            "method "
        };
        Err(NativeError::error(format!(
            "Call to {visibility} {kind}{}::{}() from {from}",
            phera_value::class_display_name(&method.declaring),
            method.name
        )))
    }
}

/// A protected override keeps the visibility of its ancestor's prototype.
fn protected_prototype_applies(scope: &Class, declaring: &Class, method: &Method) -> bool {
    let name = method.name.to_ascii_lowercase();
    let mut ancestor = declaring.parent.as_ref();
    while let Some(class) = ancestor {
        if scope.derives_from_index(class.index)
            && class
                .methods
                .get(&name)
                .is_some_and(|method| method.visibility == Visibility::Protected)
        {
            return true;
        }
        ancestor = class.parent.as_ref();
    }
    false
}

impl Vm {
    /// A missing constructor still consumes arguments and returns its allocated receiver.
    pub(crate) fn prepare_constructed_object(&mut self, object: Shared<Object>) {
        let parts = (&mut self.call_stack, &mut self.registers);
        crate::calls::php_windows::push_constructed(parts, object);
    }
}

impl super::ClassTable {
    /// The lexical visibility rules shared by invocation and enumeration.
    pub(crate) fn is_method_visible(&self, method: &Method, scope: Option<&Rc<Class>>) -> bool {
        match method.visibility {
            Visibility::Public => true,
            Visibility::Private => scope.is_some_and(|scope| scope.name == method.declaring),
            Visibility::Protected => scope.is_some_and(|scope| {
                scope.name == method.declaring
                    || self.get_ref(&method.declaring).is_some_and(|declaring| {
                        scope.is_related_to(declaring)
                            || protected_prototype_applies(scope, declaring, method)
                    })
            }),
        }
    }
}
