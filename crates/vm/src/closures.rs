//! Native closure objects retain lexical bindings: `$f = function () use (&$x) { ++$x; };`.

use std::cell::RefCell;
use std::rc::Rc;

use foldhash::{HashMap, HashMapExt};
use smallvec::SmallVec;

use phera_bytecode::{CaptureKind, ClosureBinding, FunctionId, Reg};
use phera_extension_api::NativeError;
use phera_value::{Object, Value};

use crate::Vm;
use crate::calls::call_state::{CallTarget, Callee, ParameterSpec};
use crate::classes::MethodContext;
use crate::code_table::FunctionIndex;

/// A pending capture belongs to a frame, so throwing from its warning handler releases it.
pub(crate) struct PendingCapture {
    pub(crate) base: usize,
    pub(crate) value: Option<Value>,
}

/// Lexical bodies own captures; callable wrappers preserve the original function's static storage.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum ClosureOrigin {
    Lexical,
    Callable,
}

/// What a call of a closure object runs. Everything else about it is in the
/// [`ClosureState`]; this is what the call asks for first.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum ClosureEntry {
    /// A body written in PHP, in a window that keeps the closure object.
    Closure(FunctionIndex),
    /// The function of `format(...)`, called as `format()` is.
    Function(FunctionIndex),
    /// The method of `$user->name(...)`, with the closure's context.
    Method(FunctionIndex),
    /// The built-in function of `trim(...)`.
    Native(phera_extension_api::NativeId),
    /// Anything else, such as a method of a built-in class.
    Other,
}

impl ClosureEntry {
    /// What a closure with these three calls. Whoever changes one of them in
    /// a [`ClosureState`] asks again.
    pub(crate) fn of(
        origin: ClosureOrigin,
        callee: &Callee,
        context: Option<&MethodContext>,
    ) -> Self {
        use crate::calls::callback_binding::ArgumentBinding;
        use crate::classes::{Invocation, MethodBody};
        match &callee.target {
            // A function's closure runs as that function unless it was bound.
            CallTarget::User(function) if origin == ClosureOrigin::Lexical || context.is_some() => {
                Self::Closure(*function)
            }
            _ if matches!(callee.argument_binding, ArgumentBinding::Internal) => Self::Other,
            CallTarget::User(function) => Self::Function(*function),
            CallTarget::Native(id) => Self::Native(*id),
            CallTarget::Method { method, context } if context.invocation == Invocation::Method => {
                match method.body {
                    MethodBody::User(function) => Self::Method(function),
                    _ => Self::Other,
                }
            }
            _ => Self::Other,
        }
    }
}

const INLINE_CAPTURES: usize = 4;

pub(crate) type ClosureCaptures = SmallVec<[Option<Value>; INLINE_CAPTURES]>;

/// Each object owns its static cells independently of other evaluations of the same expression.
pub(crate) struct ClosureState {
    pub(crate) entry: ClosureEntry,
    pub(crate) origin: ClosureOrigin,
    pub(crate) callee: Rc<Callee>,
    pub(crate) captures: ClosureCaptures,
    pub(crate) context: Option<MethodContext>,
    pub(crate) binding: ClosureBinding,
    pub(crate) statics: Option<Rc<RefCell<HashMap<u16, Value>>>>,
}

/// The PHP function a closure object runs.
pub(crate) fn closure_function(object: &Rc<Object>) -> Option<crate::code_table::FunctionIndex> {
    let native = object.native.borrow();
    let state = native.as_ref()?.downcast_ref::<ClosureState>()?;
    state.callee.user_function()
}

impl Vm {
    /// Explicit uses copy values now; references create the cell even before its first assignment.
    pub(crate) fn capture(&mut self, source: Reg, kind: CaptureKind) -> Result<(), NativeError> {
        let value = match kind {
            CaptureKind::Value => Some(self.read_local(source)),
            CaptureKind::Quiet => self
                .current()
                .and_then(|frame| frame.slots(&self.registers).get(source.index()))
                .as_deref()
                .and_then(Option::as_ref)
                .map(|value| value.deref().clone()),
            CaptureKind::Reference => {
                let slot = self
                    .current_slot_mut(source)
                    .ok_or_else(|| internal_error!("capture slot"))?;
                captured_reference(slot)
            }
        };
        let base = self
            .current()
            .ok_or_else(|| internal_error!("capture frame"))?
            .base();
        self.closure_captures.push(PendingCapture { base, value });
        Ok(())
    }

    /// Code and signature are immutable; only the captured PHP values belong to this request.
    #[inline(never)]
    pub(crate) fn make_closure(
        &mut self,
        destination: Reg,
        function: FunctionId,
        binding: ClosureBinding,
    ) -> Result<(), NativeError> {
        let frame = *self
            .call_stack
            .current()
            .ok_or_else(|| internal_error!("closure frame"))?;
        let frame = crate::calls::frame_view::FrameView {
            frame,
            code: &self.code,
            extras: self.call_stack.current_extras(),
            called: self
                .call_stack
                .called(self.call_stack.depth().saturating_sub(1)),
            registers: &self.registers,
            classes: &self.classes,
        };
        let state = lexical_state(frame, function, binding, &mut self.closure_captures)?;
        let class = self
            .classes
            .closure_class()
            .ok_or_else(|| internal_error!("Closure class"))?;
        let object = allocate(&mut self.classes, class, state);
        self.set(destination, Value::Object(object));
        Ok(())
    }

