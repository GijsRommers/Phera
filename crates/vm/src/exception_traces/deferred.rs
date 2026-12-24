//! Snapshot ordinary PHP frames without allocating their PHP arrays.

use std::cell::{Cell, OnceCell};

use phera_value::{DeferredProperty, PhpArray, Value};
use smallvec::SmallVec;

use super::{Field, Fields, FrameFields, TraceArguments, add_function, add_location};
use crate::recursion_memory::{HeldTrace, LONG_TRACE};
use crate::{Vm, exceptions::TraceOrigin};

/// About what the array of one frame takes: the array itself, a few entries
/// and the array of the arguments.
const FRAME_ARRAY_BYTES: usize = 400;

pub(crate) struct DeferredTrace {
    frames: Cell<SmallVec<[TraceFrame; 1]>>,
    materialized: OnceCell<Option<Value>>,
    /// Counts a long trace for `memory_limit`.
    held: Option<Box<HeldTrace>>,
}

struct TraceFrame {
    fields: Fields,
    arguments: Option<TraceArguments>,
}

impl DeferredTrace {
    pub(crate) fn capture(vm: &mut Vm, origin: TraceOrigin, redact: bool) -> Option<Self> {
        let depth = vm.call_stack.depth();
        if depth <= 1
            || vm.active_fiber.is_some()
            || !vm.generator_traces.is_empty()
            || vm.call_stack.has_looped_sites()
            || !vm.native_callback_sites.is_empty()
            || vm.error_handlers.warning_site.is_some()
            || vm.request_end.shutting_down
            || (matches!(origin, TraceOrigin::Engine) && vm.failed_native.is_some())
        {
            return None;
        }
        let mut frames = SmallVec::<[TraceFrame; 1]>::with_capacity(depth - 1);
        let mut stack = vm.frames().rev();
        let mut callee = stack.next()?;
        for caller in stack {
            // Includes/eval and suspended native calls have their own trace entries.
            if callee.function_id().is_none()
                || callee
                    .extras
                    .property_hook
                    .as_deref()
                    .is_some_and(|hook| hook.native_trace().is_some())
            {
                return None;
            }
            let mut fields = Fields::default();
            add_location(&mut fields, caller);
            add_function(&mut fields, callee, false);
            let arguments = if vm.error_handlers.trace_ignore_args {
                None
            } else if redact {
                Some(TraceArguments::new())
            } else {
                Some(vm.frame_trace_arguments(callee))
            };
            frames.push(TraceFrame { fields, arguments });
            callee = caller;
        }
        // No code called a shutdown function: "[internal function]".
        if callee.function_id().is_some() {
            return None;
        }
        // A sensitive wrapper has a PHP object identity. Allocate it while capturing,
        // even if the trace array will never be read.
        for frame in &mut frames {
            if let Some(arguments) = &mut frame.arguments {
                for (_, value, sensitive) in arguments {
                    if *sensitive {
                        *value = crate::sensitive_parameters::wrap_value(
                            &mut vm.classes,
                            std::mem::take(value),
                        );
                    }
                }
            }
        }
        let held = vm.hold_trace(depth - 1, size_of::<TraceFrame>());
        Some(Self {
            frames: Cell::new(frames),
            materialized: OnceCell::new(),
            held,
        })
    }

    /// A long trace that is an array already.
    #[cold]
    pub(crate) fn hold_array(vm: &Vm, trace: &Value) -> Option<Self> {
        let Value::Array(frames) = trace else {
            return None;
        };
        Some(Self {
            frames: Cell::default(),
            held: Some(vm.hold_trace(frames.len(), FRAME_ARRAY_BYTES)?),
            materialized: OnceCell::from(Some(trace.clone())),
        })
    }
}

impl Vm {
    #[inline]
    fn hold_trace(&self, frames: usize, bytes: usize) -> Option<Box<HeldTrace>> {
        (frames >= LONG_TRACE).then(|| Box::new(self.call_stack.memory.hold_trace(frames * bytes)))
    }
}

impl DeferredProperty for DeferredTrace {
    fn value(&self) -> &Option<Value> {
        self.materialized.get_or_init(|| {
            let frames = self.frames.take();
            let len = frames.len();
            if let Some(held) = &self.held {
                held.resize(len * FRAME_ARRAY_BYTES);
            }
            Some(Value::from(PhpArray::from_values(
                frames.into_iter().map(|frame| {
                    let TraceFrame {
                        mut fields,
                        arguments,
                    } = frame;
                    if let Some(arguments) = arguments {
                        let mut args = PhpArray::with_capacity(arguments.len());
                        for (key, value, _) in arguments {
                            if let Some(key) = key {
                                args.insert(key, value);
                            } else {
                                let _ = args.push(value);
                            }
                        }
                        fields.put(Field::Args, Value::from(args));
                    }
                    Value::from(fields.into_array())
                }),
                len,
            )))
        })
    }

    fn release(self: Box<Self>, work: &mut Vec<Value>) {
        if let Some(trace) = self.materialized.into_inner().flatten() {
            work.push(trace);
        } else {
            work.extend(
                self.frames
                    .into_inner()
                    .into_iter()
                    .rev()
                    .flat_map(|frame| {
                        frame
                            .arguments
                            .into_iter()
                            .flatten()
                            .rev()
                            .filter_map(|(_, value, _)| {
                                matches!(
                                    value,
                                    Value::Array(_)
                                        | Value::Object(_)
                                        | Value::Reference(_)
                                        | Value::Resource(_)
                                )
                                .then_some(value)
                            })
                    }),
            );
        }
    }
}
