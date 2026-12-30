//! Calls of a value in Tier 2: `$scale($x)`, `call_user_func($scale, $x)`.
//!
//! ```php
//! $scale = fn (int $x) => $x * $factor;
//! for ($i = 0; $i < $n; $i++) {
//!     $sum += $scale($i);            // InitDynamicCall, SendLocal, Call: one op
//! }
//! ```
//!
//! The op reads what the closure calls (`ClosureEntry`) on every round, since
//! the variable may hold another one by then, and puts what the closure
//! captured into the callee's registers, above the arguments. The call itself
//! is the one every op shares (`run_fast`).
//!
//! The name of a function and `[$object, 'method']` are called the same way.
//! They keep nothing beside the frame but the `$this` of the method.
//!
//! The interpreter's window of a closure starts with the closure object. A
//! frame here has no place for it: while a closure runs, the register it was
//! called through still holds it, unless that is a PHP reference, which the
//! closure can assign to (`$fib = function ($n) use (&$fib) { ... }`). Only
//! then is the closure kept beside the frames (`FastStack::closures`).
//!
//! `$user->grade($a * 2)`, whose argument is worked out between the
//! `InitMethodCall` and the `Call`, is the same op, with the object in the
//! place of the closure (`MethodCall`).
//!
//! A call of a variable that anything can change, such as one of a script
//! outside its functions, makes a copy of it first in the interpreter. The op
//! makes none: that is only there again when the interpreter gets the frames.

use phera_value::Shared;
use std::sync::atomic::Ordering;

use phera_value::{Object, Value};

use crate::calls::closure_calls::{invoke_method, method_context};
use crate::calls::fast_callables::{Found, find_object_method};
use crate::calls::prepared_call::CallKind;
use crate::classes::{ClassIndex, ClassTable};
use crate::closures::{ClosureEntry, ClosureState};
use crate::code_table::{CodeTable, FunctionIndex};
use crate::fast_tier::oop::{self, FrameOop, OopTables, StaticEntry, Window};
use crate::fast_tier::stack::{Entered, FastFrame, FastStack, FreeSlots};
use crate::fast_tier::{
    FastEntry, FastFunction, MethodCall, Op, TAG_BOOL, TAG_FLOAT, TAG_HEAP, TAG_INT, TAG_NULL,
    TAG_UNINIT,
};
use crate::unit_caches::{SiteRecord, StaticSlot};

/// The most registers above the arguments that a call can fill: parameters
/// without an argument, and what the closure captured.
const MOST_FILLED: usize = 64;

/// How a call of a value enters its callee.
pub(crate) struct DynamicCall {
    pub(crate) function: FunctionIndex,
    pub(crate) this_slot: u32,
    pub(crate) entered: Entered,
    /// How many registers above the arguments have what they need.
    pub(crate) filled: u8,
    /// Whether one of them is not a plain scalar.
    pub(crate) has_heap: bool,
}

impl DynamicCall {
    /// A call that puts nothing in the callee's registers but its arguments.
    fn plain(function: FunctionIndex, this_slot: u32, entered: Entered) -> Self {
        Self {
            function,
            this_slot,
            entered,
            filled: 0,
            has_heap: false,
        }
    }
}

/// The frames that a call is made above, and the closures they keep.
pub(crate) struct Callers<'s> {
    pub(crate) running: FunctionIndex,
    pub(crate) waiting: &'s [FastFrame],
    pub(crate) closures: &'s mut Vec<Shared<Object>>,
}

