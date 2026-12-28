//! `function f($x) { $x++; return debug_backtrace(); }` shows the new value of $x.

use phera_value::{ArrayKey, PhpArray, Value};
use smallvec::SmallVec;

use crate::{
    Vm,
    calls::{frame::FrameView, registers::Arguments},
    classes::ClassTable,
    code_table::{CodeTable, FunctionIndex},
};

impl Vm {
    /// PHP snapshots live parameters and the original variadic list.
    /// `sensitive`: whether a parameter of the function may be sensitive.
    pub(super) fn trace_arguments(&mut self, depth: usize, sensitive: bool) -> Value {
        let Some(frame) = self.frame_at(depth) else {
            return Value::empty_array();
        };
        if let Some(slots) = frame.positional_arguments(sensitive) {
            return match slots.as_slice() {
                [] => Value::empty_array(),
                slots => {
                    let values = slots.iter().map(argument_value);
                    Value::from(PhpArray::from_values(values, slots.len()))
                }
            };
        }
        let snapshot = self.frame_trace_arguments(frame, sensitive);
        materialize_trace_arguments(&mut self.classes, snapshot)
    }

    /// `sensitive`: whether a parameter of the function may be sensitive.
    pub(crate) fn frame_trace_arguments(
        &self,
        frame: FrameView<'_>,
        sensitive: bool,
    ) -> TraceArguments {
        frame.snapshot_arguments(sensitive)
    }
}

impl<'a> FrameView<'a> {
    /// The registers of the arguments, when they are all that a trace shows:
    /// none is sensitive, named, surplus or kept elsewhere.
    #[inline]
    fn positional_arguments(self, sensitive: bool) -> Option<Arguments<'a>> {
        if sensitive
            || self.frame.has_extras()
            || self.frame.keeps_arguments()
            || self.function().argument_layout == phera_bytecode::ArgumentLayout::Variadic
        {
            return None;
        }
        let count = self
            .supplied_arguments()
            .min(self.function().parameters.len());
        Some(self.registers.values(self.base(), count))
    }

    /// Snapshot from the live register window, including in the interpreter loop.
    pub(super) fn snapshot_arguments(self, sensitive: bool) -> TraceArguments {
        let frame = self;
        if let Some(slots) = frame.positional_arguments(sensitive) {
            // The ordinary positional window already has its final size.
            // Fill the inline case without a growable iterator or a heap buffer.
            let capture = |slot: &Option<Value>| (None, argument_value(slot), false);
            return match slots.as_slice() {
                [] => TraceArguments::new(),
                [one] => TraceArguments::from_buf([capture(one)]),
                many => many.iter().map(capture).collect(),
            };
        }
        let parameter_count =
            if frame.function().argument_layout == phera_bytecode::ArgumentLayout::Variadic {
                frame.argument_count()
            } else {
                frame.supplied_arguments()
            };
        snapshot_arguments(
            frame.code,
            frame.frame.function,
            parameter_count,
            &frame.registers.values(frame.base(), frame.count()),
            &frame
                .registers
                .values(frame.base() + frame.count(), frame.surplus()),
            frame.collected().map(|collected| &**collected),
        )
    }
}

/// What a trace shows of the argument in a register.
#[inline]
fn argument_value(slot: &Option<Value>) -> Value {
    match slot {
        None => Value::Null,
        Some(value @ Value::Reference(_)) => value.deref().clone(),
        Some(value) => value.duplicate(),
    }
}

pub(crate) type TraceArguments = SmallVec<[(Option<ArrayKey>, Value, bool); 1]>;

/// The argument window can belong to a live or a suspended PHP activation.
pub(crate) fn snapshot_arguments(
    code: &CodeTable,
    function: FunctionIndex,
    count: usize,
    slots: &[Option<Value>],
    extra: &[Option<Value>],
    original_variadic: Option<&PhpArray>,
) -> TraceArguments {
    let params = &code.function(function).parameters;
    let variadic = params.last().is_some_and(|parameter| parameter.variadic);
    let fixed = params.len() - usize::from(variadic);
    let mut snapshot = TraceArguments::new();
    for (index, slot) in slots.iter().take(fixed.min(count)).enumerate() {
        let value = slot
            .as_ref()
            .map_or(Value::Null, |value| value.deref().clone());
        let sensitive = crate::sensitive_parameters::is_sensitive_at(code, function, index);
        snapshot.push((None, value, sensitive));
    }
    if let Some(items) = original_variadic {
        let sensitive = crate::sensitive_parameters::is_sensitive_at(code, function, fixed);
        for (key, value) in items.iter() {
            let name = match key {
                ArrayKey::Interned(_) | ArrayKey::String(_) => Some(key),
                _ => None,
            };
            snapshot.push((name, value.deref().clone(), sensitive));
        }
    } else if !variadic {
        for slot in extra {
            let value = slot
                .as_ref()
                .map_or(Value::Null, |value| value.deref().clone());
            snapshot.push((None, value, false));
        }
    }
    snapshot
}

pub(crate) fn materialize_trace_arguments(
    classes: &mut ClassTable,
    snapshot: TraceArguments,
) -> Value {
    let mut arguments = PhpArray::with_capacity(snapshot.len());
    for (key, value, sensitive) in snapshot {
        let value = if sensitive {
            crate::sensitive_parameters::wrap_value(classes, value)
        } else {
            value
        };
        if let Some(key) = key {
            arguments.insert(key, value);
        } else {
            let _ = arguments.push(value);
        }
    }
    Value::from(arguments)
}
