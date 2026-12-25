//! Snapshot ordinary PHP frames without allocating their PHP arrays.

use std::cell::{Cell, OnceCell};

use phera_value::{ArrayKey, DeferredProperty, PhpArray, Value};
use smallvec::SmallVec;

use super::{Field, Fields, FrameFields, TraceArguments, add_function, name_value};
use crate::calls::frame::FrameView;
use crate::exception_rendering::RenderedFrame;
use crate::recursion_memory::{HeldTrace, LONG_TRACE};
use crate::unit_caches::TraceName;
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

/// The entry of one call. All but the arguments are values that exist
/// anyway: copying them is a load and a store each.
struct TraceFrame {
    file: Value,
    line: u32,
    function: Value,
    class: Option<Value>,
    /// A method of an object, not a static one.
    instance: bool,
    arguments: Option<TraceArguments>,
}

impl TraceFrame {
    fn new(callee: FrameView<'_>, caller: FrameView<'_>) -> (Self, bool) {
        let file = caller.cache().trace_file(caller.unit());
        let line = caller.line() as u32;
        if let Some(name) = TraceName::of(callee.code, callee.frame.function) {
            let frame = Self {
                file,
                line,
                function: name.function.clone(),
                class: name.class.clone(),
                instance: name.class.is_some() && callee.this().is_some(),
                arguments: None,
            };
            return (frame, name.sensitive);
        }
        let mut fields = Fields::default();
        add_function(&mut fields, callee, false);
        let frame = Self {
            file,
            line,
            function: fields.get(Field::Function).cloned().unwrap_or_default(),
            class: fields.get(Field::Class).cloned(),
            instance: callee.this().is_some(),
            arguments: None,
        };
        (frame, true)
    }

    fn into_array(self) -> PhpArray {
        let mut fields = Fields::default();
        fields.put(Field::File, self.file);
        fields.put(Field::Line, Value::Int(i64::from(self.line)));
        fields.put(Field::Function, self.function);
        if let Some(class) = self.class {
            fields.put(Field::Class, class);
            fields.put(
                Field::Type,
                name_value(if self.instance { "->" } else { "::" }),
            );
        }
        if let Some(arguments) = self.arguments {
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
        fields.into_array()
    }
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
        let mut has_sensitive = false;
        for caller in stack {
            // Includes/eval and suspended native calls have their own trace entries.
            if callee.function_id().is_none()
                || callee.extras.invoked.is_some()
                || callee
                    .extras
                    .property_hook
                    .as_deref()
                    .is_some_and(|hook| hook.native_trace().is_some())
            {
                return None;
            }
            let (mut frame, sensitive) = TraceFrame::new(callee, caller);
            if !vm.error_handlers.trace_ignore_args {
                frame.arguments = Some(if redact {
                    TraceArguments::new()
                } else {
                    vm.frame_trace_arguments(callee, sensitive)
                });
                has_sensitive |= sensitive;
            }
            frames.push(frame);
            callee = caller;
        }
        // No code called a shutdown function: "[internal function]".
        if callee.function_id().is_some() {
            return None;
        }
        // A sensitive wrapper has a PHP object identity. Allocate it while capturing,
        // even if the trace array will never be read.
        for frame in frames.iter_mut().filter(|_| has_sensitive) {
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

impl DeferredTrace {
    /// Adds the line of each frame to `text`, without building the array,
    /// and says how many those are. `None` when it is an array already.
    pub(crate) fn write_lines(&self, text: &mut String, string_limit: usize) -> Option<usize> {
        if self.materialized.get().is_some() {
            return None;
        }
        let frames = self.frames.take();
        for (index, frame) in frames.iter().enumerate() {
            let line = Value::Int(i64::from(frame.line));
            let arguments = frame.arguments.iter().flatten();
            RenderedFrame {
                location: Some((&frame.file, Some(&line))),
                class: frame.class.as_ref(),
                kind: match (&frame.class, frame.instance) {
                    (None, _) => None,
                    (Some(_), true) => Some("->"),
                    (Some(_), false) => Some("::"),
                },
                function: Some(&frame.function),
            }
            .write(
                text,
                index,
                arguments.map(|(key, value, _)| (key.clone().unwrap_or(ArrayKey::Int(0)), value)),
                string_limit,
            );
        }
        let lines = frames.len();
        self.frames.set(frames);
        Some(lines)
    }
}

impl DeferredProperty for DeferredTrace {
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }

    fn value(&self) -> &Option<Value> {
        self.materialized.get_or_init(|| {
            let frames = self.frames.take();
            let len = frames.len();
            if let Some(held) = &self.held {
                held.resize(len * FRAME_ARRAY_BYTES);
            }
            Some(Value::from(PhpArray::from_values(
                frames
                    .into_iter()
                    .map(|frame| Value::from(frame.into_array())),
                len,
            )))
        })
    }

    fn release(self: Box<Self>, work: &mut Vec<Value>) {
        if let Some(trace) = self.materialized.into_inner().flatten() {
            work.push(trace);
            return;
        }
        for frame in self.frames.into_inner().into_iter().rev() {
            for (_, value, _) in frame.arguments.into_iter().flatten().rev() {
                if matches!(
                    value,
                    Value::Array(_) | Value::Object(_) | Value::Reference(_) | Value::Resource(_)
                ) {
                    work.push(value);
                }
            }
        }
    }
}
