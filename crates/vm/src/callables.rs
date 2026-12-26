//! Every evaluated callback uses one resolver before argument binding or native dispatch.

use crate::{
    Vm,
    calls::call_state::Callee,
    classes::{ClassTable, Invocation},
};
use phera_extension_api::NativeError;
use phera_value::{ArrayKey, Value};
use std::rc::Rc;

/// Direct invocation rejects legacy relative method names that callback APIs still accept.
#[derive(Clone, Copy)]
pub(crate) enum CallableUse<'a> {
    Direct,
    FirstClass,
    Callback,
    /// A callback whose argument was checked before: PHP keeps what it found
    /// then, so the deprecation of a relative name is not reported again.
    Checked,
    Type(Option<&'a crate::classes::MethodContext>),
}

impl CallableUse<'_> {
    pub(crate) fn allows_callback_syntax(self) -> bool {
        matches!(self, Self::Callback | Self::Checked | Self::Type(_))
    }
}

/// A successful is_callable() query only needs the declaration. Leave
/// allocation of the call context until the method is actually bound.
pub(crate) struct ArrayMethod<'a> {
    class: &'a crate::classes::Class,
    method: &'a Rc<crate::classes::Method>,
    receiver: Option<&'a Rc<phera_value::Object>>,
}

fn mark_dynamic_callee(callee: &mut Callee) {
    if matches!(
        callee.argument_binding,
        crate::calls::callback_binding::ArgumentBinding::Caller
    ) {
        callee.argument_binding = crate::calls::callback_binding::ArgumentBinding::Dynamic;
    }
}

impl Vm {
    /// Strings name functions or static methods; arrays bind an object or name a class.
    pub(crate) fn resolve_callable(&mut self, value: &Value) -> Result<Callee, NativeError> {
        self.resolve_callable_for(value, CallableUse::Callback)
    }

    /// The callback of a built-in function, whose parameter has checked it.
    pub(crate) fn resolve_checked_callable(
        &mut self,
        value: &Value,
    ) -> Result<Callee, NativeError> {
        self.resolve_callable_for(value, CallableUse::Checked)
    }

    /// Calling syntax selects the visibility and legacy callback rules before argument evaluation.
    pub(crate) fn resolve_callable_for(
        &mut self,
        value: &Value,
        usage: CallableUse<'_>,
    ) -> Result<Callee, NativeError> {
        let outer = std::mem::replace(&mut self.resolving_callback, usage.allows_callback_syntax());
        let callee = self.resolve_callable_value(value, usage);
        self.resolving_callback = outer;
        callee
    }

    fn resolve_callable_value(
        &mut self,
        value: &Value,
        usage: CallableUse<'_>,
    ) -> Result<Callee, NativeError> {
        let held = value.deref();
        let mut callee = match &*held {
            Value::Object(object) => self.resolve_callable_object(object, usage)?,
            name @ (Value::InternedStr(_) | Value::String(_)) => {
                let bytes = name.as_str_bytes().expect("checked string");
                if let Some(callee) = self.function_table.resolved(bytes) {
                    return Ok(callee);
                }
                let written = String::from_utf8_lossy(bytes);
                if let Some((class, method)) = written.rsplit_once("::") {
                    self.prepare_callable_class(class, method, usage)?;
                    self.take_resolved_callable()?
                } else {
                    let mut callee = self.resolve_callee(&written)?;
                    mark_dynamic_callee(&mut callee);
                    let owned = name.to_php_string().expect("checked string");
                    self.function_table.cache_resolution(&owned, &callee);
                    return Ok(callee);
                }
            }
            Value::Array(array) => self.resolve_callable_array(array, usage)?,
            _ => {
                return Err(NativeError::error(format!(
                    "Value of type {} is not callable",
                    value.type_name()
                )));
            }
        };
        mark_dynamic_callee(&mut callee);
        Ok(callee)
    }

