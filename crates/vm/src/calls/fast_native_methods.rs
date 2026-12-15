//! Native methods prepared by the interpreter loop; a synchronous one can
//! finish directly from its argument window.
//!
//! ```php
//! $stack->push($value); // one by-value argument
//! $value = $stack->pop(); // empty stacks use the ordinary exception path
//! ```

use std::rc::Rc;

use phera_bytecode::{MethodSite, Reg};
use phera_extension_api::MethodEntry;
use phera_value::{Object, Value};

use super::native_signature::{DIRECT_SITE_ARGUMENTS, DirectMasks, run_direct};
use super::{
    call_state::{CallTarget, Callee},
    callback_binding::ArgumentBinding,
    execution_loop::{Machine, Position, Step},
    prepared_call::{CallFlags, PreparedCall},
};
use crate::classes::{Method, MethodBody, MethodContext};

impl Machine<'_> {
    /// Retain the ordinary call details for named, missing or unhandled arguments.
    pub(super) fn prepare_direct_method(
        &mut self,
        position: Position,
        context: MethodContext,
        method: Rc<Method>,
        entry: MethodEntry,
    ) -> Step {
        // A method whose direct handler declines a call (an argument it
        // does not take, a case it leaves to the method) runs as prepared
        // here, sync or async, from the batch loop.
        if entry.direct.is_none()
            || entry.preparation.is_some()
            || entry
                .params
                .iter()
                .any(|param| param.by_ref || param.variadic)
        {
            return self.prepare_native_method(position, context, method);
        }
        let signature = method.signature(self.code);
        let callee = Callee {
            name: signature.name.clone(),
            parameters: signature.parameters.clone(),
            argument_binding: ArgumentBinding::Caller,
            target: CallTarget::Method { method, context },
        };
        super::pending::prepare_general(self.stack, self.registers, callee);
        if let Some(call) = self.stack.last_call_mut() {
            call.flags.insert(CallFlags::DIRECT_NATIVE);
        }
        Step::Done(position.ip)
    }

    /// `InitMethodCall` of any other public native method: the call's
    /// description, as the VM's method preparation makes it. Mark quiet
    /// handlers for a first attempt with the full positional window.
    pub(super) fn prepare_native_method(
        &mut self,
        position: Position,
        context: MethodContext,
        method: Rc<Method>,
    ) -> Step {
        let quiet = matches!(&method.body, MethodBody::Native(entry) if entry.quiet.is_some());
        let signature = method.signature(self.code);
        let callee = Callee {
            name: signature.name.clone(),
            parameters: signature.parameters.clone(),
            argument_binding: ArgumentBinding::Caller,
            target: CallTarget::Method { method, context },
        };
        super::pending::prepare_general(self.stack, self.registers, callee);
        if quiet && let Some(call) = self.stack.last_call_mut() {
            call.flags.insert(CallFlags::DIRECT_NATIVE);
        }
        Step::Done(position.ip)
    }

    /// `CallMethod` of a public native method with a direct handler and
    /// arguments (`$property->setValue($object, $value)`): the handler runs
    /// on the arguments in their registers and its value goes where the
    /// call's result goes, with no prepared call. A lazy receiver, an
    /// argument of a type the parameter does not take as it is, and a
    /// handler that declines leave everything as it was, for the general
    /// sequence after `CallMethod`.
    ///
    /// A single argument is lent to the handler where it is, in its
    /// register. Several are lent out of their registers and go back after
    /// the call, so that no value is copied or dropped: one that is not
    /// defined, or that an argument before it already lent (the same
    /// variable twice), makes the call decline.
    #[inline(never)]
    pub(super) fn call_site_direct(
        &mut self,
        position: Position,
        (site_arguments, site): (&[phera_bytecode::SiteArgument], &MethodSite),
        direct: (phera_extension_api::DirectMethod, &DirectMasks),
        destination: Reg,
    ) -> Step {
        let base = position.frame.base();
        let declined = Step::Done(position.ip);
        let Some(sent) = site_arguments.get(site.argument_range()) else {
            return declined;
        };
        let Some(receiver) = super::fast_methods::site_receiver(position, site) else {
            return declined;
        };
        let Some(object) = self.registers.object_at(receiver) else {
            return declined;
        };
        if self.classes.has_lazy_objects && object.lazy().is_some() {
            return declined;
        }
        let value = match sent {
            [argument] => {
                let arg = [self
                    .registers
                    .read_value(base + argument.register().index())];
                run_direct(direct, object, &arg)
            }
            _ => {
                let object = object.clone();
                self.lend_to_direct(base, sent, &object, direct)
            }
        };
        let Some(value) = value else {
            return declined;
        };
        if site.receiver_taken {
            drop(self.registers.take_defined(receiver));
        }
        self.registers.put(base + destination.index(), value);
        Step::Done(site.after.index())
    }

    /// [`Machine::call_site_direct`] for several arguments, materialized on
    /// the stack without disturbing the caller's registers.
    fn lend_to_direct(
        &mut self,
        base: usize,
        sent: &[phera_bytecode::SiteArgument],
        object: &Object,
        direct: (phera_extension_api::DirectMethod, &DirectMasks),
    ) -> Option<Value> {
        let mut arguments: [Option<Value>; DIRECT_SITE_ARGUMENTS] = [None, None, None];
        for (slot, argument) in arguments.iter_mut().zip(sent) {
            *slot = self
                .registers
                .read_value(base + argument.register().index());
        }
        run_direct(direct, object, &arguments[..sent.len()])
    }

    #[inline(never)]
    pub(super) fn finish_direct_method(
        &mut self,
        position: Position,
        destination: Reg,
        call: PreparedCall,
    ) -> Step {
        if !call.flags.contains(CallFlags::DIRECT_NATIVE) {
            // `get_class($object)` and the other class queries
            // (`calls::fast_class_queries`). Tested here, out of line, and
            // by a flag of the call: a test in `enter_prepared` changed how
            // `Machine::run` compiled, and looking at the callee cost every
            // native method call about 50 instructions.
            if call.flags.contains(CallFlags::CLASS_QUERY) {
                return self
                    .class_query_in_loop(position, destination, call)
                    .unwrap_or(Step::Slow);
            }
            return Step::Slow;
        }
        if !call.is_plain() {
            return Step::Slow;
        }
        if self
            .stack
            .top_named()
            .is_some_and(|named| named.next.is_some())
        {
            return Step::Slow;
        }
        let Some(callee) = self.stack.top_callee() else {
            return Step::Slow;
        };
        let CallTarget::Method { method, context } = &callee.target else {
            return Step::Slow;
        };
        let MethodBody::Native(entry) = method.body else {
            return Step::Slow;
        };

        let required = entry.params.iter().filter(|param| !param.optional).count();
        let sent = call.sent as usize;
        if sent < required || sent > entry.params.len() {
            return Step::Slow;
        }
        let raw_operands = self.registers.window_vals(call.base(), sent);
        if raw_operands.len() != sent {
            return Step::Slow;
        }
        let answer = if let Some(handler) = entry.quiet {
            if !self.runs_lean()
                || entry.preparation.is_some()
                || entry.params.iter().any(|p| p.by_ref || p.variadic)
                || context
                    .receiver
                    .as_ref()
                    .is_some_and(|o| o.lazy().is_some())
                || raw_operands
                    .iter()
                    .any(|v| v.is_undef() || v.is_ref_handle())
            {
                return Step::Slow;
            }
            let mut stack_buf: [Option<Value>; 8] = [const { None }; 8];
            let mut heap_buf: Vec<Option<Value>>;
            let operands: &[Option<Value>] = if sent <= 8 {
                self.registers
                    .materialize_window(call.base(), sent, &mut stack_buf[..sent]);
                &stack_buf[..sent]
            } else {
                heap_buf = vec![None; sent];
                self.registers
                    .materialize_window(call.base(), sent, &mut heap_buf);
                &heap_buf
            };
            let ini = crate::ini::IniView::new(
                self.registry,
                self.ini_overrides,
                self.echo.and_then(|echo| echo.output.web_diagnostics_dev()),
            );
            let mut env = QuietEnv {
                native: super::lean_natives::LoopEnv::new(
                    self.state,
                    ini,
                    self.code.facts(position.frame.function).strict_types(),
                ),
                code: self.code,
                classes: self.classes,
                reflection: self.reflection,
            };
            handler(
                &mut env,
                context.receiver.as_ref(),
                &context.called.name,
                operands,
            )
        } else {
            let (Some(direct), Some(receiver)) = (entry.direct, context.receiver.as_deref()) else {
                return Step::Slow;
            };
            let mut stack_buf: [Option<Value>; 8] = [const { None }; 8];
            let mut heap_buf: Vec<Option<Value>>;
            let operands: &[Option<Value>] = if sent <= 8 {
                self.registers
                    .materialize_window(call.base(), sent, &mut stack_buf[..sent]);
                &stack_buf[..sent]
            } else {
                heap_buf = vec![None; sent];
                self.registers
                    .materialize_window(call.base(), sent, &mut heap_buf);
                &heap_buf
            };
            if !super::native_signature::accepts_direct(entry.params, operands) {
                return Step::Slow;
            }
            direct(receiver, operands)
        };
        let Some(mut value) = answer else {
            return Step::Slow;
        };
        if context.invocation == crate::classes::Invocation::Constructor {
            value = Value::Object(
                context
                    .receiver
                    .as_ref()
                    .expect("constructor receiver")
                    .clone(),
            );
        }
        self.stack.pop_plain();
        self.registers.truncate(call.start());
        self.registers
            .put(position.frame.base() + destination.index(), value);
        if self.spend_work() {
            self.publish(position.ip);
            return Step::Yield;
        }
        Step::Done(position.ip)
    }
}

