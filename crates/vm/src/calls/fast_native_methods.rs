//! Native methods prepared by the interpreter loop; a synchronous one can
//! finish directly from its argument window.
//!
//! ```php
//! $stack->push($value); // one by-value argument
//! $value = $stack->pop(); // empty stacks use the ordinary exception path
//! ```

use phera_value::Shared;
use std::rc::Rc;

use phera_bytecode::{Instruction, MethodSite, Reg};
use phera_extension_api::MethodEntry;
use phera_value::{Object, Value};

use super::native_signature::{
    DIRECT_SITE_ARGUMENTS, DirectMasks, has_plain_parameters, run_direct,
};
use super::{
    call_state::{CallTarget, Callee},
    callback_binding::ArgumentBinding,
    execution_loop::{Machine, Position, Step},
    prepared_call::{CallFlags, PreparedCall},
    registers::Registers,
};
use crate::Vm;
use crate::classes::{Method, MethodBody, MethodContext};
use crate::code_table::FunctionIndex;

/// The environment of a quiet handler called from a function of the loop.
/// A macro, so that the machine's other parts (its registers) stay free.
macro_rules! quiet_env {
    ($machine:expr, $caller:expr) => {{
        let reflection = $machine.natives.reflection;
        $crate::calls::fast_native_methods::QuietEnv {
            native: $machine
                .natives
                .environment($machine.code.facts($caller).strict_types()),
            code: $machine.code,
            classes: $machine.classes,
            reflection,
        }
    }};
}
pub(super) use quiet_env;