    /// Closures reuse their saved visibility; __invoke is PHP's public callable entry point.
    fn resolve_callable_object(
        &mut self,
        object: &Rc<phera_value::Object>,
        usage: CallableUse<'_>,
    ) -> Result<Callee, NativeError> {
        if object.class.name() == "Closure" {
            let native = object.native.borrow();
            let state = native
                .as_ref()
                .and_then(|state| state.downcast_ref::<crate::closures::ClosureState>())
                .ok_or_else(|| internal_error!("closure callable"))?;
            let bound_function = state.context.is_some()
                && matches!(
                    state.callee.target,
                    crate::calls::call_state::CallTarget::User { .. }
                );
            if state.origin == crate::closures::ClosureOrigin::Callable
                && !matches!(usage, CallableUse::FirstClass)
                && !bound_function
            {
                return Ok((*state.callee).clone());
            }
            Ok(Callee {
                argument_binding: crate::calls::callback_binding::ArgumentBinding::Caller,
                name: state.callee.name.clone(),
                parameters: state.callee.parameters.clone(),
                target: crate::calls::call_state::CallTarget::Closure(object.clone()),
            })
        } else {
            let class = self
                .classes
                .for_object(object)
                .ok_or_else(|| internal_error!("invokable class"))?;
            let method = class
                .magic
                .as_ref()
                .and_then(|magic| magic.invoke.clone())
                .ok_or_else(|| {
                    NativeError::error(format!(
                        "Object of type {} is not callable",
                        class.display_name()
                    ))
                })?;
            let scope = self
                .classes
                .get(&method.declaring)
                .ok_or_else(|| internal_error!("invokable scope"))?;
            let resolved = crate::classes::method_lookup::ResolvedMethod { method, scope };
            self.prepare_resolved_method(
                class,
                Some(object.clone()),
                resolved,
                Invocation::Method,
            )?;
            self.take_resolved_callable()
        }
    }

    /// A public PHP method on a linked class needs no prepared call just to
    /// take it apart again. Preserve lexical private shadowing. Legacy names,
    /// traits, magic methods and implicit receivers use normal resolution.
    #[inline(never)]
    pub(crate) fn array_method<'a>(
        &'a self,
        array: &'a phera_value::PhpArray,
    ) -> Option<ArrayMethod<'a>> {
        array_method_in(&self.classes, self.running_scope(), array)
    }

    /// The public method written in PHP that `name` means on `class` here.
    fn public_user_method<'a>(
        &'a self,
        class: &'a crate::classes::Class,
        name: &str,
    ) -> Option<&'a Rc<crate::classes::Method>> {
        public_user_method_in(class, self.running_scope(), name)
    }

    /// The class whose code is running.
    fn running_scope(&self) -> Option<&crate::classes::Class> {
        self.current()
            .and_then(|frame| frame.scope())
            .map(Rc::as_ref)
    }

    /// Whether the callable string `"$class::$method"` names a public static
    /// method written in PHP of a class the request already has, so that
    /// resolving it runs no autoloader and says nothing.
    pub(crate) fn is_static_callback(&self, class: &str, method: &str) -> bool {
        crate::callable_classes::relative_scope(class).is_none()
            && self
                .classes
                .get_ref(class)
                .and_then(|class| self.public_user_method(class, method))
                .is_some_and(|method| method.is_static)
    }

    fn public_array_method(&self, array: &phera_value::PhpArray) -> Option<Callee> {
        let ArrayMethod {
            class,
            method,
            receiver,
        } = self.array_method(array)?;
        let class = self.classes.numbered(class.index.number())?;
        let scope = crate::classes::method_lookup::declaring_class(&class, method)?;
        let called = match receiver {
            None => self.receiver_class(&class).unwrap_or(class),
            Some(_) => class,
        };
        Some(self.reflection_callee(called, scope, method.clone(), receiver.cloned()))
    }

    /// Array structure errors precede method lookup, regardless of the callback API.
    fn resolve_callable_array(
        &mut self,
        array: &phera_value::PhpArray,
        usage: CallableUse<'_>,
    ) -> Result<Callee, NativeError> {
        if matches!(usage, CallableUse::Callback | CallableUse::Checked)
            && let Some(callee) = self.public_array_method(array)
        {
            return Ok(callee);
        }
        if array.len() != 2 {
            return Err(NativeError::error(
                "Array callback must have exactly two elements",
            ));
        }
        let target = array
            .get(&ArrayKey::Int(0))
            .ok_or_else(|| NativeError::error("Array callback has to contain indices 0 and 1"))?;
        let method = array
            .get(&ArrayKey::Int(1))
            .ok_or_else(|| NativeError::error("Array callback has to contain indices 0 and 1"))?;
        if !matches!(&*target.deref(), Value::Object(_)) && target.deref().str_ref().is_none() {
            return Err(NativeError::error(
                "First array member is not a valid class name or object",
            ));
        }
        let method_deref = method.deref();
        let Some(method) = method_deref.str_ref() else {
            return Err(NativeError::error(
                "Second array member is not a valid method",
            ));
        };
        let method = String::from_utf8_lossy(method.as_bytes());
        match &*target.deref() {
            Value::InternedStr(_) | Value::String(_) => {
                let class = target.deref();
                let class = class.as_str_bytes().expect("checked string");
                self.prepare_callable_class(&String::from_utf8_lossy(class), &method, usage)?;
            }
            Value::Object(object) => {
                let class = self
                    .classes
                    .get(object.class.name())
                    .ok_or_else(|| internal_error!("callback class"))?;
                self.prepare_callback_method(class, Some(object.clone()), &method, usage)?;
            }
            _ => {
                return Err(NativeError::error(
                    "First array member is not a valid class name or object",
                ));
            }
        }
        self.take_resolved_callable()
    }

    /// Take back the call that resolving a method prepared, as a callee.
    pub(crate) fn take_resolved_callable(&mut self) -> Result<Callee, NativeError> {
        self.take_prepared_callee()
    }

    /// Abandon the innermost prepared call and return its callee: `f(...)`
    /// makes a closure of it instead of calling it.
    pub(crate) fn take_prepared_callee(&mut self) -> Result<Callee, NativeError> {
        let (call, details) = self.call_stack.pop_call()?;
        let callee = match (call.callee, details.and_then(|details| details.callee)) {
            (crate::calls::prepared_call::PreparedCallee::Php(function), _) => {
                self.php_callee(function, &call)
            }
            (_, Some(callee)) => Ok(callee),
            (_, None) => Err(internal_error!("prepared callee")),
        };
        self.registers.truncate(call.start());
        callee
    }
}

