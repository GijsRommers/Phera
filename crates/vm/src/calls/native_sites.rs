//! A method site that calls a native method without preparing the call.
//!
//! ```php
//! $constructor = $class->getConstructor();   // CallMethod
//! ```
//!
//! The written-out call describes itself first: a record on the call stack
//! with the method, its name and its parameters, then one send for each
//! argument, then `Call`, which takes all of that apart again. A site that
//! calls the same public method every time needs none of it. What the
//! description is for is decided once, when the site resolves
//! ([`site_outcome`]): the method takes this number of arguments, all by
//! value. Left for each call are the arguments' own types.
//!
//! A quiet handler runs here, in the loop. Any other one borrows the whole
//! VM, so the loop hands the call back ([`SiteCall`]) and the batch loop
//! runs it. Whatever needs more than this goes on with the written-out call
//! and finds everything as it was: an argument to convert, a variable that
//! is a reference or undefined, a lazy object, a debugger.
//!
//! A method that can wait may have a ready handler, which finishes the calls
//! that do not (`$statement->fetch()` of a row that is there). One that it
//! declines is prepared then, with the arguments it already has, so it is
//! not tried again.
//!
//! [`site_outcome`]: super::native_signature::site_outcome

use phera_value::Shared;
use std::rc::Rc;

use phera_bytecode::{MethodSite, NameKey, Reg, SiteArgument};
use phera_extension_api::{NativeError, NativeMethod, QuietMethod};
use phera_value::{Object, Value};

use super::call_state::{CallTarget, Callee};
use super::callback_binding::ArgumentBinding;
use super::execution_loop::{BatchExit, HandedBack, Machine, Position, Step};
use super::fast_native_methods::quiet_env;
use super::native_frames::NativeFrame;
use super::native_signature::{DIRECT_SITE_ARGUMENTS, SYNC_SITE_ARGUMENTS, takes_as_it_is};
use crate::Vm;
use crate::classes::{Class, Invocation, Method, MethodBody, MethodContext};

/// A native method's call, from the loop to the VM. The arguments are
/// copies: the caller's registers keep theirs.
pub(crate) struct SiteCall {
    method: Rc<Method>,
    /// The method's name, to find it again.
    key: NameKey,
    receiver: Shared<Object>,
    arguments: [Value; SYNC_SITE_ARGUMENTS],
    count: usize,
    destination: Reg,
    /// The instruction after `CallMethod`, where the written-out call starts.
    written_out: usize,
    /// The register a receiver the call uses up was in.
    taken_from: Option<usize>,
}