impl Machine<'_> {
    #[inline(never)]
    pub(super) fn quiet_function(
        &mut self,
        position: Position,
        destination: Reg,
        base: usize,
        count: usize,
        prepared: Option<usize>,
        handler: fn(&mut dyn phera_extension_api::MethodEnv, &[Option<Value>]) -> Option<Value>,
    ) -> Option<Step> {
        let ini = crate::ini::IniView::new(
            self.registry,
            self.ini_overrides,
            self.echo.and_then(|echo| echo.output.web_diagnostics_dev()),
        );
        let mut env = QuietEnv {
            native: super::lean_natives::LoopEnv::new(
                self.state,
                ini,
                self.code.facts(position.frame.function).strict_types(),
            ),
            code: self.code,
            classes: self.classes,
            reflection: self.reflection,
        };
        let mut stack_buf: [Option<Value>; 8] = [const { None }; 8];
        let mut heap_buf: Vec<Option<Value>>;
        let operands: &[Option<Value>] = if count <= 8 {
            self.registers
                .materialize_window(base, count, &mut stack_buf[..count]);
            &stack_buf[..count]
        } else {
            heap_buf = vec![None; count];
            self.registers
                .materialize_window(base, count, &mut heap_buf);
            &heap_buf
        };
        let result = handler(&mut env, operands)?;
        if let Some(start) = prepared {
            self.stack.pop_plain();
            self.registers.truncate(start);
        } else {
            self.registers.clear_arguments(base, count);
        }
        self.registers
            .put(position.frame.base() + destination.index(), result);
        Some(Step::Done(position.ip))
    }
}