impl Vm {
    /// PHP's callback APIs retain deprecated parent-qualified array callbacks in 8.5.
    pub(crate) fn prepare_callback_method(
        &mut self,
        class: Rc<crate::classes::Class>,
        receiver: Option<Rc<phera_value::Object>>,
        name: &str,
        usage: CallableUse<'_>,
    ) -> Result<(), NativeError> {
        let Some((qualifier, method)) = name
            .split_once("::")
            .filter(|_| usage.allows_callback_syntax())
        else {
            return self.prepare_array_callback(class, receiver, name, usage);
        };
        let relative = crate::callable_classes::relative_scope(qualifier);
        let caller = self.current().and_then(|frame| frame.called());
        let target = match relative {
            Some("parent") => class.parent.clone(),
            Some("self") => Some(class.clone()),
            Some(_) => caller.clone(),
            None => self.classes.get(qualifier),
        }
        .ok_or_else(|| {
            NativeError::error(match relative {
                Some("parent") => {
                    "Cannot access \"parent\" when current class scope has no parent".to_owned()
                }
                Some(name) => format!("Cannot access \"{name}\" when no class scope is active"),
                None => format!("Class \"{qualifier}\" not found"),
            })
        })?;
        if !class.derives_from_index(target.index) {
            return Err(NativeError::error(format!(
                "Class {} is not a subclass of {}",
                class.name, target.name
            )));
        }
        if !matches!(usage, CallableUse::Checked) {
            self.diagnostic(
                "Deprecated",
                format!(
                    "Callables of the form [\"{}\", \"{name}\"] are deprecated",
                    class.display_name()
                ),
            );
        }
        // Only a relative name keeps the class the caller was called with, as
        // `parent::m()` does. A method of an object is called on its class.
        let called = match &receiver {
            Some(_) => Some(class),
            None => caller
                .filter(|called| relative.is_some() && called.derives_from_index(target.index)),
        };
        self.prepare_array_callback(target, receiver, method, usage)?;
        match called {
            Some(called) => self.forward_callback_class(called),
            None => Ok(()),
        }
    }