impl Machine<'_> {
    pub(super) fn prepare_static_native<const GUARDED: bool>(
        &mut self,
        position: Position,
        context: MethodContext,
        method: Rc<Method>,
    ) -> Step {
        if let MethodBody::Native(entry) = method.body {
            if (entry.direct_reads_only || (context.receiver.is_none() && entry.quiet.is_some()))
                && let Some(step) =
                    self.borrow_static_arguments::<GUARDED>(position, &context, entry)
            {
                return step;
            }
            if context.receiver.is_some() {
                return self.prepare_direct_method(position, context, method, entry);
            }
        }
        self.prepare_native_method(position, context, method)
    }

    /// Static syntax has already resolved the method and its called class.
    /// For e.g. `parent::format($pattern)`, the caller's locals are already
    /// a complete argument window. Only borrow consecutive, by-value locals
    /// through the call. A decline leaves every send for normal preparation.
    #[inline(never)]
    fn borrow_static_arguments<const GUARDED: bool>(
        &mut self,
        position: Position,
        context: &MethodContext,
        entry: MethodEntry,
    ) -> Option<Step> {
        if !self.runs_lean() || !self.may_skip_frame::<GUARDED>() || entry.preparation.is_some() {
            return None;
        }
        let code = self
            .code
            .instructions(position.frame.function)
            .get(position.ip..)?;
        let first = match code.first()? {
            Instruction::SendLocal { local } => local.index(),
            Instruction::Call { .. } => 0,
            _ => return None,
        };
        let mut count = 0;
        while let Some(Instruction::SendLocal { local }) = code.get(count) {
            if local.index() != first + count || count == entry.params.len() {
                return None;
            }
            count += 1;
        }
        let Instruction::Call { dst, .. } = *code.get(count)? else {
            return None;
        };
        if !super::native_signature::fits_positional(entry, count) {
            return None;
        }
        let base = position.frame.base();
        let value = self.registers.with_arguments(base + first, count, |args| {
            if args.len() != count {
                return None;
            }
            if let Some(handler) = entry.quiet {
                if args
                    .iter()
                    .any(|arg| arg.as_ref().is_none_or(Value::is_reference))
                {
                    return None;
                }
                let mut env = quiet_env!(self, position.frame.function);
                handler(
                    &mut env,
                    context.receiver.as_ref(),
                    &context.called.name,
                    args,
                )
            } else {
                if !super::native_signature::accepts_direct(entry.params, args) {
                    return None;
                }
                entry.direct?(context.receiver.as_deref()?, args)
            }
        })?;
        self.registers.put(base + dst.index(), value);
        let after = position.ip + count + 1;
        Some(if self.spend_work() {
            self.publish(after);
            Step::Yield
        } else {
            Step::Done(after)
        })
    }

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
        if entry.direct.is_none() || entry.preparation.is_some() || !has_plain_parameters(entry, 0)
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
        let operand = self.registers.one(receiver);
        let Some([Some(Value::Object(object))]) = operand.as_slice().get(..) else {
            return declined;
        };
        if self.classes.has_lazy_objects && object.lazy().is_some() {
            return declined;
        }
        let value = match sent {
            [argument] => run_direct(
                direct,
                object,
                self.registers
                    .one(base + argument.register().index())
                    .as_slice(),
            ),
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

    /// [`Machine::call_site_direct`] for several arguments, lent out of
    /// their registers and put back.
    fn lend_to_direct(
        &mut self,
        base: usize,
        sent: &[phera_bytecode::SiteArgument],
        object: &Object,
        direct: (phera_extension_api::DirectMethod, &DirectMasks),
    ) -> Option<Value> {
        let mut arguments: [Option<Value>; DIRECT_SITE_ARGUMENTS] = [None, None, None];
        for (slot, argument) in arguments.iter_mut().zip(sent) {
            self.registers
                .swap_value(base + argument.register().index(), slot);
        }
        let value = run_direct(direct, object, &arguments[..sent.len()]);
        // Back in the reverse order, so that a variable lent twice (the
        // second time as nothing) ends up where it was.
        for (slot, argument) in arguments.iter_mut().zip(sent).rev() {
            self.registers
                .swap_value(base + argument.register().index(), slot);
        }
        value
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
        let runs_lean = self.runs_lean();
        let answer = self
            .registers
            .with_arguments(call.base(), sent, |operands| {
                if operands.len() != sent {
                    return None;
                }
                if let Some(handler) = entry.quiet {
                    if !runs_lean
                        || entry.preparation.is_some()
                        || !has_plain_parameters(entry, sent)
                        || context
                            .receiver
                            .as_ref()
                            .is_some_and(|o| o.lazy().is_some())
                        || operands
                            .iter()
                            .any(|slot| slot.as_ref().is_none_or(Value::is_reference))
                    {
                        return None;
                    }
                    let mut env = quiet_env!(self, position.frame.function);
                    handler(
                        &mut env,
                        context.receiver.as_ref(),
                        &context.called.name,
                        operands,
                    )
                } else {
                    let (Some(direct), Some(receiver)) =
                        (entry.direct, context.receiver.as_deref())
                    else {
                        return None;
                    };
                    if !super::native_signature::accepts_direct(entry.params, operands) {
                        return None;
                    }
                    direct(receiver, operands)
                }
            });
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

impl Vm {
    /// The environment of a quiet handler that a prepared call outside the
    /// loop tries. `None` where the loop would not try one either.
    fn quiet_env(&mut self) -> Option<(QuietEnv<'_>, &Registers)> {
        let caller = self.call_stack.current()?.function;
        self.quiet_parts(caller)
    }

    /// The same for a call from `caller`, whose frame need not exist.
    pub(crate) fn quiet_env_in(&mut self, caller: FunctionIndex) -> Option<QuietEnv<'_>> {
        Some(self.quiet_parts(caller)?.0)
    }

    fn quiet_parts(&mut self, caller: FunctionIndex) -> Option<(QuietEnv<'_>, &Registers)> {
        if self.argument_origin != super::callback_binding::ArgumentOrigin::Php {
            return None;
        }
        Some(self.quiet_parts_with_strictness(self.code.facts(caller).strict_types()))
    }

    /// Internal callbacks bind weakly even when their caller is strict.
    pub(super) fn quiet_parts_with_strictness(
        &mut self,
        strict_types: bool,
    ) -> (QuietEnv<'_>, &Registers) {
        let web_dev = self.output_writer.web_diagnostics_dev();
        let ini = crate::ini::IniView::new(&self.registry, &self.ini_overrides, web_dev);
        let env = QuietEnv {
            native: super::lean_natives::LoopEnv::new(
                &mut self.state,
                ini,
                Some(&self.output_writer),
                strict_types,
                &self.property_references,
            ),
            code: &self.code,
            classes: &mut self.classes,
            reflection: self.reflection_cache.as_deref(),
        };
        (env, &self.registers)
    }

    /// `strtr($text, $pairs)` with strings only: the quiet form of an
    /// asynchronous function. `false` leaves the call as it was.
    #[inline(never)]
    pub(super) fn quiet_function_call(
        &mut self,
        entry: phera_extension_api::FunctionEntry,
        destination: Reg,
    ) -> Result<bool, phera_extension_api::NativeError> {
        let Some(phera_extension_api::Selector::Quiet(handler, _)) =
            self.registry.sync_selector_at(entry.id)
        else {
            return Ok(false);
        };
        let call = *self.call_stack.top_call()?;
        let named = self.call_stack.top_named();
        if !call.is_plain() || named.is_some_and(|named| !named.is_empty()) {
            return Ok(false);
        }
        let registry = self.registry.clone();
        let Some((mut env, registers)) = self.quiet_env() else {
            return Ok(false);
        };
        let count = call.sent as usize;
        let answer = registers.with_arguments(call.base(), count, |window| {
            (window.len() == count
                && super::sync_native::accepts_lean_window(&registry, entry, window))
            .then(|| handler(&mut env, window))
            .flatten()
        });
        let Some(value) = answer else {
            return Ok(false);
        };
        self.finish_quiet_call(call, destination, value)?;
        Ok(true)
    }

    /// The same for the quiet handler of a method.
    #[inline(never)]
    pub(super) fn quiet_method_call(&mut self, call: PreparedCall, destination: Reg) -> bool {
        let named = self.call_stack.top_named();
        let Some(CallTarget::Method { method, context }) =
            self.call_stack.top_callee().map(|callee| &callee.target)
        else {
            return false;
        };
        let MethodBody::Native(entry) = method.body else {
            return false;
        };
        // An attribute's constructor has its own way (`Vm::start_attribute`).
        if (entry.quiet.is_none() && entry.direct.is_none()) || entry.attribute.is_some() {
            return false;
        }
        let count = call.sent as usize;
        let required = entry.params.iter().filter(|param| !param.optional).count();
        let receiver = context.receiver.clone();
        let constructs = context.invocation == crate::classes::Invocation::Constructor;
        if !call.is_plain()
            || named.is_some_and(|named| !named.is_empty())
            || !(required..=entry.params.len()).contains(&count)
            || (entry.preparation.is_some() && !(constructs && entry.quiet.is_some()))
            || !has_plain_parameters(entry, count)
            || receiver.as_ref().is_some_and(|o| o.lazy().is_some())
        {
            return false;
        }
        let called = context.called.clone();
        let Some((mut env, registers)) = self.quiet_env() else {
            return false;
        };
        let answer = registers.with_arguments(call.base(), count, |window| {
            let by_value =
                |slot: &Option<Value>| slot.as_ref().is_some_and(|value| !value.is_reference());
            if window.len() != count || !window.iter().all(by_value) {
                return None;
            }
            if let Some(handler) = entry.quiet {
                return handler(&mut env, receiver.as_ref(), &called.name, window);
            }
            super::native_signature::accepts_direct(entry.params, window)
                .then(|| entry.direct?(receiver.as_deref()?, window))
                .flatten()
        });
        let answer = match receiver {
            Some(object) if constructs && answer.is_some() => Some(Value::Object(object)),
            _ => answer,
        };
        answer.is_some_and(|value| self.finish_quiet_call(call, destination, value).is_ok())
    }

    fn finish_quiet_call(
        &mut self,
        call: PreparedCall,
        destination: Reg,
        value: Value,
    ) -> Result<(), phera_extension_api::NativeError> {
        self.call_stack.pop_call()?;
        self.registers.truncate(call.start());
        self.set(destination, value);
        Ok(())
    }
}

fn has_destructor(class: &crate::classes::Class) -> bool {
    let magic = class.magic.as_ref();
    magic.is_some_and(|magic| magic.destruct.is_some())
}

pub(crate) struct QuietEnv<'a> {
    pub(super) native: super::lean_natives::LoopEnv<'a>,
    pub(super) code: &'a crate::code_table::CodeTable,
    pub(super) classes: &'a mut crate::classes::ClassTable,
    pub(super) reflection: Option<&'a crate::reflection::ReflectionCache>,
}

