//! Autoloaders run as ordinary frames.
//!
//! ```php
//! spl_autoload_register(function (string $class) { require "src/$class.php"; });
//! $invoice = new Invoice;    // the closure runs in the interpreter's loop
//! ```
//!
//! An instruction that finds no class unwinds with a
//! [`ClassMiss`]. Here the load becomes the innermost native loop
//! (`calls::native_loops`) of kind [`Kind::Load`]: its callbacks are the
//! registered autoloaders, one after the other, until one declares the class.
//! The instruction then runs again, as its operands are still in their
//! registers. Without this every load is an async call with an interpreter
//! of its own, and an application loads a hundred classes in a request.
//!
//! In a trace PHP shows the autoloader as called from the line that needed
//! the class. So a load has no callback site, unlike the built-ins.
//!
//! [`Vm::start_class_load`] leaves these to the async path
//! (`Vm::resume_class_fetch`): a class that waits for the types of its
//! signatures, Phera's bundled classes, pending error handlers or
//! destructors, and a first autoloader that is no plain PHP code. A later
//! one of that kind is called from the pending callbacks
//! ([`Vm::call_waiting_loader`]).

use phera_bytecode::Reg;
use phera_extension_api::NativeError;
use phera_value::{PhpString, Value};

use crate::Vm;
use crate::autoload::{ClassMiss, RequiredDeclaration};
use crate::calls::callback_binding::ArgumentOrigin;
use crate::calls::native_loop_callbacks::{by_value_code, callback_function};
use crate::calls::native_loops::{Kind, NativeLoop};

/// A class that the autoloaders are asked for.
pub(super) struct ClassLoad {
    /// What the instruction that needs the class unwound with.
    miss: ClassMiss,
    /// The name that the autoloaders are given.
    name: PhpString,
    /// The place in the live list of the next autoloader.
    next: usize,
    /// The entry in `Autoloaders::declaring` of the class declaration that
    /// waits for this load, if one does.
    declaring: Option<usize>,
    /// The next autoloader is called with the pending callbacks.
    pub(super) waits: bool,
}

impl Vm {
    /// Calls the first autoloader for the class that `error` misses, in a
    /// frame above the one that needs it. The error comes back when it is
    /// another one, or the load is left to the async path.
    #[cold]
    #[inline(never)]
    pub(crate) fn start_class_load(
        &mut self,
        error: NativeError,
        stop: usize,
    ) -> Result<(), NativeError> {
        let Some(name) = ClassMiss::loadable_name(&error) else {
            return Err(error);
        };
        let at_rest = self.call_stack.depth() > stop
            && self.debugger.is_none()
            && self.error_handlers.pending.is_empty()
            && !self.generator_releases_pending()
            && !self.destructors_due()
            && !self.native_loop_waits();
        if !at_rest
            || !self.asks_autoloaders(&name)
            || crate::bundled_classes::is_bundled_class_name(&name)
            || self.call_stack.nests_too_deep(&self.code)
        {
            return Err(error);
        }
        let callbacks = self.autoload.callbacks.iter();
        let first = callbacks
            .enumerate()
            .find_map(|(position, loader)| Some((position, loader.as_ref()?)));
        let Some((position, loader)) =
            first.filter(|(_, loader)| self.callback_runs_on_the_frame_stack(&loader.callee))
        else {
            return Err(error);
        };
        let callee = loader.callee.clone();
        if !self.autoload.active.insert(&name) {
            return Err(error);
        }
        let mut miss = ClassMiss::take(error)?;
        let declaring = self.enter_declaration(&mut miss);
        let depth = self.call_stack.depth() + 1;
        self.call_stack.native_loops.push(NativeLoop {
            load: Some(Box::new(ClassLoad {
                miss,
                name: name.clone(),
                next: position + 1,
                declaring,
                waits: false,
            })),
            // A load has no result: the instruction that needs it runs again.
            ..NativeLoop::new(depth, Reg(0), Kind::Load, callee)
        });
        self.enter_loader(name)
    }