impl Machine<'_> {
    /// `CallMethod` of a method with a quiet handler.
    #[inline(never)]
    pub(super) fn call_site_quiet(
        &mut self,
        position: Position,
        (site_arguments, site): (&[SiteArgument], &MethodSite),
        object: &Shared<Object>,
        (handler, indexed): (QuietMethod, Option<crate::reflection::Indexed>),
        destination: Reg,
    ) -> Step {
        let Some(sent) = site_arguments.get(site.argument_range()) else {
            return Step::Done(position.ip);
        };
        if !self.runs_lean()
            || sent.len() > DIRECT_SITE_ARGUMENTS
            || (self.classes.has_lazy_objects && object.lazy().is_some())
        {
            return Step::Done(position.ip);
        }
        let base = position.frame.base();
        if let Some(indexed) = indexed
            && let Some(cache) = self.natives.reflection
            && self
                .indexed_reflector(indexed, sent, object, destination, cache, base)
                .is_some()
        {
            return Step::Done(site.after.index() + 3);
        }
        let mut env = quiet_env!(self, position.frame.function);
        let mut run = |arguments: &[Option<Value>]| {
            handler(&mut env, Some(object), object.class.name(), arguments)
        };
        let value = match sent {
            [] => run(&[]),
            [arg] => match self.registers.stored_at(base + arg.register().index()) {
                Some(slot @ Some(value)) if !value.is_reference() => {
                    run(std::slice::from_ref(slot))
                }
                None => return Step::Done(position.ip),
                _ => None,
            },
            _ => {
                // Only the multi-argument case needs a temporary window.
                let mut arguments: [Option<Value>; DIRECT_SITE_ARGUMENTS] = [None, None, None];
                for (slot, argument) in arguments.iter_mut().zip(sent) {
                    self.registers
                        .swap_value(base + argument.register().index(), slot);
                }
                let lent = &arguments[..sent.len()];
                let result = if lent
                    .iter()
                    .all(|slot| slot.as_ref().is_some_and(|value| !value.is_reference()))
                {
                    run(lent)
                } else {
                    None
                };
                // Restore in reverse order when a variable was sent twice.
                for (slot, argument) in arguments.iter_mut().zip(sent).rev() {
                    self.registers
                        .swap_value(base + argument.register().index(), slot);
                }
                result
            }
        };
        let Some(value) = value else {
            return self.call_site_sync(
                position,
                (site_arguments, site),
                object.clone(),
                destination,
            );
        };
        if site.receiver_taken {
            drop(self.registers.take_defined(base + site.receiver.index()));
        }
        self.registers.put(base + destination.index(), value);
        Step::Done(site.after.index())
    }

    /// `CallMethod` of a method that needs the VM: hands the call back.
    #[inline(never)]
    pub(super) fn call_site_sync(
        &mut self,
        position: Position,
        (site_arguments, site): (&[SiteArgument], &MethodSite),
        receiver: Shared<Object>,
        destination: Reg,
    ) -> Step {
        self.take_site_call(position, (site_arguments, site), receiver, destination)
            .map_or(Step::Done(position.ip), |call| {
                self.publish(site.after.index());
                self.stack.handed_back = Some(HandedBack::Method(Box::new(call)));
                Step::Yield
            })
    }

    fn take_site_call(
        &mut self,
        position: Position,
        (site_arguments, site): (&[SiteArgument], &MethodSite),
        receiver: Shared<Object>,
        destination: Reg,
    ) -> Option<SiteCall> {
        if !self.runs_lean() || (self.classes.has_lazy_objects && receiver.lazy().is_some()) {
            return None;
        }
        let key = self
            .code
            .unit_name_key(position.frame.function, site.method);
        let class = receiver.class.as_any().downcast_ref::<Class>()?;
        let table = self.classes.method_table(class);
        let method = &table.extra(table.get(key)?)?.method;
        let MethodBody::Native(entry) = &method.body else {
            return None;
        };
        if entry.ready.is_none() && !matches!(entry.handler, NativeMethod::Sync(_)) {
            return None;
        }
        let sent = site_arguments.get(site.argument_range())?;
        let base = position.frame.base();
        let mut arguments = [const { Value::Null }; SYNC_SITE_ARGUMENTS];
        for ((slot, argument), parameter) in arguments.iter_mut().zip(sent).zip(entry.params) {
            let register = self.registers.one(base + argument.register().index());
            let [Some(value)] = register.as_slice() else {
                return None;
            };
            if value.is_reference() || !takes_as_it_is(parameter, value) {
                return None;
            }
            *slot = value.clone();
        }
        let method = method.clone();
        let taken_from = site
            .receiver_taken
            .then(|| base + site.receiver.index())
            .inspect(|&register| drop(self.registers.take_defined(register)));
        Some(SiteCall {
            method,
            key,
            receiver,
            arguments,
            count: sent.len(),
            destination,
            written_out: position.ip,
            taken_from,
        })
    }
}

impl Vm {
    /// The batch loop's step for a [`SiteCall`]: runs it, then leaves the
    /// batch for what that made due, or `None` to build the loop again.
    #[inline(never)]
    pub(crate) fn after_site_call<const TRACK_GENERATORS: bool>(
        &mut self,
        call: SiteCall,
        work: &mut usize,
    ) -> Result<Option<BatchExit>, NativeError> {
        *work += 1;
        if let Some(exit) = self.run_site_call(call)? {
            return Ok(Some(exit));
        }
        Ok(self.after_handed_back::<TRACK_GENERATORS>(work))
    }