    fn prepare_array_callback(
        &mut self,
        class: Rc<crate::classes::Class>,
        receiver: Option<Rc<phera_value::Object>>,
        name: &str,
        usage: CallableUse<'_>,
    ) -> Result<(), NativeError> {
        if let CallableUse::Type(context) = usage {
            use crate::classes::magic_calls::MethodSyntax;
            let syntax = if receiver.is_some() {
                MethodSyntax::Instance
            } else {
                MethodSyntax::Static
            };
            return self.prepare_typed_callback(
                class,
                receiver,
                name,
                syntax,
                context.map(|context| &context.scope),
            );
        }
        self.prepare_method(class, receiver, name, Invocation::Method)
    }
}

/// Whether `value` is `[$object, 'method']` or `['Class', 'method']` for a
/// public method written in PHP, or `[$closure, '__invoke']`: a `callable`
/// type takes it, wherever it is declared. Finding that out runs no autoloader and says nothing. `false`
/// for every other callable, which the general check resolves.
///
/// ```php
/// function listen(callable $listener): void {}
/// listen([$subscriber, 'onRequest']);   // answered here
/// listen([$subscriber, 'parent::run']); // deprecated: the general check
/// ```
pub(crate) fn is_public_method_pair(classes: &ClassTable, value: &Value) -> bool {
    // A private method of the scope that asks may hide the public one, and
    // that scope may call it, so the answer needs no scope.
    let Value::Array(array) = value else {
        return false;
    };
    array_method_in(classes, None, array).is_some() || is_closure_pair(array)
}

/// `[$closure, '__invoke']`.
fn is_closure_pair(array: &phera_value::PhpArray) -> bool {
    array.len() == 2
        && matches!(array.get(&ArrayKey::Int(0)),
            Some(Value::Object(object)) if object.class.name() == "Closure")
        && array
            .get(&ArrayKey::Int(1))
            .and_then(Value::as_str_bytes)
            .is_some_and(|name| name.eq_ignore_ascii_case(b"__invoke"))
}

/// The method that the callable array `array` names for code in class `scope`.
fn array_method_in<'a>(
    classes: &'a ClassTable,
    scope: Option<&'a crate::classes::Class>,
    array: &'a phera_value::PhpArray,
) -> Option<ArrayMethod<'a>> {
    if array.len() != 2 {
        return None;
    }
    let target = array.get(&ArrayKey::Int(0))?;
    let name = std::str::from_utf8(array.get(&ArrayKey::Int(1))?.as_str_bytes()?).ok()?;
    if name.contains(':') {
        return None;
    }
    let (class, receiver) = match target {
        Value::Object(object) => (classes.borrow_for_object(object)?, Some(object)),
        other => {
            let name = std::str::from_utf8(other.as_str_bytes()?).ok()?;
            if crate::callable_classes::relative_scope(name).is_some() {
                return None;
            }
            (classes.get_ref(name)?.as_ref(), None)
        }
    };
    let method = public_user_method_in(class, scope, name)?;
    (method.is_static || receiver.is_some()).then_some(ArrayMethod {
        class,
        method,
        receiver,
    })
}

/// The public method written in PHP that `name` means on `class` for code in
/// class `scope`.
fn public_user_method_in<'a>(
    class: &'a crate::classes::Class,
    scope: Option<&'a crate::classes::Class>,
    name: &str,
) -> Option<&'a Rc<crate::classes::Method>> {
    if class.kind == phera_bytecode::ClassKind::Trait {
        return None;
    }
    let mut buffer = [0; 64];
    let lower = crate::class_member_queries::lowercase_method(name, &mut buffer)?;
    let method = crate::classes::method_lookup::instance_method(class, lower, scope)?;
    (method.visibility == phera_bytecode::Visibility::Public
        && !method.is_abstract
        && matches!(method.body, crate::classes::MethodBody::User(_)))
    .then_some(method)
}
