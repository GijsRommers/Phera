//! `ReflectionMethod::invoke()` invokes the selected declaration, including private methods.

use phera_value::Shared;
use std::rc::Rc;

use phera_bytecode::{Instruction as I, TypeMask};
use phera_extension_api::reflection::{FunctionTarget, MemberInfo};
use phera_extension_api::{NativeError, NativeResult};
use phera_value::{ArrayKey, Object, PhpArray, Value};

use crate::Vm;
use crate::calls::call_state::{CallTarget, Callee};
use crate::classes::{Class, Method, MethodBody};
use crate::closures::{ClosureOrigin, ClosureState};
use crate::code_table::FunctionIndex;

use super::construction::{INLINE, Inputs, literal, literal_arguments};
use super::exception;

pub(super) fn closure_invoke_receiver(
    receiver: Option<Shared<Object>>,
) -> Result<Shared<Object>, NativeError> {
    let object = receiver.ok_or_else(|| {
        exception("Trying to invoke non static method Closure::__invoke() without an object")
    })?;
    if !object.class.is_instance_of("Closure") {
        return Err(exception(
            "Given object is not an instance of the class this method was declared in",
        ));
    }
    Ok(object)
}

impl Vm {
    /// Only a side-effect-free return can skip callback entry. Resolution
    /// has already checked the reflected declaration and receiver. Keep
    /// every call requiring a conversion, reference or diagnostic intact.
    pub(super) fn reflected_return(&mut self, callee: &Callee, args: &PhpArray) -> Option<Value> {
        let CallTarget::Method { method, context } = &callee.target else {
            return None;
        };
        let MethodBody::User(function) = method.body else {
            return None;
        };
        let code = self.code.instructions(function);
        if (code.len() > 3 && !matches!(code.first(), Some(I::ReceiveDefault { .. })))
            || !matches!(
                code,
                [I::ReturnNull] | [.., I::Return { .. }, I::ReturnNull]
            )
            || self.debugger.is_some()
            || self.refuse_next_call
            || self.tracking_prefix()
            || self.destructors_due()
            || !self.error_handlers.pending.is_empty()
            || self.check_frame_limit().is_err()
            || self.has_no_room()
            || context
                .receiver
                .as_ref()
                .is_some_and(|object| object.lazy().is_some())
        {
            return None;
        }
        let mut defaults = [const { Value::Null }; INLINE];
        let (values, instructions) = literal_arguments(
            &self.code,
            &self.classes,
            function,
            Inputs::Bound(phera_extension_api::reflection::ConstructionArguments::Array(args)),
            &mut defaults,
        )?;
        let returns = self.code.facts(function).return_mask;
        let argument = |reg: phera_bytecode::Reg| values.get(reg.index()).copied().flatten();
        let result = match instructions {
            [I::ReturnNull] => {
                return returns
                    .is_none_or(|mask| mask.intersects(TypeMask::VOID))
                    .then_some(Value::Null);
            }
            [I::Return { src }, I::ReturnNull] => argument(*src)?.duplicate(),
            [load, I::Return { src }, I::ReturnNull] => match *load {
                I::BinaryInt { op, lhs, rhs, dst } if dst == *src => {
                    crate::operators::fast_binary(op, argument(lhs)?, &Value::Int(rhs.into()))?
                }
                I::Binary { op, lhs, rhs, dst } if dst == *src => {
                    crate::operators::fast_binary(op, argument(lhs)?, argument(rhs)?)?
                }
                _ => literal(&self.code, function, load, *src)?,
            },
            _ => return None,
        };
        returns
            .is_none_or(|mask| crate::calls::fast_calls::return_fits(mask, &result))
            .then_some(result)
    }