    /// The method runs with the caller at the written-out `Call`, as its
    /// line in warnings and traces.
    fn run_site_call(&mut self, call: SiteCall) -> Result<Option<BatchExit>, NativeError> {
        let MethodBody::Native(entry) = call.method.body else {
            return Err(internal_error!("native method site"));
        };
        let arguments = &call.arguments[..call.count];
        let previous = self.native_called_class.take();
        let pending = self.error_handlers.pending.len();
        let result = match (entry.ready, entry.handler) {
            (Some(ready), _) => ready(self, &call.receiver, arguments),
            (None, NativeMethod::Sync(handler)) => {
                Some(handler(self, Some(&call.receiver), arguments))
            }
            _ => None,
        };
        self.native_called_class = previous;
        let Some(result) = result else {
            return self.prepare_site_call(call).map(Some);
        };
        if pending != self.error_handlers.pending.len() {
            let name = format!("{}->{}", call.method.declaring, call.method.name);
            self.attach_native_diagnostics(pending, &name, arguments);
        }
        match result {
            Ok(value) => {
                self.store_result(call.destination, value);
                Ok(None)
            }
            Err(error)
                if Self::is_reflected_hook(&error)
                    || crate::lazy_continuation::ReflectInitialize::is_pending(&error) =>
            {
                Ok(Some(BatchExit::NativeMethodHook(
                    call.destination,
                    Box::new((error, call.method)),
                )))
            }
            // The interpreter runs the instruction again once the class is
            // loaded: the `CallMethod`.
            Err(error) if crate::autoload::ClassMiss::is(&error) => {
                self.write_out_site_call(call);
                Err(error)
            }
            Err(error) => {
                self.record_native_failure(&error, NativeFrame::Method(&call.method), arguments);
                Err(error)
            }
        }
    }

    /// The call that a ready handler declined, as the written-out
    /// instructions up to its `Call` prepare it. The ordinary handler runs
    /// it.
    #[inline(never)]
    fn prepare_site_call(&mut self, call: SiteCall) -> Result<BatchExit, NativeError> {
        let SiteCall {
            method,
            key,
            receiver,
            arguments,
            count,
            destination,
            ..
        } = call;
        let class = receiver.class.as_any().downcast_ref::<Class>();
        let called = class.and_then(|class| class.identity.upgrade());
        let scope = class.and_then(|class| {
            let table = self.classes.method_table(class);
            let extra = table.extra(table.get(key)?)?;
            extra.scope.upgrade()
        });
        let (Some(called), Some(scope)) = (called, scope) else {
            return Err(internal_error!("native method site"));
        };
        let signature = method.signature(&self.code);
        let callee = Callee {
            name: signature.name.clone(),
            parameters: signature.parameters.clone(),
            argument_binding: ArgumentBinding::Caller,
            target: CallTarget::Method {
                method,
                context: MethodContext {
                    receiver: Some(receiver),
                    scope,
                    called,
                    invocation: Invocation::Method,
                },
            },
        };
        super::pending::prepare_general(&mut self.call_stack, &mut self.registers, callee);
        let base = self.call_stack.top_call()?.base();
        for (index, argument) in arguments.into_iter().take(count).enumerate() {
            self.registers.put(base + index, argument);
        }
        if let Some(prepared) = self.call_stack.last_call_mut() {
            (0..count).for_each(|index| prepared.mark_sent(index, true));
        }
        Ok(BatchExit::NativeCall(destination))
    }

    /// Puts the caller back after its `CallMethod`, as if the site had not
    /// been tried.
    #[cold]
    #[inline(never)]
    fn write_out_site_call(&mut self, call: SiteCall) {
        if let Some(register) = call.taken_from {
            self.registers.put(register, Value::Object(call.receiver));
        }
        if let Some(frame) = self.call_stack.current_mut() {
            frame.set_ip(call.written_out);
        }
    }
}