    /// Native payload ownership gives each closure independent captures and static cells.
    pub(crate) fn allocate_closure(
        &mut self,
        state: ClosureState,
    ) -> Result<Rc<Object>, NativeError> {
        let class = self
            .classes
            .closure_class()
            .ok_or_else(|| internal_error!("Closure class"))?;
        Ok(allocate(&mut self.classes, class, Box::new(state)))
    }
}

pub(crate) fn allocate(
    classes: &mut crate::classes::ClassTable,
    class: Rc<crate::classes::Class>,
    state: Box<ClosureState>,
) -> Rc<Object> {
    classes.allocate_with_native(class, state)
}

/// Takes the last `count` captures, which are the new closure's.
fn take_captures(pending: &mut Vec<PendingCapture>, count: usize) -> Option<ClosureCaptures> {
    let first = pending.len().checked_sub(count)?;
    let mut inline = [const { None }; INLINE_CAPTURES];
    let Some(slots) = inline.get_mut(..count) else {
        return Some(
            pending
                .drain(first..)
                .map(|capture| capture.value)
                .collect(),
        );
    };
    for slot in slots.iter_mut().rev() {
        *slot = pending.pop()?.value;
    }
    Some(ClosureCaptures::from_buf_and_len(inline, count))
}

pub(crate) fn lexical_state(
    frame: crate::calls::frame_view::FrameView<'_>,
    function: FunctionId,
    binding: ClosureBinding,
    pending: &mut Vec<PendingCapture>,
) -> Result<Box<ClosureState>, NativeError> {
    let main = frame.code.facts(frame.frame.function).unit_first;
    let (index, _) = frame
        .code
        .declared_facts(main, function.index())
        .ok_or_else(|| internal_error!("closure body"))?;
    let body = frame.code.function(index);
    let capture_count = body.captures as usize;
    let statics = (!body.statics.is_empty()).then(|| Rc::new(RefCell::new(HashMap::new())));
    let context = frame.method().map(|mut context| {
        context.invocation = crate::classes::Invocation::Method;
        if binding == ClosureBinding::Static {
            context.receiver = None;
        }
        context
    });
    let callee = frame.cache().closure_signature(function.index(), || {
        Rc::new(closure_callee(frame.code, index))
    });
    let captures = match capture_count {
        0 => ClosureCaptures::new(),
        count => take_captures(pending, count).ok_or_else(|| internal_error!("capture count"))?,
    };
    Ok(Box::new(ClosureState {
        entry: ClosureEntry::Closure(index),
        origin: ClosureOrigin::Lexical,
        callee,
        context,
        binding,
        captures,
        statics,
    }))
}

/// The variables a closure object captured, for describing where a value
/// was found (see `crate::snapshot`); empty for any other object.
pub(crate) fn captured_values(object: &phera_value::Object) -> Vec<Value> {
    let Ok(native) = object.native_payload() else {
        return Vec::new();
    };
    native
        .as_ref()
        .and_then(|state| state.downcast_ref::<ClosureState>())
        .map(|state| state.captures.iter().flatten().cloned().collect())
        .unwrap_or_default()
}

impl ClosureState {
    /// PHP clone and bind copy the current static values into independent reference cells.
    pub(crate) fn duplicate(&self) -> Self {
        let callee = if self.origin == ClosureOrigin::Lexical {
            Rc::clone(&self.callee)
        } else {
            let mut callee = (*self.callee).clone();
            if let CallTarget::Magic(target) = &mut callee.target {
                // Each closure owns its magic receiver for cycle collection.
                *target = Rc::new((**target).clone());
            }
            Rc::new(callee)
        };
        let statics = self.statics.as_ref().map(|statics| {
            let copied = statics
                .borrow()
                .iter()
                .map(|(key, value)| {
                    let cloned = match value {
                        Value::Reference(reference) if Rc::strong_count(reference) > 1 => {
                            value.clone()
                        }
                        _ => Value::Reference(Rc::new(RefCell::new(value.deref().clone()))),
                    };
                    (*key, cloned)
                })
                .collect();
            Rc::new(RefCell::new(copied))
        });
        Self {
            entry: self.entry,
            origin: self.origin,
            callee,
            captures: self.captures.clone(),
            context: self.context.clone(),
            binding: self.binding,
            statics,
        }
    }
}

impl Vm {
    /// Function-derived closures share the original named function's statics.
    pub(crate) fn lexical_closure(&self) -> Option<Rc<Object>> {
        let object = self.current()?.closure()?;
        let lexical = object
            .native
            .borrow()
            .as_ref()
            .and_then(|state| state.downcast_ref::<ClosureState>())
            .is_some_and(|state| state.origin == ClosureOrigin::Lexical);
        lexical.then(|| object.clone())
    }
}

/// The callee of a closure's body; captured values stay in each closure object.
pub(crate) fn closure_callee(
    code: &crate::code_table::CodeTable,
    function: FunctionIndex,
) -> Callee {
    let unit = code.unit(function);
    let body = code.function(function);
    let parameters: Vec<ParameterSpec> = body
        .parameters
        .iter()
        .map(|parameter| ParameterSpec::user(unit, parameter))
        .collect();
    Callee {
        argument_binding: crate::calls::callback_binding::ArgumentBinding::Caller,
        name: body.name.as_str().into(),
        parameters: parameters.into(),
        target: CallTarget::User(function),
    }
}

pub(crate) fn captured_reference(slot: &mut Option<Value>) -> Option<Value> {
    if !slot.as_ref().is_some_and(Value::is_reference) {
        let value = slot.take().unwrap_or_default();
        *slot = Some(Value::Reference(Rc::new(RefCell::new(value))));
    }
    slot.clone()
}