/// What the value in register `callee` calls with `count` arguments. The
/// registers of its frame start at `first`: what a closure captured is put
/// there, above its parameters. `None`, with the caller's registers as they
/// were, for a call that the interpreter has to make.
///
/// The callee may still have to be compiled: then only the function is told.
#[inline(never)]
pub(crate) fn resolve<'a, const DUE: bool>(
    (code, classes): (&'a CodeTable, &ClassTable),
    table: &[FastEntry],
    tables: &mut OopTables<'a>,
    callers: Callers<'_>,
    window: Window<'_, DUE>,
    (callee, count, first): (u8, usize, usize),
) -> Option<DynamicCall> {
    if let Some(call) = (callee as usize).checked_sub(first) {
        let Some(FastEntry::Compiled(running)) = table.get(callers.running.index()) else {
            return None;
        };
        let tables = tables.of(code, running, &mut { OopTables::UNKNOWN });
        let call = *running.method_calls.get(call)?;
        return enter_method((code, classes), tables, (running, call), window);
    }
    let Window { t, v, heap, .. } = &window;
    if t[callee as usize] != TAG_HEAP {
        return None;
    }
    let register = v[callee as usize] as u32;
    let called = match heap.get(register as usize)?.as_ref()? {
        Value::Object(object) => Ok((Shared::clone(object), false)),
        // The closure may be gone from the variable when the call returns,
        // which then releases it.
        Value::Reference(_) if DUE => return None,
        Value::Reference(cell) => match &*cell.try_borrow().ok()? {
            Value::Object(object) => Ok((Shared::clone(object), true)),
            other => Err(crate::fast::duplicate(other)),
        },
        other => Err(crate::fast::duplicate(other)),
    };
    let (object, by_reference) = match called {
        Ok(object) => object,
        Err(other) => {
            let caller = (table, callers.running);
            return enter_named((code, classes), caller, &other, window);
        }
    };
    let Callers {
        running,
        waiting,
        closures,
    } = callers;
    let this = (!by_reference).then_some(register);
    let mut call = enter(
        (code, classes),
        table,
        tables,
        (running, waiting),
        window,
        (&object, this),
        (count, first),
    )?;
    if by_reference {
        call.entered = call.entered.keeping_closure();
        closures.push(object);
    }
    Some(call)
}

/// [`resolve`] for the `InitMethodCall` of `call`, in the function `running`.
/// What it found the last time holds for another object of that class.
///
/// A receiver that the frame takes leaves its register here. The call can
/// still turn out to be one for the interpreter: see [`give_back`].
#[inline(never)]
fn enter_method<const DUE: bool>(
    (code, classes): (&CodeTable, &ClassTable),
    tables: &FrameOop<'_>,
    (running, call): (&FastFunction, MethodCall),
    window: Window<'_, DUE>,
) -> Option<DynamicCall> {
    let MethodCall {
        init,
        receiver: register,
        taken,
    } = call;
    if window.t[register as usize] != TAG_HEAP {
        return None;
    }
    let slot = window.v[register as usize];
    let Some(Some(Value::Object(object))) = window.heap.get(slot as usize) else {
        return None;
    };
    if (classes.has_lazy_objects && object.lazy().is_some())
        || (taken && window.free_heap.keeps_slot(window.heap, slot))
    {
        return None;
    }
    let key = StaticSlot::key(running.index, init as usize);
    let known = &tables.cache.static_slots()[StaticSlot::place(key)];
    let class = SiteRecord::address(&object.class);
    let found = known.get();
    let function = if found.key == key && found.class == class {
        found.function
    } else {
        let caller = (running.index, tables.scope_index);
        let function = oop::method_of(code, classes, caller, init as usize, object)?;
        known.set(StaticSlot {
            key,
            function,
            entry: StaticEntry::Instance,
            class,
        });
        function
    };
    let entered = if taken {
        window.t[register as usize] = TAG_UNINIT;
        Entered::owning_this(CallKind::Method)
    } else {
        Entered::METHOD
    };
    Some(DynamicCall::plain(function, slot as u32, entered))
}