impl phera_extension_api::MethodEnv for QuietEnv<'_> {
    fn native(&mut self) -> &mut dyn phera_extension_api::NativeEnv {
        &mut self.native
    }

    fn can_allocate(&self, name: &str) -> bool {
        self.allocation_class(name).is_some()
    }

    fn allocate(&mut self, name: &str) -> Option<Shared<Object>> {
        let class = self.allocation_class(name)?;
        let template = class.property_template.clone()?;
        Some(self.classes.allocate_with_properties(class, template))
    }

    fn reflector(
        &mut self,
        kind: phera_extension_api::reflection::ReflectorKind,
        names: &[Value],
    ) -> Option<Shared<Object>> {
        self.classes.allocate_reflector(kind, names)
    }

    fn reflected_function(
        &self,
        target: &phera_extension_api::reflection::FunctionTarget,
    ) -> Option<Rc<phera_extension_api::reflection::FunctionInfo>> {
        use phera_extension_api::reflection::FunctionTarget as T;
        let (class, name) = match target {
            T::Named(name) => return self.reflection?.named_function(name),
            T::Method { class, name } => (self.classes.get_ref(class)?.index, name),
            T::LinkedMethod { class, name } => return self.reflected_method(*class, name),
            _ => return None,
        };
        self.reflection?.named_method(class, name).cloned()
    }

    fn reflected_method(
        &self,
        class: u32,
        name: &str,
    ) -> Option<Rc<phera_extension_api::reflection::FunctionInfo>> {
        let class = crate::classes::ClassIndex::from_number(class);
        self.reflection?.named_method(class, name).cloned()
    }

    fn class_info(&self, name: &[u8]) -> Option<Rc<phera_extension_api::reflection::ClassInfo>> {
        self.reflection?.info(self.classes.named(name)?.index)
    }

    fn construct_plain(
        &mut self,
        class: u32,
        arguments: phera_extension_api::reflection::ConstructionArguments<'_>,
    ) -> Option<Value> {
        crate::reflection::construct_plain(self.code, self.classes, class, arguments.into(), true)
    }

    fn initializer_literal(
        &self,
        initializer: &phera_extension_api::reflection::Initializer,
    ) -> Option<&Value> {
        crate::reflection::cached_literal(self.native.request_state(), initializer)
    }

    fn properties(&self, class: u32) -> Option<phera_extension_api::reflection::Members> {
        self.reflection?
            .properties(crate::classes::ClassIndex::from_number(class))
    }

    fn methods(&mut self, class: u32, filter: Option<i64>) -> Option<Value> {
        let class = crate::classes::ClassIndex::from_number(class);
        crate::reflection::method_list(self.reflection?, self.classes, class, filter)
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
            || has_destructor(&class)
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
