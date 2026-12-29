//! Native closure objects retain lexical bindings: `$f = function () use (&$x) { ++$x; };`.

use phera_value::Shared;
use std::cell::RefCell;
use std::rc::Rc;

use foldhash::{HashMap, HashMapExt};
use smallvec::SmallVec;

use phera_bytecode::{CaptureKind, ClosureBinding, FunctionId, Reg};
use phera_extension_api::NativeError;
use phera_value::{Object, Value};

use crate::Vm;
use crate::calls::call_state::{CallTarget, Callee, ParameterSpec};
use crate::calls::callback_binding::ArgumentBinding;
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

    /// Whether a closure keeps a description of what it runs.
    pub(crate) fn is_described(self) -> bool {
        matches!(self, Self::Native(_) | Self::Other)
    }
}

const INLINE_CAPTURES: usize = 4;

pub(crate) type ClosureCaptures = SmallVec<[Option<Value>; INLINE_CAPTURES]>;

/// Each object owns its static cells independently of other evaluations of the same expression.
pub(crate) struct ClosureState {
    pub(crate) entry: ClosureEntry,
    pub(crate) origin: ClosureOrigin,
    pub(crate) binding: ClosureBinding,
    /// What a closure runs that has no function written in PHP, or one that
    /// is called in a way of its own. For the others `entry` has the number
    /// of the function, which says the rest ([`Self::describe`]).
    pub(crate) described: Option<Rc<Callee>>,
    pub(crate) captures: ClosureCaptures,
    pub(crate) context: Option<MethodContext>,
    pub(crate) statics: Option<Rc<RefCell<HashMap<u16, Value>>>>,
}

/// The PHP function a closure object runs.
pub(crate) fn closure_function(
    object: &Shared<Object>,
) -> Option<crate::code_table::FunctionIndex> {
    let native = object.native.borrow();
    let state = native.as_ref()?.downcast_ref::<ClosureState>()?;
    state.user_function()
}

impl ClosureState {
    /// The closure of `format(...)`, a function written in PHP.
    pub(crate) fn of_function(function: FunctionIndex) -> Self {
        Self {
            entry: ClosureEntry::Function(function),
            origin: ClosureOrigin::Callable,
            binding: ClosureBinding::Bound,
            described: None,
            context: None,
            captures: ClosureCaptures::new(),
            statics: None,
        }
    }

    /// The closure of `$user->name(...)`, a method written in PHP.
    pub(crate) fn of_method(function: FunctionIndex, context: MethodContext) -> Self {
        Self {
            entry: ClosureEntry::Method(function),
            origin: ClosureOrigin::Callable,
            binding: match context.receiver {
                Some(_) => ClosureBinding::Bound,
                None => ClosureBinding::Static,
            },
            described: None,
            context: Some(context),
            captures: ClosureCaptures::new(),
            statics: None,
        }
    }

    /// The function written in PHP that this closure runs.
    pub(crate) fn user_function(&self) -> Option<FunctionIndex> {
        match self.entry {
            ClosureEntry::Closure(function)
            | ClosureEntry::Function(function)
            | ClosureEntry::Method(function) => Some(function),
            ClosureEntry::Native(_) => None,
            ClosureEntry::Other => self.described.as_ref()?.user_function(),
        }
    }

    /// The name in messages and dumps. A function's closure that was bound is
    /// in the scope it was bound in: `Closure::format`.
    pub(crate) fn shown_name(
        &self,
        code: &crate::code_table::CodeTable,
    ) -> Result<String, NativeError> {
        let name = self.describe(code)?.name;
        Ok(match (self.entry, &self.context) {
            (ClosureEntry::Closure(_), Some(context)) if self.origin == ClosureOrigin::Callable => {
                format!("{}::{name}", context.scope.name)
            }
            _ => name.to_string(),
        })
    }

    /// The target of a closure that keeps its description.
    pub(crate) fn target(&self) -> Option<&CallTarget> {
        Some(&self.described.as_ref()?.target)
    }

    /// Everything about what this closure runs, for the general path.
    pub(crate) fn describe(
        &self,
        code: &crate::code_table::CodeTable,
    ) -> Result<Callee, NativeError> {
        if let Some(callee) = &self.described {
            return Ok((**callee).clone());
        }
        let function = self
            .user_function()
            .ok_or_else(|| internal_error!("the function of a closure"))?;
        if !matches!(self.entry, ClosureEntry::Method(_)) {
            let mut callee = (*function_callee(code, function)).clone();
            if self.origin == ClosureOrigin::Callable {
                callee.argument_binding = ArgumentBinding::Dynamic;
            }
            return Ok(callee);
        }
        let context = self
            .context
            .clone()
            .ok_or_else(|| internal_error!("the class of a method closure"))?;
        let method = context
            .scope
            .method_running(code, function)
            .cloned()
            .ok_or_else(|| internal_error!("the method of a closure"))?;
        let signature = method.signature(code);
        Ok(Callee {
            argument_binding: ArgumentBinding::Dynamic,
            name: signature.name.clone(),
            parameters: signature.parameters.clone(),
            target: CallTarget::Method { method, context },
        })
    }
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
    ) -> Result<Shared<Object>, NativeError> {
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
) -> Shared<Object> {
    classes.allocate_with_native(class, state)
}