/// Puts the receiver back that [`enter_method`] took from its register, when
/// Tier 2 stops at the call in `running` after all. The register still has
/// the number of its slot, and nothing else empties it before the call.
#[cold]
pub(crate) fn give_back<const DUE: bool>(
    fast_stack: &mut FastStack<DUE>,
    running: &FastFunction,
    base: usize,
    at: usize,
) {
    if let Some(op) = running.ops.get(at)
        && op.op == Op::CallDynamic
        && let Some(call) = op.b.checked_sub(running.reg_count)
        && let Some(call) = running.method_calls.get(call as usize)
        && call.taken
    {
        let tag = &mut fast_stack.tags[base + call.receiver as usize];
        if *tag == TAG_UNINIT {
            *tag = TAG_HEAP;
        }
    }
}

/// [`resolve`] for `'name'` of a function, or `[$object, 'name']` of a method
/// that any caller may call.
#[inline(never)]
fn enter_named<const DUE: bool>(
    (code, classes): (&CodeTable, &ClassTable),
    (table, running): (&[FastEntry], FunctionIndex),
    callable: &Value,
    window: Window<'_, DUE>,
) -> Option<DynamicCall> {
    let Value::Array(pair) = callable else {
        let function = code.names.get(callable.as_str_bytes()?)?;
        return Some(DynamicCall::plain(function, u32::MAX, Entered::FUNCTION));
    };
    let scope = code.facts(running).class().or_else(|| {
        // The body of a closure.
        match table.get(running.index()) {
            Some(FastEntry::Compiled(fast)) => fast.closure_scope(),
            _ => None,
        }
    });
    let caller = scope.map(|class| classes.class(class).as_ref());
    let Found::Method {
        function,
        this: Some(this),
        ..
    } = find_object_method(classes, pair, caller)?
    else {
        return None;
    };
    let Window {
        heap, free_heap, ..
    } = window;
    let slot = put(heap, free_heap, Value::Object(this));
    let entered = Entered::owning_this(CallKind::Method);
    Some(DynamicCall::plain(function, slot, entered))
}

/// [`resolve`] for the callable `object`, in heap slot `register` if that is
/// sure to hold it until the call returns.
#[inline(always)]
fn enter<'a, const DUE: bool>(
    (code, classes): (&'a CodeTable, &ClassTable),
    table: &[FastEntry],
    tables: &mut OopTables<'a>,
    running: (FunctionIndex, &[FastFrame]),
    window: Window<'_, DUE>,
    (object, register): (&Shared<Object>, Option<u32>),
    (count, first): (usize, usize),
) -> Option<DynamicCall> {
    let Window {
        t,
        v,
        heap,
        free_heap,
        ..
    } = window;
    let native = object.native.try_borrow().ok()?;
    let Some(state) = native.as_ref() else {
        let function = invoke_method(classes, object)?;
        let (this_slot, entered) = match register {
            Some(register) => (register, Entered::METHOD),
            None => {
                let slot = put(heap, free_heap, Value::Object(Shared::clone(object)));
                (slot, Entered::owning_this(CallKind::Method))
            }
        };
        return Some(DynamicCall::plain(function, this_slot, entered));
    };
    let state = state.downcast_ref::<ClosureState>()?;
    let function = match state.entry {
        ClosureEntry::Closure(function) => function,
        ClosureEntry::Function(function) => {
            return Some(DynamicCall::plain(function, u32::MAX, Entered::FUNCTION));
        }
        ClosureEntry::Method(function) => {
            return match method_context(state)? {
                (Some(this), _) => {
                    let slot = put(heap, free_heap, Value::Object(this));
                    let entered = Entered::owning_this(CallKind::Method);
                    Some(DynamicCall::plain(function, slot, entered))
                }
                // A frame here does not say which class it was called for.
                (None, called) => (called == code.facts(function).class())
                    .then(|| DynamicCall::plain(function, u32::MAX, Entered::METHOD)),
            };
        }
        ClosureEntry::Native(_) | ClosureEntry::Other => return None,
    };
    let Some(FastEntry::Compiled(fast)) = table.get(function.index()) else {
        return Some(DynamicCall::plain(function, u32::MAX, Entered::CLOSURE));
    };
    let parameters = usize::from(fast.required) + usize::from(fast.optional);
    let filled = (parameters + state.captures.len()).checked_sub(count)?;
    if count > parameters || filled > MOST_FILLED {
        return None;
    }
    let (scope, this) = match &state.context {
        None => (None, None),
        Some(context) => {
            let scope = context.scope.index;
            // `static` is the class of `$this`, or else the scope.
            if context.receiver.is_none() && context.called.index != scope {
                return None;
            }
            (Some(scope), context.receiver.as_ref())
        }
    };
    if fast.closure_scope() != scope && !adopt_scope(code, fast, scope, tables, running) {
        return None;
    }
    t[first + count..first + parameters].fill(TAG_UNINIT);
    let mut has_heap = false;
    for (index, value) in state.captures.iter().enumerate() {
        let to = first + parameters + index;
        (t[to], v[to]) = match value {
            Some(Value::Int(number)) => (TAG_INT, *number as u64),
            Some(Value::Double(number)) => (TAG_FLOAT, number.get().to_bits()),
            Some(Value::Boolean(answer)) => (TAG_BOOL, u64::from(answer.get())),
            Some(Value::Null) => (TAG_NULL, 0),
            Some(other) => {
                has_heap = true;
                let slot = put(heap, free_heap, crate::fast::duplicate(other));
                (TAG_HEAP, u64::from(slot))
            }
            // An arrow function reads a variable that its parent never set.
            None => {
                has_heap = true;
                (TAG_UNINIT, 0)
            }
        };
    }
    let mut entered = Entered::CLOSURE;
    let mut this_slot = u32::MAX;
    if let Some(this) = this
        && fast.leaf_body.is_none()
    {
        this_slot = put(heap, free_heap, Value::Object(Shared::clone(this)));
        entered = Entered::owning_this(CallKind::Closure);
    }
    Some(DynamicCall {
        function,
        this_slot,
        entered,
        filled: filled as u8,
        has_heap,
    })
}

