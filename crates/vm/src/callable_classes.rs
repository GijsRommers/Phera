//! Legacy callback scopes still work with deprecation: `Closure::fromCallable('self::method')`.

use phera_value::Shared;
use std::rc::Rc;

use phera_extension_api::NativeError;

use crate::Vm;
use crate::callables::CallableUse;
use crate::calls::call_state::CallTarget;
use crate::calls::prepared_call::CallFlags;
use crate::classes::Class;

/// PHP resolves relative callback scopes without regard to ASCII case and
/// uses the canonical spelling in its deprecation message.
pub(crate) fn relative_scope(name: &str) -> Option<&'static str> {
    ["self", "parent", "static"]
        .into_iter()
        .find(|keyword| name.eq_ignore_ascii_case(keyword))
}

impl Vm {
    /// Literal class strings never borrow $this; only the deprecated relative keywords may do so.
    pub(crate) fn prepare_callable_class(
        &mut self,
        name: &str,
        method: &str,
        usage: CallableUse<'_>,
    ) -> Result<(), NativeError> {
        let Some(name) = relative_scope(name).filter(|_| usage.allows_callback_syntax()) else {
            let class = self.classes.get(name).ok_or_else(|| match usage {
                CallableUse::Callback | CallableUse::Checked | CallableUse::Type(_) => {
                    crate::unsupported_items::omitted_member(
                        phera_source::deprecations::ItemKind::Method,
                        name,
                        method,
                    )
                    .unwrap_or_else(|| NativeError::error(format!("Class \"{name}\" not found")))
                }
                _ => Self::class_member_miss(
                    name,
                    phera_source::deprecations::ItemKind::Method,
                    method,
                ),
            })?;
            // `$this` goes along when the calling class is the named one or
            // extends it. A static method is then called on its class.
            let context = match usage {
                CallableUse::Callback | CallableUse::Checked => {
                    self.current().and_then(|frame| frame.method())
                }
                CallableUse::Type(context) => context.cloned(),
                _ => None,
            };
            let related = context
                .as_ref()
                .is_some_and(|context| context.scope.derives_from_index(class.index));
            // `__call()` answers for any `$this` of the named class.
            let receiver = context
                .and_then(|context| context.receiver)
                .filter(|object| {
                    related
                        || !class.methods.contains_key(&method.to_ascii_lowercase())
                            && self
                                .classes
                                .for_object(object)
                                .is_some_and(|own| own.derives_from_index(class.index))
                });
            if usage.allows_callback_syntax() && method.contains("::") {
                return self.prepare_callback_method(class, receiver, method, usage);
            }
            let called = match (&receiver, usage) {
                (Some(object), CallableUse::Callback | CallableUse::Checked) if related => {
                    self.classes.for_object(object)
                }
                _ => None,
            };
            self.prepare_static_callback(class, receiver, method, usage)?;
            return match called {
                Some(called) => self.forward_callback_class(called),
                None => Ok(()),
            };
        };
        let context = match usage {
            CallableUse::Type(context) => context.cloned(),
            _ => self.current().and_then(|frame| frame.method()),
        }
        .ok_or_else(|| {
            NativeError::error(format!(
                "Cannot access \"{name}\" when no class scope is active"
            ))
        })?;
        let class = match name {
            "parent" => context.scope.parent.clone(),
            "static" => Some(context.called.clone()),
            _ => Some(context.scope.clone()),
        }
        .ok_or_else(|| {
            NativeError::error("Cannot access \"parent\" when current class scope has no parent")
        })?;
        if !matches!(usage, CallableUse::Checked) {
            self.diagnostic(
                "Deprecated",
                format!("Use of \"{name}\" in callables is deprecated"),
            );
        }
        self.prepare_static_callback(class, context.receiver, method, usage)?;
        self.forward_callback_class(context.called)
    }

    /// The class a static method of `class` is called on when a callback
    /// names it from the running frame: that of `$this`, when the calling
    /// class is `class` or extends it.
    pub(crate) fn receiver_class(&self, class: &Class) -> Option<Rc<Class>> {
        let frame = self.current()?;
        let object = frame.this()?;
        if !frame.scope()?.derives_from_index(class.index) {
            return None;
        }
        self.classes.for_object(object)
    }

    fn prepare_static_callback(
        &mut self,
        class: Rc<Class>,
        receiver: Option<Shared<phera_value::Object>>,
        method: &str,
        usage: CallableUse<'_>,
    ) -> Result<(), NativeError> {
        if let CallableUse::Type(context) = usage {
            return self.prepare_typed_callback(
                class,
                receiver,
                method,
                crate::classes::magic_calls::MethodSyntax::Static,
                context.map(|context| &context.scope),
            );
        }
        self.prepare_class_callback(class, receiver, method)
    }

    /// `call_user_func('parent::m')` looks the method up in the parent but
    /// keeps the caller's called class, as `parent::m()` does. A call to PHP
    /// code keeps its called class in the record itself; a call with details
    /// keeps it in the method context there.
    pub(crate) fn forward_callback_class(&mut self, class: Rc<Class>) -> Result<(), NativeError> {
        let call = self.call_stack.top_call_mut()?;
        call.called = Some(class.index);
        if !call.flags.contains(CallFlags::DETAILS) {
            return Ok(());
        }
        match self
            .call_stack
            .top_callee_mut()
            .map(|callee| &mut callee.target)
        {
            Some(CallTarget::Method { context, .. }) => context.called = class,
            Some(CallTarget::Magic(magic)) => Rc::make_mut(magic).context.called = class,
            _ => {}
        }
        Ok(())
    }
}