    pub(super) fn reflection_function_callee(
        &mut self,
        target: &FunctionTarget,
        receiver: Option<Shared<Object>>,
        for_closure: bool,
    ) -> Result<Callee, NativeError> {
        let callee = match target {
            FunctionTarget::Named(name) => self.resolve_callee(name)?,
            FunctionTarget::Closure(object) => {
                let object = object
                    .upgrade()
                    .ok_or_else(|| exception("Closure is unavailable"))?;
                self.resolve_callable(&Value::Object(object))?
            }
            FunctionTarget::ClosureInvoke(_) => {
                let object = closure_invoke_receiver(receiver)?;
                self.resolve_callable(&Value::Object(object))?
            }
            FunctionTarget::Member(_)
            | FunctionTarget::Method { .. }
            | FunctionTarget::LinkedMethod { .. }
            | FunctionTarget::PropertyHook { .. } => {
                let (class, method) = self.reflection_target_method(target)?;
                let scope = if method.declaring == class.name {
                    class.clone()
                } else {
                    self.classes
                        .get(&method.declaring)
                        .ok_or_else(|| exception("Method scope does not exist"))?
                };
                if method.is_abstract && !for_closure {
                    return Err(exception(format!(
                        "Trying to invoke abstract method {}::{}()",
                        method.declaring, method.name
                    )));
                }
                let called = if method.is_static {
                    class
                } else {
                    let object = receiver.as_ref().ok_or_else(|| {
                        exception(format!(
                            "Trying to invoke non static method {}::{}() without an object",
                            method.declaring, method.name,
                        ))
                    })?;
                    self.classes.for_object(object)
                        .filter(|actual| actual.derives_from_index(scope.index))
                        .ok_or_else(|| exception("Given object is not an instance of the class this method was declared in"))?
                };
                self.reflection_callee(called, scope, method, receiver)
            }
        };
        Ok(callee)
    }

    pub(super) fn reflection_target_method(
        &self,
        target: &FunctionTarget,
    ) -> Result<(Rc<Class>, Rc<Method>), NativeError> {
        match target {
            FunctionTarget::Member(handle) => {
                let class = self
                    .classes
                    .by_number(handle.class)
                    .ok_or_else(|| internal_error!("reflected method class"))?;
                let method = class
                    .methods
                    .values()
                    .nth(handle.index as usize)
                    .ok_or_else(|| internal_error!("reflected method"))?;
                Ok((class.clone(), method.clone()))
            }
            FunctionTarget::Method { class, name } => self.reflection_method(class, name),
            FunctionTarget::LinkedMethod { class, name } => {
                let class = self
                    .classes
                    .numbered(*class)
                    .ok_or_else(|| exception("Class does not exist"))?;
                Self::reflection_linked_method(class, name)
            }
            FunctionTarget::PropertyHook { property, kind } => {
                self.reflection_hook_method(*property, *kind)
            }
            _ => Err(exception("Expected a method")),
        }
    }

    pub(super) fn reflection_method(
        &self,
        class: &str,
        name: &str,
    ) -> Result<(Rc<Class>, Rc<Method>), NativeError> {
        let class = self
            .classes
            .get(class)
            .ok_or_else(|| exception(format!("Class \"{class}\" does not exist")))?;
        Self::reflection_linked_method(class, name)
    }

    /// Select the declaration of `new ReflectionMethod($service, 'run')` from its linked class.
    fn reflection_linked_method(
        class: Rc<Class>,
        name: &str,
    ) -> Result<(Rc<Class>, Rc<Method>), NativeError> {
        let method = class
            .methods
            .get(&phera_extension_api::folded_name(name))
            .cloned()
            .ok_or_else(|| exception(format!("Method {}::{name}() does not exist", class.name)))?;
        Ok((class, method))
    }

    pub(super) fn reflection_prototype(&self, member: &MemberInfo) -> Option<MemberInfo> {
        let class = self.classes.get(&member.lookup_class)?;
        let owner = self.classes.get(&member.class)?;
        let interfaces = crate::class_listings::interfaces_in_php_order(&class);
        for candidate in interfaces {
            if let Some(prototype) = self.reflection_methods(candidate).into_iter().find(|item| {
                item.name.eq_ignore_ascii_case(&member.name) && item.class != member.class
            }) {
                return Some(prototype);
            }
        }
        let mut next = owner.parent.as_deref();
        while let Some(parent) = next {
            if let Some(prototype) = self.reflection_methods(parent).into_iter().find(|item| {
                item.name.eq_ignore_ascii_case(&member.name)
                    && item.modifiers & 4 == 0
                    && (!member.name.eq_ignore_ascii_case("__construct")
                        || item.modifiers & 64 != 0)
            }) {
                return Some(prototype);
            }
            next = parent.parent.as_deref();
        }
        None
    }