    /// Enters the autoloader of the innermost load, which runs as an ordinary
    /// frame.
    fn enter_loader(&mut self, name: PhpString) -> Result<(), NativeError> {
        self.enter_loop_callback_with(&mut [Value::from(name)])
            .map_err(|error| self.end_failed_loop(error))
    }

    /// Goes on with the innermost load: an autoloader has returned. The list
    /// is read again each time, so that a loader can add and remove others.
    #[inline(never)]
    pub(super) fn call_next_loader(&mut self) -> Result<(), NativeError> {
        loop {
            let Some(state) = self.call_stack.native_loops.last_mut() else {
                return Err(internal_error!("class load"));
            };
            let Some(load) = &mut state.load else {
                return Err(internal_error!("class load"));
            };
            // Not `get`, which takes a backslash off: `\\Invoice` names no class.
            let declared = self.classes.last_declared_is(&load.name)
                || self.classes.get_unqualified(&load.name).is_some();
            let slot = self.autoload.callbacks.get(load.next);
            let Some(slot) = slot.filter(|_| !declared) else {
                return self.finish_class_load(declared);
            };
            load.next += 1;
            let Some(loader) = slot else {
                continue;
            };
            let name = load.name.clone();
            let callee = loader.callee.clone();
            state.origin = callee.argument_binding.origin(ArgumentOrigin::Callback);
            load.waits = !matches!(callback_function(&callee),
                Some(function) if by_value_code(&self.code, function));
            self.pending_callbacks |= load.waits;
            state.callee = callee;
            if load.waits {
                return Ok(());
            }
            return self.enter_loader(name);
        }
    }

    /// Whether the innermost load is to call its autoloader now, and not
    /// with the next pending callbacks.
    pub(super) fn take_waiting_loader(&mut self) -> bool {
        self.call_stack
            .native_loops
            .last_mut()
            .and_then(|state| state.load.as_deref_mut())
            .is_some_and(|load| std::mem::take(&mut load.waits))
    }

    /// Calls an autoloader that does not run as an ordinary frame: a
    /// built-in such as `spl_autoload()`, or `__callStatic`.
    pub(super) async fn call_waiting_loader(&mut self) -> Result<(), NativeError> {
        let (callee, name) = match self.call_stack.native_loops.last() {
            Some(NativeLoop {
                callee,
                load: Some(load),
                ..
            }) => (callee.clone(), Value::from(load.name.clone())),
            _ => return Err(internal_error!("class load")),
        };
        match self.invoke_resolved_callable(callee, [name]).await {
            Ok(_) => self.call_next_loader(),
            Err(error) => Err(self.end_failed_loop(error)),
        }
    }

    /// The class is there, or no autoloader is left: the instruction that
    /// needs it runs again, or fails.
    fn finish_class_load(&mut self, declared: bool) -> Result<(), NativeError> {
        let loops = &mut self.call_stack.native_loops;
        let load = loops.last_mut().and_then(|state| state.load.take());
        // In its place: the state is large, and nothing else of it is wanted.
        loops.truncate(loops.len().saturating_sub(1));
        let Some(load) = load else {
            return Err(internal_error!("class load"));
        };
        let ClassLoad {
            miss,
            name,
            declaring,
            ..
        } = *load;
        self.autoload.active.remove(&name);
        let result = if declared {
            self.note_autoload(&name);
            self.repeat_class_fetch()
        } else {
            Err(miss.error())
        };
        match declaring {
            Some(entry) => self.leave_declaration(entry, result),
            None => result,
        }
    }

    /// An autoloader of `load` threw. The answer is the class declaration
    /// that cannot do without it (`Vm::required_declaration_failure`).
    #[cold]
    #[inline(never)]
    pub(super) fn abandon_class_load(&mut self, load: &ClassLoad) -> Option<RequiredDeclaration> {
        self.autoload.active.remove(&load.name);
        self.take_declaration(load.declaring?)
    }
}
