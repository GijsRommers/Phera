//! `parent::missing()` prefers __call on the current receiver and can also
//! use the parent's __callStatic if there is no eligible instance handler.

use std::rc::Rc;

use phera_bytecode::ClassKind;
use phera_extension_api::NativeError;
use phera_value::{Object, Value};

use super::method_lookup::{ResolvedMethod, declaring_class};
use super::{Class, Invocation, MethodContext};
use crate::Vm;
use crate::calls::call_state::{CallTarget, Callee, ParameterSpec};
use crate::calls::callback_binding::ArgumentBinding;
use crate::calls::magic_dispatch::MagicCall;

thread_local! {
    /// The one variadic by-value parameter of every `__call` trampoline,
    /// shared so that dispatching one allocates no parameter list.
    static MAGIC_PARAMETERS: Rc<[ParameterSpec]> = [ParameterSpec {
        name: String::new(),
        ty: None,
        by_reference: false,
        requires_reference: false,
        variadic: true,
    }]
    .into();
}

/// `Class::method` as one shared string, built in one allocation: on the
/// stack while short, then copied into the `Rc` once.
fn qualified_name(class: &str, method: &str) -> Rc<str> {
    let mut bytes = smallvec::SmallVec::<[u8; 128]>::new();
    bytes.extend_from_slice(class.as_bytes());
    bytes.extend_from_slice(b"::");
    bytes.extend_from_slice(method.as_bytes());
    match std::str::from_utf8(&bytes) {
        Ok(joined) => Rc::from(joined),
        Err(_) => format!("{class}::{method}").into(),
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum MethodSyntax {
    Instance,
    Static,
}

struct ForwardedMethod {
    class: Rc<Class>,
    object: Rc<Object>,
    resolved: Option<ResolvedMethod>,
}

impl Vm {
    pub(crate) fn prepare_class_callback(
        &mut self,
        class: Rc<Class>,
        receiver: Option<Rc<Object>>,
        name: &str,
    ) -> Result<(), NativeError> {
        let resolved = self.find_method(&class, name, Invocation::Method);
        self.prepare_callable_method(class, receiver, name, MethodSyntax::Static, resolved)
    }

    /// Type checks supply their declaration scope explicitly, including global scope.
    pub(crate) fn prepare_typed_callback(
        &mut self,
        class: Rc<Class>,
        receiver: Option<Rc<Object>>,
        name: &str,
        syntax: MethodSyntax,
        scope: Option<&Rc<Class>>,
    ) -> Result<(), NativeError> {
        let resolved = self.find_method_in_scope(&class, name, scope);
        self.prepare_callable_method(class, receiver, name, syntax, resolved)
    }

    fn prepare_callable_method(
        &mut self,
        class: Rc<Class>,
        receiver: Option<Rc<Object>>,
        name: &str,
        syntax: MethodSyntax,
        resolved: Result<Option<ResolvedMethod>, NativeError>,
    ) -> Result<(), NativeError> {
        if syntax == MethodSyntax::Static
            && matches!(resolved, Ok(None))
            && name.eq_ignore_ascii_case("__construct")
        {
            return Err(NativeError::error(format!(
                "Call to undefined method {}::{name}()",
                class.name
            )));
        }
        self.prepare_method_lookup(class, receiver, name, syntax, resolved)
    }

    /// Normal resolution gets the first chance, including its lexical private lookup.
    pub(super) fn prepare_method_lookup(
        &mut self,
        class: Rc<Class>,
        receiver: Option<Rc<Object>>,
        name: &str,
        syntax: MethodSyntax,
        resolved: Result<Option<ResolvedMethod>, NativeError>,
    ) -> Result<(), NativeError> {
        let error = match resolved {
            Ok(Some(resolved)) => {
                return self.prepare_resolved_method(class, receiver, resolved, Invocation::Method);
            }
            Ok(None) => None,
            Err(error) => Some(error),
        };
        if let Some(object) = &receiver
            && class.name == phera_extension_api::serialization::INCOMPLETE_CLASS
        {
            return Err(NativeError::error(
                phera_extension_api::serialization::incomplete_object_message(
                    object,
                    "call a method on",
                ),
            ));
        }
        if syntax == MethodSyntax::Static && name.eq_ignore_ascii_case("__construct") {
            return Err(error.unwrap_or_else(|| NativeError::error("Cannot call constructor")));
        }
        let (receiver, forwarded_class) = if syntax == MethodSyntax::Instance && error.is_none() {
            match self.forward_method(&class, receiver.as_ref(), name)? {
                Some(ForwardedMethod {
                    class,
                    object,
                    resolved: Some(resolved),
                }) => {
                    return self.prepare_resolved_method(
                        class,
                        Some(object),
                        resolved,
                        Invocation::Method,
                    );
                }
                Some(ForwardedMethod { class, object, .. }) => (Some(object), Some(class)),
                None => (receiver, None),
            }
        } else {
            (receiver, None)
        };
        let instance = receiver
            .as_ref()
            .filter(|_| {
                syntax == MethodSyntax::Instance
                    || class
                        .magic
                        .as_ref()
                        .is_some_and(|magic| magic.call.is_some())
            })
            .and_then(|object| forwarded_class.or_else(|| self.classes.for_object(object)))
            .and_then(|class| {
                let method = class.magic.as_ref()?.call.clone()?;
                Some((class, method))
            });
        let (called, method, receiver) = if let Some((class, method)) = instance {
            (class, method, receiver)
        } else if syntax == MethodSyntax::Static
            && let Some(method) = class
                .magic
                .as_ref()
                .and_then(|magic| magic.call_static.clone())
        {
            if class.kind == ClassKind::Trait {
                self.deprecate_static_trait_method(&class, name);
            }
            (class.clone(), method, None)
        } else {
            return Err(
                error.unwrap_or_else(|| crate::unsupported_items::undefined_method(&class, name))
            );
        };
        let scope = self
            .classes
            .get(&method.declaring)
            .ok_or_else(|| internal_error!("magic method scope"))?;
        let context = MethodContext {
            receiver,
            scope,
            called,
            invocation: Invocation::Method,
        };
        let written = name.split_once('\0').map_or(name, |(prefix, _)| prefix);
        self.prepare_call(Callee {
            argument_binding: ArgumentBinding::Caller,
            name: qualified_name(&class.name, name),
            parameters: MAGIC_PARAMETERS.with(Rc::clone),
            target: CallTarget::Magic(Rc::new(MagicCall {
                written: Value::from(written),
                method,
                context,
            })),
        })
    }

    fn forward_method(
        &self,
        class: &Rc<Class>,
        receiver: Option<&Rc<Object>>,
        name: &str,
    ) -> Result<Option<ForwardedMethod>, NativeError> {
        let Some(receiver) = receiver else {
            return Ok(None);
        };
        let mut forward = class.hooks.as_ref().and_then(|hooks| hooks.forward_method);
        if forward.is_none()
            || class
                .magic
                .as_ref()
                .is_some_and(|magic| magic.call.is_some())
        {
            return Ok(None);
        }
        let lower = name.to_ascii_lowercase();
        let mut object = receiver.clone();
        for _ in 0..self.frame_limit {
            let Some(next) = forward else {
                break;
            };
            let Some(inner) = next(&object)? else {
                break;
            };
            let inner_class = self
                .classes
                .for_object(&inner)
                .ok_or_else(|| internal_error!("forwarded receiver class"))?;
            // Iterator adapters expose the inner method table even for non-public methods.
            if let Some(method) = inner_class.methods.get(&lower).cloned() {
                let scope = declaring_class(&inner_class, &method)
                    .or_else(|| self.classes.get(&method.declaring))
                    .ok_or_else(|| internal_error!("forwarded method scope"))?;
                return Ok(Some(ForwardedMethod {
                    class: inner_class,
                    object: inner,
                    resolved: Some(ResolvedMethod { method, scope }),
                }));
            }
            if inner_class
                .magic
                .as_ref()
                .is_some_and(|magic| magic.call.is_some())
            {
                return Ok(Some(ForwardedMethod {
                    class: inner_class,
                    object: inner,
                    resolved: None,
                }));
            }
            forward = inner_class
                .hooks
                .as_ref()
                .and_then(|hooks| hooks.forward_method);
            object = inner;
        }
        Ok(None)
    }
}