    pub(super) fn reflection_statics(&mut self, target: &FunctionTarget) -> NativeResult {
        let mut values = PhpArray::new();
        let function = match target {
            FunctionTarget::Named(name) => function_of(&self.resolve_callee(name)?.target),
            FunctionTarget::Member(_)
            | FunctionTarget::Method { .. }
            | FunctionTarget::LinkedMethod { .. }
            | FunctionTarget::PropertyHook { .. } => {
                method_function(&self.reflection_target_method(target)?.1)
            }
            FunctionTarget::ClosureInvoke(_) => None,
            FunctionTarget::Closure(object) => {
                let object = object
                    .upgrade()
                    .ok_or_else(|| exception("Closure is unavailable"))?;
                let stored = object
                    .native
                    .try_borrow()
                    .map_err(|_| exception("Closure is in use"))?;
                let closure = stored
                    .as_ref()
                    .and_then(|state| state.downcast_ref::<ClosureState>())
                    .ok_or_else(|| exception("Closure is uninitialized"))?;
                if let Some(function) = closure.user_function()
                    && closure.origin == ClosureOrigin::Lexical
                {
                    let unit = self.code.unit(function);
                    let body = self.code.function(function);
                    values = self.code.reflection_captures(function, closure);
                    let statics = closure.statics.as_ref().map(|statics| statics.borrow());
                    for (index, name) in body.statics.iter().enumerate() {
                        let value = statics
                            .as_ref()
                            .and_then(|statics| statics.get(&(index as u16)))
                            .map(|value| value.deref().clone())
                            .unwrap_or_else(|| {
                                self.code.first_static_value(function, index as u16)
                            });
                        values.insert(ArrayKey::str(unit.names[name.index()].as_str()), value);
                    }
                    return Ok(Value::from(values));
                }
                closure.user_function()
            }
        };
        if let Some(function) = function {
            let unit = self.code.unit(function);
            let body = self.code.function(function);
            for (index, name) in body.statics.iter().enumerate() {
                let key = crate::references::StaticKey {
                    function,
                    variable: index as u16,
                };
                let value = self
                    .static_variables
                    .get(&key)
                    .map(|value| value.deref().clone())
                    .unwrap_or_else(|| self.code.first_static_value(function, index as u16));
                values.insert(ArrayKey::str(unit.names[name.index()].as_str()), value);
            }
        }
        Ok(Value::from(values))
    }
}

impl crate::code_table::CodeTable {
    pub(crate) fn reflection_closure_uses(&self, target: &FunctionTarget) -> NativeResult {
        let FunctionTarget::Closure(object) = target else {
            return Ok(Value::from(PhpArray::new()));
        };
        let object = object
            .upgrade()
            .ok_or_else(|| exception("Closure is unavailable"))?;
        let storage = object
            .native
            .try_borrow()
            .map_err(|_| exception("Closure is in use"))?;
        let closure = storage
            .as_ref()
            .and_then(|state| state.downcast_ref::<ClosureState>())
            .ok_or_else(|| exception("Closure is uninitialized"))?;
        Ok(Value::from(
            closure
                .user_function()
                .map_or_else(PhpArray::new, |function| {
                    self.reflection_captures(function, closure)
                }),
        ))
    }

    pub(super) fn reflection_captures(
        &self,
        function: FunctionIndex,
        closure: &ClosureState,
    ) -> PhpArray {
        let names = &self.cache(function).names;
        let body = self.function(function);
        let captures = &closure.captures;
        if captures.iter().all(Option::is_none) {
            return PhpArray::new();
        }
        let mut values = PhpArray::with_capacity_for(captures.len(), true);
        for (name, value) in body.locals.iter().skip(body.parameters.len()).zip(captures) {
            if let Some(value) = value {
                values.insert(names[name.index()].key.clone(), value.clone());
            }
        }
        values
    }
}

pub(crate) fn function_of(target: &CallTarget) -> Option<FunctionIndex> {
    match target {
        CallTarget::User(function) => Some(*function),
        CallTarget::Method { method, .. } => method_function(method),
        _ => None,
    }
}

fn method_function(method: &Method) -> Option<FunctionIndex> {
    match method.body {
        MethodBody::User(function) => Some(function),
        _ => None,
    }
}