#[inline(always)]
pub(crate) fn put<const DUE: bool>(
    heap: &mut Vec<Option<Value>>,
    free_heap: &mut FreeSlots<DUE>,
    value: Value,
) -> u32 {
    if let Some(slot) = free_heap.pop() {
        heap[slot as usize] = Some(value);
        slot
    } else {
        heap.push(Some(value));
        heap.len() as u32 - 1
    }
}

/// Lets `fast`, the body of a closure, run in `scope`: a closure with the
/// same body ran in another class before (`Closure::bind`). `false` while a
/// frame of that one is there.
#[cold]
#[inline(never)]
fn adopt_scope(
    code: &CodeTable,
    fast: &FastFunction,
    scope: Option<ClassIndex>,
    tables: &mut OopTables<'_>,
    (running, waiting): (FunctionIndex, &[FastFrame]),
) -> bool {
    let function = fast.index;
    if running == function || waiting.iter().any(|at| at.function == function) {
        return false;
    }
    let number = scope.unwrap_or(ClassIndex::INVALID).number();
    fast.closure_scope.store(number, Ordering::Relaxed);
    tables.forget(function);
    if let Some(slots) = code.cache(function).static_slots.get() {
        for slot in slots.iter() {
            if slot.get().key >> 32 == u64::from(function.0) {
                slot.set(StaticSlot::EMPTY);
            }
        }
    }
    true
}

/// The object that a call of a value made its frame for, when that is written
/// back for the interpreter: from the variable it was called through.
pub(crate) fn closure_in(heap: &[Option<Value>], tag: u8, slot: u64) -> Option<Shared<Object>> {
    match heap.get(slot as usize)?.as_ref()? {
        Value::Object(object) if tag == TAG_HEAP => Some(Shared::clone(object)),
        _ => None,
    }
}

/// The `$this` of a closure.
pub(crate) fn closure_this(closure: &Object) -> Option<Value> {
    let native = closure.native.borrow();
    let state = native.as_ref()?.downcast_ref::<ClosureState>()?;
    let this = state.context.as_ref()?.receiver.as_ref()?;
    Some(Value::Object(Shared::clone(this)))
}