struct QuietEnv<'a> {
    native: super::lean_natives::LoopEnv<'a>,
    code: &'a crate::code_table::CodeTable,
    classes: &'a mut crate::classes::ClassTable,
    reflection: Option<&'a crate::reflection::ReflectionCache>,
}

impl phera_extension_api::MethodEnv for QuietEnv<'_> {
    fn native(&mut self) -> &mut dyn phera_extension_api::NativeEnv {
        &mut self.native
    }

    fn can_allocate(&self, name: &str) -> bool {
        self.allocation_class(name).is_some()
    }

    fn allocate(&mut self, name: &str) -> Option<Rc<Object>> {
        let class = self.allocation_class(name)?;
        let template = class.property_template.clone()?;
        Some(self.classes.allocate_with_properties(class, template))
    }

    fn class_info(&self, name: &str) -> Option<Rc<phera_extension_api::reflection::ClassInfo>> {
        self.reflection?.info(self.classes.get(name)?.index)
    }

    fn properties(&self, class: u32) -> Option<phera_extension_api::reflection::Members> {
        self.reflection?
            .properties(crate::classes::ClassIndex::from_number(class))
    }

    fn function_info(
        &self,
        value: &Value,
    ) -> Option<Rc<phera_extension_api::reflection::FunctionInfo>> {
        match value {
            Value::Object(object) if object.class.name() == "Closure" => {
                self.code.closure_info(object)
            }
            _ => self
                .reflection?
                .named_function(&String::from_utf8_lossy(value.as_str_bytes()?)),
        }
    }

    fn plain_fields(
        &self,
        object: &Object,
    ) -> Option<Rc<[phera_extension_api::serialization::SerializedProperty]>> {
        if object.lazy().is_some() {
            return None;
        }
        crate::serialization::layout::fields(
            object
                .class
                .as_any()
                .downcast_ref::<crate::classes::Class>()?,
        )
    }

    fn closure_uses(
        &self,
        target: &phera_extension_api::reflection::FunctionTarget,
    ) -> Option<Value> {
        self.code.reflection_closure_uses(target).ok()
    }
}

impl QuietEnv<'_> {
    /// Object factories must leave initializer evaluation, reference tracking
    /// and exception setup to the VM.
    fn allocation_class(&self, name: &str) -> Option<Rc<crate::classes::Class>> {
        let class = self.classes.get(name)?;
        if class.is_abstract
            || class.is_throwable
            || class.property_template.is_none()
            || class
                .magic
                .as_ref()
                .is_some_and(|magic| magic.destruct.is_some())
            || class
                .defaults
                .iter()
                .any(|property| property.value.is_reference())
        {
            return None;
        }
        Some(class)
    }
}