/// The closure that a frame of `$closure->call($user)` runs, which no PHP
/// code sees: an object without an id, as PHP takes none for it either.
pub(crate) fn unnumbered(
    classes: &crate::classes::ClassTable,
    state: ClosureState,
) -> Option<Shared<Object>> {
    let mut closure = Object::new(0, classes.closure_class()?);
    *closure.native.get_mut() = Some(Box::new(state));
    Some(Shared::new(closure))
}

/// Takes the last `count` captures, which are the new closure's.
fn take_captures(pending: &mut Vec<PendingCapture>, count: usize) -> Option<ClosureCaptures> {
    let first = pending.len().checked_sub(count)?;
    if count > INLINE_CAPTURES {
        let captures = pending.drain(first..).map(|capture| capture.value);
        return Some(captures.collect());
    }
    // Each one moves out of the list whole, the last one first, so nothing
    // is left behind there to drop.
    let mut inline = [const { None }; INLINE_CAPTURES];
    for slot in inline[..count].iter_mut().rev() {
        *slot = pending.pop()?.value;
    }
    Some(ClosureCaptures::from_buf_and_len(inline, count))
}

/// The class context of a closure made in `frame`: its scope, and its `$this`
/// unless the closure is static. The frame is asked once for each.
#[inline]
fn lexical_context(
    frame: &crate::calls::frame_view::FrameView<'_>,
    binding: ClosureBinding,
) -> Option<MethodContext> {
    use crate::calls::prepared_call::CallKind;
    if frame.frame.kind() == CallKind::Function {
        return None;
    }
    let window = frame.context();
    let index = window.scope_index()?;
    let scope = frame.classes.class(index);
    let this = window.this();
    let called = match this {
        // Nearly always the scope itself, or a class with a number.
        Some(this) if this.class.class_index() == index.number() => scope.clone(),
        _ => window.called().unwrap_or_else(|| scope.clone()),
    };
    Some(MethodContext {
        receiver: this.filter(|_| binding != ClosureBinding::Static).cloned(),
        called,
        scope: scope.clone(),
        invocation: crate::classes::Invocation::Method,
    })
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
    let context = lexical_context(&frame, binding);
    let captures = match capture_count {
        0 => ClosureCaptures::new(),
        // Move a lone capture directly into the inline buffer without
        // initializing the unused slots or reversing the capture list.
        1 => {
            let mut captures = ClosureCaptures::new();
            captures.push(
                pending
                    .pop()
                    .ok_or_else(|| internal_error!("capture count"))?
                    .value,
            );
            captures
        }
        count => take_captures(pending, count).ok_or_else(|| internal_error!("capture count"))?,
    };
    Ok(Box::new(ClosureState {
        entry: ClosureEntry::Closure(index),
        origin: ClosureOrigin::Lexical,
        binding,
        described: None,
        context,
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
        self.duplicate_in(self.context.clone())
    }

    /// The same, bound to another `$this` and scope.
    pub(crate) fn duplicate_in(&self, context: Option<MethodContext>) -> Self {
        let described = self.described.as_ref().map(|shared| {
            let mut callee = Rc::clone(shared);
            match &callee.target {
                CallTarget::Magic(target) => {
                    // Each closure owns its magic receiver for cycle
                    // collection.
                    let target = CallTarget::Magic(Rc::new((**target).clone()));
                    Rc::make_mut(&mut callee).target = target;
                }
                CallTarget::Method { .. } => {
                    Rc::make_mut(&mut callee);
                }
                _ => {}
            }
            callee
        });
        let statics = self.statics.as_ref().map(|statics| {
            let copied = statics
                .borrow()
                .iter()
                .map(|(key, value)| {
                    let cloned = match value {
                        Value::Reference(reference) if Shared::strong_count(reference) > 1 => {
                            value.clone()
                        }
                        _ => Value::Reference(Shared::new(RefCell::new(value.deref().clone()))),
                    };
                    (*key, cloned)
                })
                .collect();
            Rc::new(RefCell::new(copied))
        });
        Self {
            entry: self.entry,
            origin: self.origin,
            binding: self.binding,
            described,
            captures: self.captures.clone(),
            context,
            statics,
        }
    }
}

impl Vm {
    /// Function-derived closures share the original named function's statics.
    pub(crate) fn lexical_closure(&self) -> Option<Shared<Object>> {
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

/// The description of a function written in PHP, which all its closures share.
pub(crate) fn function_callee(
    code: &crate::code_table::CodeTable,
    function: FunctionIndex,
) -> Rc<Callee> {
    let build = || Rc::new(closure_callee(code, function));
    match code.local(function) {
        Some(local) => code.cache(function).closure_signature(local, build),
        None => build(),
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
        *slot = Some(Value::Reference(Shared::new(RefCell::new(value))));
    }
    slot.clone()
}
