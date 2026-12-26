//! Calls that leave compiled code: into another body, or into the
//! interpreter and back.
//!
//! ```text
//! body F ──call_method_slow──> lookup ──> body g          no frame at all
//!                                    └──> run_batch(g)    frames for F and g
//! ```
//!
//! The interpreter runs the callee in a loop of its own that ends when the
//! callee returns, so F goes on in compiled code. What that loop cannot do
//! (await something, load a class, run a destructor) ends the arrangement:
//! the callee's frames are lifted off, F and its callers hand over their
//! registers, and the outer interpreter continues as if it had made every
//! one of those calls.

use phera_bytecode::{NameId, Reg, TypeMask, Visibility};
use phera_extension_api::{FunctionEntry, NativeError};
use phera_value::{ArrayKey, Object, PhpArray, Value};
use smallvec::SmallVec;
use std::cell::RefCell;
use std::rc::Rc;

use super::abi::{Aot2Exit, Aot2Site, Aot2Val, NO_THIS, ShadowFrame};
use super::frames::{Entered, Leave, MAX_ARGUMENTS, SHADOWS, call_at};
use super::program::Kind;
use super::targets::Found;
use super::world::{Query, Target};
use crate::Vm;
use crate::calls::call_execution::CallEntry;
use crate::calls::call_view::CallView;
use crate::calls::execution_loop::BatchExit;
use crate::calls::fast_magic::copy_plain;
use crate::calls::frame::Frame;
use crate::calls::native_loop_starts::LoopBuiltin;
use crate::calls::pending::php_window;
use crate::calls::prepared_call::CallKind;
use crate::classes::method_table::MethodKind;
use crate::classes::{Class, ClassIndex, MethodBody};
use crate::closures::ClosureState;
use crate::code_table::FunctionIndex;
use crate::exceptions::Thrown;
use crate::function_facts::FunctionShape;

/// Marks the number of an interned string among method names.
const COMPUTED: u32 = 1 << 31;

/// Turns of the work budget a callee gets before other tasks have to.
const TURNS: u32 = 16;

/// What a callee gets as `$this` or as `static::`.
#[derive(Clone, Copy, Debug)]
pub(super) enum This {
    None,
    Object(u32),
    Class(ClassIndex),
}

/// A PHP function with its receiver.
#[derive(Clone, Copy)]
pub(super) struct PhpCall {
    pub(super) function: FunctionIndex,
    pub(super) this: This,
    pub(super) kind: CallKind,
}

impl Vm {
    /// The waiting frame a slow call is made from.
    #[inline(always)]
    pub(super) fn calling(&self) -> Option<(FunctionIndex, ShadowFrame)> {
        let frame = self.aot2.shadows.last()?.frame;
        Some((self.aot2_function(frame.func_id)?, frame))
    }

    /// The register the call being made puts its result in.
    pub(super) fn result_register(&self) -> Option<Reg> {
        let (function, frame) = self.calling()?;
        Some(call_at(&self.code, function, frame.resume_pc as usize)?.dst)
    }

    // Lookups.

    /// [`Self::found_method`] for a computed name.
    pub(super) fn named_method(
        &mut self,
        receiver: Aot2Val,
        name: Aot2Val,
        func: u32,
    ) -> Option<Found> {
        if !receiver.is_object() {
            return None;
        }
        // Numbers of interned strings and of the program's names do not mix.
        match name.interned_id() {
            Some(id) if id < COMPUTED => {
                self.remembered_method(receiver, (id | COMPUTED, func), |vm| {
                    vm.find_named_method(receiver, name, func)
                })
            }
            _ => self.find_named_method(receiver, name, func),
        }
    }

    #[inline(never)]
    fn find_named_method(&mut self, receiver: Aot2Val, name: Aot2Val, func: u32) -> Option<Found> {
        let mut temp = Value::Null;
        let name = self.request_heap().view(name, &mut temp).as_str_bytes()?;
        let mut buffer = [0; 64];
        let name = std::str::from_utf8(name).ok()?;
        let name = crate::class_member_queries::lowercase_method(name, &mut buffer)?;
        let object = self.request_heap().object(receiver.handle())?;
        let class = object.class.as_any().downcast_ref::<Class>()?;
        if !class.methods.contains_key(name) {
            let scope = self.aot2_scope(func);
            let hidden = scope.is_some_and(|it| self.classes.class(it).methods.contains_key(name));
            return (!hidden).then(|| self.magic_method(class)).flatten();
        }
        // A method of the class, so its name has a key.
        self.method_with_key(receiver, phera_bytecode::name_keys::key(name), func)
    }

    pub(super) fn visible_method(
        &self,
        class: &Class,
        key: phera_bytecode::NameKey,
        func: u32,
        statics: bool,
    ) -> Option<FunctionIndex> {
        let packed = self.classes.method_table(class).get(key)?;
        if packed.is_abstract()
            || packed.is_static() != statics
            || !matches!(packed.kind(), MethodKind::User)
        {
            return None;
        }
        let scope = self.aot2_scope(func);
        let visible = match packed.visibility() {
            Visibility::Public => true,
            Visibility::Private => packed.declaring.is_valid() && scope == Some(packed.declaring),
            Visibility::Protected => {
                packed.declaring.is_valid()
                    && scope.is_some_and(|scope| {
                        self.classes
                            .class(scope)
                            .is_related_to(self.classes.class(packed.declaring))
                    })
            }
        };
        let shadowed = scope.is_some_and(|scope| {
            self.classes
                .method_table(self.classes.class(scope))
                .private(key)
                .is_some_and(|private| private.declaring != packed.declaring)
        });
        if !visible || shadowed {
            return None;
        }
        packed.user_function()
    }

    /// The called class of a waiting frame.
    pub(super) fn called_by(&self, frame: ShadowFrame) -> Option<ClassIndex> {
        if frame.flags & ShadowFrame::STATIC_CLASS != 0 {
            return self.aot2.class_index(frame.this_handle);
        }
        let object = self.request_heap().object(frame.this_handle)?;
        let class = object.class.as_any().downcast_ref::<Class>()?;
        Some(class.index)
    }

    // Arguments.

    /// The argument as parameter `index` takes it, borrowed, or `None` when
    /// PHP would convert or refuse it.
    #[inline]
    fn fitted(&self, function: FunctionIndex, index: usize, value: Aot2Val) -> Option<Aot2Val> {
        let facts = self.code.facts(function);
        if !facts.takes_value(index) {
            // A variable, for a parameter that takes one.
            let heap = self.request_heap();
            let fits = |value: &Value| {
                self.code.parameter_masks(function)[index].intersects(crate::types::own_type(value))
            };
            let takes = value.is_ref()
                && self.code.takes_reference(function, index)
                && (!facts.is_typed(index) || heap.within(value, fits) == Some(true));
            return takes.then_some(value);
        }
        if value.is_ref() {
            return None;
        }
        if !facts.is_typed(index) {
            return Some(value);
        }
        let mask = self.code.parameter_masks(function)[index];
        if u32::from(mask.0) & self.aot2_mask(value) != 0 {
            return Some(value);
        }
        if mask.intersects(TypeMask::FLOAT) && value.is_int48() {
            return Some(Aot2Val::float(value.small_int() as f64));
        }
        self.is_declared_object(function, index, value)
            .then_some(value)
    }

    /// Whether `value` is an object of a class parameter `index` declares.
    fn is_declared_object(&self, function: FunctionIndex, index: usize, value: Aot2Val) -> bool {
        let parameter = self.code.function(function).parameters.get(index);
        let Some(declared) = parameter.and_then(|parameter| parameter.ty) else {
            return false;
        };
        if !value.is_object() {
            return false;
        }
        let object = self.request_heap().cell(value.handle());
        crate::class_types::fast_class_type_matches(
            &self.code,
            &self.classes,
            function,
            declared,
            object,
        ) || crate::types::closure_for_callable(
            object,
            &self.code.unit(function).types[declared.index()],
        )
    }

    /// A complete window of by-value arguments: whether each typed one
    /// already is of a type its parameter declares. Only the typed
    /// parameters are visited, and the masks are fetched once.
    #[inline(always)]
    fn typed_arguments_fit(&self, function: FunctionIndex, args: &[Aot2Val]) -> bool {
        // At most `MAX_ARGUMENTS` of them, so the shift cannot overflow.
        let mut typed = self.code.facts(function).typed_parameters() & ((1u64 << args.len()) - 1);
        if typed == 0 {
            return true;
        }
        let masks = self.code.parameter_masks(function);
        while typed != 0 {
            let index = typed.trailing_zeros() as usize;
            typed &= typed - 1;
            if u32::from(masks[index].0) & self.aot2_mask(args[index]) == 0 {
                return false;
            }
        }
        true
    }

    #[inline(always)]
    pub(super) fn take_argument(&mut self, value: Aot2Val, moved: bool) -> Value {
        match moved {
            true => self.request_heap_mut().take(value),
            false => self.request_heap().export(value),
        }
    }

    // PHP callees.

    pub(super) fn call_php(&mut self, call: PhpCall, args: &[Aot2Val], take: u32) -> Aot2Exit {
        let facts = self.code.facts(call.function);
        let parameters = facts.parameters as usize;
        let count = args.len();
        if facts.shape != FunctionShape::Plain
            || count > parameters
            || count < facts.required as usize
            || parameters > MAX_ARGUMENTS
        {
            return match self.call_collecting(call, args, take) {
                Some(exit) => exit,
                None => self.call_bound(call, args, take),
            };
        }
        // A complete, by-value argument window already has the callee's
        // representation. Only padding and coercion need a second window.
        let mut small;
        let mut medium;
        let mut large;
        let words = if count == parameters
            && facts.takes_values_only()
            && !args.iter().any(|arg| arg.is_ref())
            && self.typed_arguments_fit(call.function, args)
        {
            args
        } else {
            // Use one fitting loop for every arity. Only initialize the
            // selected buffer, leaving defaults undefined for the callee.
            let buffer: &mut [Aot2Val] = match parameters {
                0..=4 => {
                    small = [Aot2Val::UNDEF; 4];
                    &mut small
                }
                5..=8 => {
                    medium = [Aot2Val::UNDEF; 8];
                    &mut medium
                }
                _ => {
                    large = [Aot2Val::UNDEF; MAX_ARGUMENTS];
                    &mut large
                }
            };
            for (index, &arg) in args.iter().enumerate() {
                let Some(word) = self.fitted(call.function, index, arg) else {
                    return self.call_bound(call, args, take);
                };
                buffer[index] = word;
            }
            &buffer[..parameters]
        };
        // For a trace, which counts the arguments in the caller's code.
        if std::mem::take(&mut self.aot2.spread)
            && let Some(caller) = self.aot2.shadows.last_mut()
        {
            caller.frame.flags |= (count as u32 + 1) << ShadowFrame::SENT_SHIFT;
        }
        let compiled = self.code.aot2().and_then(|code| code.entry(call.function));
        if let Some((number, body)) = compiled
            && self.aot2.shadows.len() < SHADOWS
            && self.are_wanted_words(words, body.wants)
            && let Some(this) = self.body_this(call.this)
        {
            // The caller has already transferred the taken words.
            let mut borrowed = !take & ((1u32 << count) - 1);
            while borrowed != 0 {
                let word = words[borrowed.trailing_zeros() as usize];
                borrowed &= borrowed - 1;
                if word.is_rc() {
                    self.request_heap_mut().inc(word);
                }
            }
            self.count_aot2_entry(number);
            let exit = (body.enter)(self, this, words);
            return match exit {
                Aot2Exit::Deopt { .. } => {
                    if count < parameters {
                        self.record_passed(count);
                    }
                    if self.leaves_to_outer_loop() {
                        return LEFT;
                    }
                    self.resume_body(exit, call.function, number)
                }
                exit => exit,
            };
        }
        self.flush_shadows();
        if self.check_frame_limit().is_err() {
            return Aot2Exit::DECLINED;
        }
        let start = self.registers.len();
        let base = start + call.kind.prefix();
        self.registers
            .grow_to(base + php_window(&self.code, call.function));
        self.put_this(call, start);
        for (index, word) in words[..count].iter().enumerate() {
            let value = self.take_argument(*word, take >> index & 1 != 0);
            self.registers.put(base + index, value);
        }
        let mut frame = Frame::of_kind(call.function, call.kind, base, None);
        if count < parameters {
            frame = frame.with_passed(count);
        }
        let stop = self.call_stack.depth();
        self.push_php_frame(frame);
        self.set_called_of(call);
        self.run_callee((stop, start), None, None)
    }

    /// Calls the body of a variadic function. `None` leaves everything as it
    /// was: there is no such body, or an argument to convert.
    fn call_collecting(&mut self, call: PhpCall, args: &[Aot2Val], take: u32) -> Option<Aot2Exit> {
        let (number, body) = self.code.aot2()?.entry(call.function)?;
        let facts = self.code.facts(call.function);
        let parameters = facts.parameters as usize;
        let fixed = parameters.checked_sub(1)?;
        if !body.collects
            || parameters > MAX_ARGUMENTS
            || args.len() < facts.required as usize
            || self.aot2.shadows.len() >= SHADOWS
        {
            return None;
        }
        let mut words = [Aot2Val::UNDEF; MAX_ARGUMENTS];
        let count = args.len().min(fixed);
        for (index, &arg) in args[..count].iter().enumerate() {
            words[index] = self.fitted(call.function, index, arg)?;
        }
        let extra = &args[count..];
        let mask = u32::from(self.code.parameter_masks(call.function)[fixed].0);
        let fits = |&arg: &Aot2Val| {
            let is_typed = || {
                self.aot2_mask(arg) & mask != 0
                    || self.is_declared_object(call.function, fixed, arg)
            };
            !arg.is_ref() && (!facts.is_typed(fixed) || is_typed())
        };
        if !extra.iter().all(fits) {
            return None;
        }
        // Only the first ones can be more than their declared types.
        if !self.are_wanted_words(&words[..parameters], body.wants) {
            return None;
        }
        let this = self.body_this(call.this)?;
        if std::mem::take(&mut self.aot2.spread)
            && let Some(caller) = self.aot2.shadows.last_mut()
        {
            caller.frame.flags |= (args.len() as u32 + 1) << ShadowFrame::SENT_SHIFT;
        }
        words[fixed] = self.collected(extra, take.checked_shr(count as u32).unwrap_or(0));
        for (index, &word) in words[..count].iter().enumerate() {
            if take >> index & 1 == 0 && word.is_rc() {
                self.request_heap_mut().inc(word);
            }
        }
        self.count_aot2_entry(number);
        Some(match (body.enter)(self, this, &words[..parameters]) {
            exit @ Aot2Exit::Deopt { .. } => {
                if args.len() < parameters {
                    self.record_passed(args.len());
                }
                if self.leaves_to_outer_loop() {
                    return Some(LEFT);
                }
                self.resume_body(exit, call.function, number)
            }
            exit => exit,
        })
    }

    /// See [`super::abi::Aot2Runtime::collect`].
    pub(super) fn collected(&mut self, args: &[Aot2Val], take: u32) -> Aot2Val {
        if args.is_empty() {
            return Aot2Val::EMPTY_ARR;
        }
        let values = args.iter().enumerate().map(|(index, &arg)| {
            self.take_argument(arg, take.checked_shr(index as u32).unwrap_or(0) & 1 != 0)
        });
        let array = PhpArray::from_values(values, args.len());
        self.request_heap_mut().import(Value::Array(Rc::new(array)))
    }

    fn body_this(&self, this: This) -> Option<u32> {
        match this {
            This::None => Some(NO_THIS),
            This::Object(handle) => Some(handle),
            This::Class(class) => {
                Some(self.aot2.class_number(class)).filter(|&class| class != super::abi::NO_CLASS)
            }
        }
    }

    fn put_this(&mut self, call: PhpCall, start: usize) {
        if let This::Object(handle) = call.this
            && let Some(object) = self.request_heap().object(handle)
        {
            self.registers.put(start, Value::Object(object.clone()));
        }
    }

    fn set_called_of(&mut self, call: PhpCall) {
        if let This::Class(called) = call.this
            && self.code.facts(call.function).class() != Some(called)
        {
            self.call_stack.set_called(called);
        }
    }

    /// The same call through the interpreter's own binding of arguments.
    #[cold]
    #[inline(never)]
    fn call_bound(&mut self, call: PhpCall, args: &[Aot2Val], take: u32) -> Aot2Exit {
        self.call_prepared(args, take, |vm| {
            let this = match call.this {
                This::Object(handle) => {
                    vm.request_heap().object(handle).cloned().map(Value::Object)
                }
                _ => None,
            };
            crate::calls::php_windows::push_php_call(
                &vm.code,
                (&mut vm.call_stack, &mut vm.registers),
                call.function,
                call.kind,
                (call.kind != CallKind::Function).then_some(this),
            );
            if let This::Class(called) = call.this
                && vm.code.facts(call.function).class() != Some(called)
                && let Some(prepared) = vm.call_stack.last_call_mut()
            {
                prepared.called = Some(called);
            }
            Ok(())
        })
    }

    /// Makes a call as `Init`, the sends and `Call` do, from the frame of
    /// the waiting body.
    #[inline(never)]
    pub(super) fn call_prepared(
        &mut self,
        args: &[Aot2Val],
        take: u32,
        prepare: impl FnOnce(&mut Self) -> Result<(), NativeError>,
    ) -> Aot2Exit {
        self.flush_shadows();
        let stop = self.call_stack.depth();
        let start = self.registers.len();
        let calls = self.call_stack.call_depth();
        // A lookup that fails is repeated by the interpreter, which reports
        // it; so is a call that would bind a variable.
        if prepare(self).is_err() || self.lacks_reference(args) {
            self.call_stack.truncate_calls(calls);
            self.registers.truncate(start);
            return Aot2Exit::DECLINED;
        }
        let Some(destination) = self.result_register() else {
            self.call_stack.truncate_calls(calls);
            self.registers.truncate(start);
            return Aot2Exit::DECLINED;
        };
        for (index, &arg) in args.iter().enumerate() {
            let mut value = self.take_argument(arg, take >> index & 1 != 0);
            if arg.is_ref() && !self.takes_variable(index) {
                let plain = value.deref().clone();
                value = plain;
            }
            if let Err(error) = self.store_sent_value(index, value) {
                return self.run_callee((stop, start), Some(Err(error)), None);
            }
        }
        match self.enter_prepared_call(None) {
            Ok(CallEntry::Php) => self.run_callee((stop, start), None, None),
            Ok(CallEntry::PrepareArguments) => {
                self.suspend((stop, start), Ok(BatchExit::BindCall(destination)))
            }
            Ok(CallEntry::Native) => {
                let result = self.call_lean_native(destination);
                self.after_native((stop, start), result, destination)
            }
            Err(error) => self.run_callee((stop, start), Some(Err(error)), None),
        }
    }

    /// A built-in that writes to variables of the waiting body, called as
    /// `Init`, the sends and `Call` do: one with callbacks, with more
    /// arguments than a link describes, or with one to convert. `refs` marks
    /// the variables. Each gets back what the call left in it.
    #[inline(never)]
    pub(super) fn native_by_frame(
        &mut self,
        entry: FunctionEntry,
        args: &mut [Aot2Val],
        take: u32,
        refs: u32,
    ) -> Aot2Exit {
        if args.len() > MAX_ARGUMENTS {
            return Aot2Exit::DECLINED;
        }
        self.flush_shadows();
        let place = (self.call_stack.depth(), self.registers.len());
        let calls = self.call_stack.call_depth();
        let callee = self.code.native_callee(entry);
        let is_variable = |index: usize| refs >> index & 1 != 0;
        let destination = match self.prepare_call(callee) {
            Ok(()) if self.binds_variables(args.len(), is_variable) => self.result_register(),
            _ => None,
        };
        let Some(destination) = destination else {
            self.call_stack.truncate_calls(calls);
            self.registers.truncate(place.1);
            return Aot2Exit::DECLINED;
        };
        let mut cells: SmallVec<[(usize, Rc<RefCell<Value>>); 2]> = SmallVec::new();
        let mut sent = Ok(());
        for (index, arg) in args.iter_mut().enumerate() {
            let value = if is_variable(index) && !arg.is_ref() {
                let word = std::mem::replace(arg, Aot2Val::UNDEF);
                let cell = Rc::new(RefCell::new(self.request_heap_mut().take(word)));
                cells.push((index, cell.clone()));
                Value::Reference(cell)
            } else {
                let value = self.take_argument(*arg, take >> index & 1 != 0);
                match value {
                    Value::Reference(cell) if !is_variable(index) => cell.borrow().clone(),
                    value => value,
                }
            };
            if sent.is_ok() {
                sent = self.store_sent_value(index, value);
            }
        }
        let exit = match sent.and_then(|()| self.enter_prepared_call(None)) {
            Ok(CallEntry::Native) => {
                let result = self.call_lean_native(destination);
                self.after_native(place, result, destination)
            }
            Ok(CallEntry::Php) => self.run_callee(place, None, None),
            Ok(CallEntry::PrepareArguments) => {
                self.suspend(place, Ok(BatchExit::BindCall(destination)))
            }
            Err(error) => self.run_callee(place, Some(Err(error)), None),
        };
        let mut shared = false;
        for (index, cell) in cells {
            args[index] = match Rc::try_unwrap(cell).map(RefCell::into_inner) {
                Ok(value) => self.request_heap_mut().import(value),
                Err(cell) => {
                    shared = true;
                    self.request_heap_mut().import_reference(cell)
                }
            };
        }
        match shared {
            true => self.leave_with_reference(exit),
            false => exit,
        }
    }

    /// A variable became a reference that something else holds too, and the
    /// body has code for it as a value only.
    #[cold]
    pub(super) fn leave_with_reference(&mut self, exit: Aot2Exit) -> Aot2Exit {
        match exit {
            Aot2Exit::Return(word) => {
                self.aot2.answer = Some(self.request_heap_mut().take(word));
            }
            Aot2Exit::Exception => {
                if let Some(Value::Object(object)) = self.aot2.exception.take() {
                    self.aot2.leave = Some(Err(Thrown::from_object(object).into_error()));
                }
            }
            Aot2Exit::Deopt { .. } => {}
        }
        LEFT
    }

    /// Whether the prepared call takes exactly these arguments by reference.
    fn binds_variables(&self, count: usize, is_variable: impl Fn(usize) -> bool) -> bool {
        CallView::top(&self.code, &self.call_stack).is_ok_and(|view| !view.is_extract())
            && (0..count).all(|index| self.takes_variable(index) == is_variable(index))
    }

    /// Whether the prepared call takes a variable where the body sent a value.
    fn lacks_reference(&self, args: &[Aot2Val]) -> bool {
        let Ok(view) = CallView::top(&self.code, &self.call_stack) else {
            return true;
        };
        view.is_extract()
            || (0..args.len()).any(|index| !args[index].is_ref() && self.takes_variable(index))
    }

    /// Whether parameter `index` of the prepared call is by reference.
    fn takes_variable(&self, index: usize) -> bool {
        CallView::top(&self.code, &self.call_stack).is_ok_and(|view| {
            let parameters = view.parameters();
            parameters
                .receiving(index)
                .is_some_and(|parameter| parameters.by_reference(parameter))
        })
    }

    /// What a native call the VM ran from a waiting frame answered: its
    /// value is in that frame's `destination`, or its callbacks run next.
    pub(super) fn after_native(
        &mut self,
        place: (usize, usize),
        result: Result<Option<BatchExit>, NativeError>,
        destination: Reg,
    ) -> Aot2Exit {
        let result = match result {
            Ok(Some(exit)) => self.settle(exit, place.0),
            result => result,
        };
        match result {
            Ok(None) if self.call_stack.depth() > place.0 => {
                self.run_callee(place, None, Some(destination))
            }
            // It goes on with the pending callbacks, in the interpreter.
            Ok(None) if self.native_loop_waits() => self.suspend(place, Ok(BatchExit::Handlers)),
            Ok(None) => self.native_result(destination),
            Ok(Some(exit)) => self.suspend(place, Ok(exit)),
            Err(error) => self.run_callee(place, Some(Err(error)), None),
        }
    }

    fn native_result(&mut self, destination: Reg) -> Aot2Exit {
        if !self.error_handlers.stores.is_empty() {
            // The interpreter stores it once the handlers have run.
            self.note_reason(|| "a handler before a result".to_owned());
            return LEFT;
        }
        let value = self.call_stack.current().copied().and_then(|frame| {
            self.registers
                .take_defined(frame.base() + destination.index())
        });
        self.finish_callee(value.unwrap_or_default())
    }

    /// Whether only the outer loop can go on with what the bodies left for.
    /// Each body on the way there keeps what it recorded, and nothing is
    /// put back in between: with thousands of frames above thousands of
    /// waiting bodies that would take seconds.
    #[cold]
    fn leaves_to_outer_loop(&self) -> bool {
        match &self.aot2.leave {
            None
            | Some(Ok(BatchExit::Returned(_) | BatchExit::Yield | BatchExit::GeneratorTracking)) => {
                false
            }
            Some(Ok(_)) => !self.aot2.recorded.is_empty(),
            Some(Err(error)) => !self.aot2.recorded.is_empty() && self.is_for_outer_loop(error),
        }
    }

    /// Whether something has to run before this error finds its handler.
    fn is_for_outer_loop(&self, error: &NativeError) -> bool {
        crate::autoload::ClassMiss::is(error)
            || !self.error_handlers.pending.is_empty()
            || self.generator_releases_pending()
            || self.object_ids.has_due()
            || self.destructors_due()
    }

    /// A body the runtime called left: the interpreter finishes it.
    #[cold]
    #[inline(never)]
    fn resume_body(&mut self, exit: Aot2Exit, function: FunctionIndex, number: u32) -> Aot2Exit {
        // It refused to start, or the interpreter already finished it where
        // it left (`Aot2Finish`) and had to stop there.
        if self.aot2.recorded.is_empty() {
            return exit;
        }
        self.count_aot2_leave(function, number);
        self.flush_shadows();
        let place = (self.call_stack.depth(), self.registers.len());
        let first = self.rebuild(false);
        self.run_callee(place, first, None)
    }

    /// Runs the frames above `stop` until the lowest of them returns.
    /// `first` is what has to be dealt with before. `native`: they are the
    /// callbacks of a built-in, whose result goes to this register.
    pub(super) fn run_callee(
        &mut self,
        place: (usize, usize),
        mut first: Option<Leave>,
        native: Option<Reg>,
    ) -> Aot2Exit {
        let stop = place.0;
        let mut turns = 0;
        loop {
            let callback = native.is_some() && first.is_none() && self.at_callback_start();
            let exit = match first.take() {
                Some(exit) => Some(exit),
                None if callback => self.run_aot2(stop),
                None => None,
            };
            let exit = match exit {
                Some(exit) => exit,
                None => {
                    debug_assert!(self.call_stack.depth() > stop);
                    let mut work = std::mem::take(&mut self.aot2.work);
                    let exit = self.run_batch(stop, &mut work);
                    self.aot2.work = work;
                    exit
                }
            };
            if let Some(destination) = native
                && self.call_stack.depth() == stop
                && !self.native_loop_waits()
                && let Ok(
                    BatchExit::Returned(_)
                    | BatchExit::Handlers
                    | BatchExit::Destructors
                    | BatchExit::Yield,
                ) = exit
            {
                return self.native_result(destination);
            }
            let error = match exit {
                Ok(BatchExit::Returned(value)) => return self.finish_callee(value),
                Ok(BatchExit::GeneratorTracking) => continue,
                Ok(BatchExit::Yield) if turns < TURNS => {
                    turns += 1;
                    continue;
                }
                Ok(exit) => return self.suspend(place, Ok(exit)),
                Err(error) => error,
            };
            if self.is_for_outer_loop(&error) {
                return self.suspend(place, Err(error));
            }
            let error = self.materialize_error(error);
            let Err(error) = self.handle_exception(error, stop) else {
                continue;
            };
            return match thrown(error) {
                Ok(object) if self.aot2_world_holds() => {
                    self.aot2.exception = Some(Value::Object(object));
                    Aot2Exit::Exception
                }
                Ok(object) => self.suspend(place, Err(Thrown::from_object(object).into_error())),
                Err(error) => self.suspend(place, Err(error)),
            };
        }
    }

    /// A callee returned. Compiled code goes on with the value, unless
    /// something has to run first or its assumptions no longer hold.
    #[inline]
    pub(super) fn finish_callee(&mut self, value: Value) -> Aot2Exit {
        if self.destructors_due()
            || self.pending_callbacks
            || self.generator_releases_pending()
            || self.object_ids.has_due()
            || !self.aot2_world_holds()
        {
            self.note_reason(|| "a destructor, a handler or a declaration".to_owned());
            self.aot2.answer = Some(value);
            return LEFT;
        }
        let value = match value {
            reference @ Value::Reference(_) => reference.deref().clone(),
            value => value,
        };
        Aot2Exit::Return(self.request_heap_mut().import(value))
    }

    /// Why bodies are about to leave, for the statistics.
    #[inline]
    fn note_reason(&mut self, reason: impl FnOnce() -> String) {
        if self.code.aot2().is_some_and(|code| code.program.records()) {
            self.aot2.reason = reason();
        }
    }

    /// Ends the arrangement: every waiting body hands over its frame, and
    /// the interpreter goes on with `leave` on top of them.
    #[cold]
    #[inline(never)]
    pub(super) fn suspend(&mut self, (stop, start): (usize, usize), leave: Leave) -> Aot2Exit {
        self.lift(stop, start);
        self.note_reason(|| match &leave {
            Ok(exit) => exit.describe(),
            Err(error) => format!("{error:?}"),
        });
        self.aot2.leave = Some(leave);
        LEFT
    }

    // The entry points of `Aot2Runtime`.

    pub(super) fn slow_method(
        &mut self,
        receiver: Aot2Val,
        name: u32,
        args: &[Aot2Val],
        take: u32,
    ) -> Aot2Exit {
        let Some((_, frame)) = self.calling() else {
            return Aot2Exit::DECLINED;
        };
        if !receiver.is_object() {
            return Aot2Exit::DECLINED;
        }
        let found = self.found_method(receiver, name, frame.func_id);
        if let Some(function) = found.and_then(Found::function) {
            let call = PhpCall {
                function,
                this: This::Object(receiver.handle()),
                kind: CallKind::Method,
            };
            return self.call_php(call, args, take);
        }
        if let Some(native) = found.and_then(Found::native)
            && let Some(exit) = self.call_native_on(native, receiver, args, take)
        {
            return exit;
        }
        if let Some(function) = found.and_then(Found::magic)
            && let Some((first, NameId(local))) = self.aot2_name(name)
            && let ArrayKey::Interned(name) = self.code.cache(first).names[local as usize].key
            && let name = self.request_heap_mut().import(Value::InternedStr(name))
            && let this = This::Object(receiver.handle())
            && let Some(exit) = self.call_magic((function, this), name, args, take)
        {
            return exit;
        }
        let Some(object) = self.request_heap().object(receiver.handle()) else {
            return Aot2Exit::DECLINED;
        };
        let Some(class) = object.class.as_any().downcast_ref::<Class>() else {
            return Aot2Exit::DECLINED;
        };
        // A generator's frame takes over the stack of the loop it runs in.
        if class.name == "Generator" {
            return Aot2Exit::DECLINED;
        }
        let Some((first, NameId(local))) = self.aot2_name(name) else {
            return Aot2Exit::DECLINED;
        };
        let object = object.clone();
        let name = self.code.unit(first).names[local as usize].clone();
        self.call_found(object, &name, args, take)
    }

    fn call_found(
        &mut self,
        object: Rc<Object>,
        name: &str,
        args: &[Aot2Val],
        take: u32,
    ) -> Aot2Exit {
        self.call_prepared(args, take, move |vm| {
            let class = vm.class_of_object(&object)?;
            let invocation = crate::classes::Invocation::Method;
            vm.prepare_method(class, Some(object), name, invocation)
        })
    }

    pub(super) fn slow_named(
        &mut self,
        receiver: Aot2Val,
        name: Aot2Val,
        args: &[Aot2Val],
        take: u32,
    ) -> Aot2Exit {
        let Some((_, frame)) = self.calling() else {
            return Aot2Exit::DECLINED;
        };
        if !receiver.is_object() || !name.is_string() {
            return Aot2Exit::DECLINED;
        }
        let found = self.named_method(receiver, name, frame.func_id);
        if let Some(function) = found.and_then(Found::function) {
            let call = PhpCall {
                function,
                this: This::Object(receiver.handle()),
                kind: CallKind::Method,
            };
            return self.call_php(call, args, take);
        }
        if let Some(native) = found.and_then(Found::native)
            && let Some(exit) = self.call_native_on(native, receiver, args, take)
        {
            return exit;
        }
        if let Some(function) = found.and_then(Found::magic)
            && let this = This::Object(receiver.handle())
            && let Some(exit) = self.call_magic((function, this), name, args, take)
        {
            return exit;
        }
        let Some(object) = self.request_heap().object(receiver.handle()).cloned() else {
            return Aot2Exit::DECLINED;
        };
        let mut temp = Value::Null;
        let written = self.request_heap().view(name, &mut temp).as_str_bytes();
        let Some(name) = written.and_then(|name| str::from_utf8(name).ok()) else {
            return Aot2Exit::DECLINED;
        };
        if object.class.name() == "Generator" {
            return Aot2Exit::DECLINED;
        }
        let name = name.to_owned();
        self.call_found(object, &name, args, take)
    }

    pub(super) fn slow_function(&mut self, symbol: u32, args: &[Aot2Val], take: u32) -> Aot2Exit {
        match self.aot2_target(symbol) {
            Target::Php(function) => {
                let call = PhpCall {
                    function,
                    this: This::None,
                    kind: CallKind::Function,
                };
                self.call_php(call, args, take)
            }
            Target::Native(id) => self.slow_native(id, args, take),
            Target::Intrinsic(query) => {
                if query == Query::ArrayMap
                    && let Some(exit) = self.answer_loop(LoopBuiltin::Map, args, take)
                {
                    return exit;
                }
                let Some((first, local)) = self.aot2_place(Kind::Symbol, symbol) else {
                    return Aot2Exit::DECLINED;
                };
                let symbol = &self.code.unit(first).symbols[local as usize];
                let name = symbol.fallback.as_ref().unwrap_or(&symbol.name).clone();
                self.call_prepared(args, take, move |vm| {
                    let callee = vm.resolve_callee(&name)?;
                    vm.prepare_call(callee)
                })
            }
            Target::None => Aot2Exit::DECLINED,
        }
    }

    pub(super) fn slow_body(
        &mut self,
        number: u32,
        this: u32,
        args: &[Aot2Val],
        take: u32,
    ) -> Aot2Exit {
        let is_static = number & Aot2Site::STATIC_CALLEE != 0;
        let Some(function) = self.aot2_function(number & !Aot2Site::STATIC_CALLEE) else {
            return Aot2Exit::DECLINED;
        };
        let (this, kind) = match self.code.facts(function).class() {
            None => (This::None, CallKind::Function),
            Some(_) if is_static => match self.aot2.class_index(this) {
                Some(called) => (This::Class(called), CallKind::Method),
                None => return Aot2Exit::DECLINED,
            },
            Some(_) => (This::Object(this), CallKind::Method),
        };
        let call = PhpCall {
            function,
            this,
            kind,
        };
        self.call_php(call, args, take)
    }

    pub(super) fn is_static_method(&self, function: FunctionIndex) -> bool {
        let class = self.code.facts(function).class();
        class.is_some_and(|class| {
            let methods = &self.classes.class(class).methods;
            methods.values().any(|method| {
                method.is_static && matches!(method.body, MethodBody::User(own) if own == function)
            })
        })
    }

    /// A native call that may replace locals of the body.
    pub(super) fn slow_refs(
        &mut self,
        symbol: u32,
        args: &mut [Aot2Val],
        take: u32,
        refs: u32,
    ) -> Aot2Exit {
        match self.aot2_target(symbol) {
            Target::Native(id) => self.native_with_references(id, args, take, refs),
            _ => Aot2Exit::DECLINED,
        }
    }

    pub(super) fn slow_value(&mut self, callee: Aot2Val, args: &[Aot2Val], take: u32) -> Aot2Exit {
        let callee = self.request_heap().export(callee);
        // `$f = 'func_get_args'; $f()` looks at the caller's frame.
        if let Some(name) = callee.as_str_bytes().and_then(|it| str::from_utf8(it).ok())
            && crate::intrinsics::Intrinsic::resolve_folded(&phera_extension_api::folded_name(
                name.trim_start_matches('\\'),
            ))
            .is_some()
        {
            return Aot2Exit::DECLINED;
        }
        if let Value::Object(closure) = &callee
            && let Some(exit) = self.call_closure(closure, args, take)
        {
            return exit;
        }
        self.call_prepared(args, take, move |vm| {
            if let Value::Object(object) = &callee {
                let parts = (&mut vm.call_stack, &mut vm.registers);
                if crate::calls::php_windows::push_closure_call(&vm.code, parts, object) {
                    return Ok(());
                }
            }
            let usage = crate::callables::CallableUse::Direct;
            let callee = vm.resolve_callable_for(&callee, usage)?;
            vm.prepare_call(callee)
        })
    }

    /// What a closure expression in the function `func` makes.
    pub(super) fn closure_object(
        &mut self,
        number: u32,
        (this, func): (u32, u32),
        flags: u32,
        captures: &[Aot2Val],
    ) -> Option<Rc<Object>> {
        use super::abi::{STATIC_AROUND, STATIC_CLOSURE};
        let function = self.aot2_function(number)?;
        let context = match self.aot2_scope(func) {
            None => None,
            Some(scope) => {
                let scope = self.classes.class(scope).clone();
                let (receiver, called) = if flags & STATIC_AROUND != 0 {
                    let called = self.aot2.class_index(this)?;
                    (None, self.classes.class(called).clone())
                } else {
                    let receiver = self.request_heap().object(this)?.clone();
                    let called = self.class_of_object(&receiver).ok()?;
                    (Some(receiver), called)
                };
                Some(crate::classes::MethodContext {
                    receiver: receiver.filter(|_| flags & STATIC_CLOSURE == 0),
                    scope,
                    called,
                    invocation: crate::classes::Invocation::Method,
                })
            }
        };
        self.settle_objects();
        let body = self.code.function(function);
        let statics = (!body.statics.is_empty()).then(Default::default);
        let first = self.code.facts(function).unit_first;
        let local = function.index() - self.code.declared(first, 0).index();
        let callee = self.code.cache(first).closure_signature(local, || {
            Rc::new(crate::closures::closure_callee(&self.code, function))
        });
        let heap = self.request_heap();
        let captures = captures
            .iter()
            .map(|&word| (!word.is_undef()).then(|| heap.export(word)))
            .collect();
        let binding = match flags & STATIC_CLOSURE {
            0 => phera_bytecode::ClosureBinding::Bound,
            _ => phera_bytecode::ClosureBinding::Static,
        };
        self.allocate_closure(ClosureState {
            entry: crate::closures::ClosureEntry::Closure(function),
            origin: crate::closures::ClosureOrigin::Lexical,
            callee,
            captures,
            context,
            binding,
            statics,
        })
        .ok()
    }

    /// Calls the compiled function of a closure with arguments it takes as
    /// they are.
    fn call_closure(
        &mut self,
        closure: &Rc<Object>,
        args: &[Aot2Val],
        take: u32,
    ) -> Option<Aot2Exit> {
        let function = crate::closures::closure_function(closure)?;
        let (number, body) = self.code.aot2()?.entry(function)?;
        let references = body.closure?.references;
        let facts = self.code.facts(function);
        let (parameters, required) = (facts.parameters as usize, facts.required as usize);
        let captures = usize::from(self.code.function(function).captures);
        let arity = parameters + captures;
        if facts.shape != FunctionShape::Plain
            || args.len() > parameters
            || args.len() < required
            || arity > MAX_ARGUMENTS
            || self.aot2.shadows.len() >= SHADOWS
        {
            return None;
        }
        let mut words = [Aot2Val::UNDEF; MAX_ARGUMENTS];
        for (index, &arg) in args.iter().enumerate() {
            words[index] = self.fitted(function, index, arg)?;
        }
        let sent = body
            .wants
            .partition_point(|want| (want.slot as usize) < parameters);
        let (wants, captured) = body.wants.split_at(sent);
        if !self.are_wanted_words(&words[..parameters], wants) {
            return None;
        }
        {
            let native = closure.native.borrow();
            let state = native.as_ref()?.downcast_ref::<ClosureState>()?;
            let agrees = |(index, value): (usize, &Option<Value>)| {
                let is_reference = matches!(value, Some(Value::Reference(_)));
                is_reference == (references >> index & 1 != 0)
            };
            if state.captures.len() != captures || !state.captures.iter().enumerate().all(agrees) {
                return None;
            }
            let fits = |want: &super::program::Wanted| {
                let value = state.captures[want.slot as usize - parameters].as_ref();
                value.is_some_and(|value| self.is_wanted(value, want))
            };
            if !captured.iter().all(fits) {
                return None;
            }
        }
        let this = self.entered_closure(function, closure)?;
        let native = closure.native.borrow();
        if let Some(state) = native.as_ref()?.downcast_ref::<ClosureState>() {
            for (word, value) in words[parameters..].iter_mut().zip(&state.captures) {
                if let Some(value) = value {
                    *word = self.request_heap_mut().import_any(value.clone());
                }
            }
        }
        drop(native);
        for (index, &word) in words[..args.len()].iter().enumerate() {
            if take >> index & 1 == 0 && word.is_rc() {
                self.request_heap_mut().inc(word);
            }
        }
        if std::mem::take(&mut self.aot2.spread)
            && let Some(caller) = self.aot2.shadows.last_mut()
        {
            caller.frame.flags |= (args.len() as u32 + 1) << ShadowFrame::SENT_SHIFT;
        }
        self.count_aot2_entry(number);
        self.enter_closure(closure.clone());
        let handle = match &this {
            Entered::Object(this) => this.handle(),
            Entered::Class(class) => *class,
            Entered::None => NO_THIS,
        };
        let mut exit = (body.enter)(self, handle, &words[..arity]);
        if matches!(exit, Aot2Exit::Deopt { .. }) {
            if args.len() < parameters {
                self.record_passed(args.len());
            }
            exit = self.resume_body(exit, function, number);
        }
        self.aot2.closures.pop();
        if let Entered::Object(this) = this {
            self.request_heap_mut().dec(this);
        }
        Some(exit)
    }

    pub(super) fn slow_clone(&mut self, object: Aot2Val) -> Aot2Exit {
        if !object.is_object() {
            return Aot2Exit::DECLINED;
        }
        // The copy's number may be that of an object only a scratch value holds.
        self.request_heap_mut().settle();
        let Some(original) = self.aot2.heap.object(object.handle()) else {
            return Aot2Exit::DECLINED;
        };
        let vm = (&self.code, &mut self.classes, &self.unset_typed_properties);
        let Some((copied, hook)) = copy_plain(vm, original, |_| true) else {
            return Aot2Exit::DECLINED;
        };
        let copy = self
            .request_heap_mut()
            .import(Value::Object(copied.clone()));
        let Some(function) = hook else {
            return Aot2Exit::Return(copy);
        };
        let call = PhpCall {
            function,
            this: This::Object(copy.handle()),
            kind: CallKind::Method,
        };
        let exit = self.call_php(call, &[], 0);
        match exit {
            Aot2Exit::Return(value) => {
                if value.is_rc() {
                    self.request_heap_mut().dec(value);
                }
                return Aot2Exit::Return(copy);
            }
            // Its frame, or its result, is the interpreter's now.
            Aot2Exit::Deopt { .. } if exit != Aot2Exit::DECLINED => match &mut self.aot2.answer {
                Some(answer) => *answer = Value::Object(copied),
                None => {
                    self.mark_left_callee(|extras| extras.returns_this = true);
                }
            },
            _ => {}
        }
        self.request_heap_mut().dec(copy);
        exit
    }

    pub(super) fn slow_construct(
        &mut self,
        object: Aot2Val,
        args: &[Aot2Val],
        take: u32,
    ) -> Aot2Exit {
        let Some(instance) = self.request_heap().object(object.handle()).cloned() else {
            return Aot2Exit::DECLINED;
        };
        let Some(class) = instance.class.as_any().downcast_ref::<Class>() else {
            return Aot2Exit::DECLINED;
        };
        let exit = match &class.constructor {
            None => {
                for (index, &arg) in args.iter().enumerate() {
                    if take >> index & 1 != 0 && arg.is_rc() {
                        self.request_heap_mut().dec(arg);
                    }
                }
                return Aot2Exit::Return(Aot2Val::NULL);
            }
            Some(method) => match method.body {
                MethodBody::User(function) if !method.is_static => {
                    let call = PhpCall {
                        function,
                        this: This::Object(object.handle()),
                        kind: CallKind::Constructor,
                    };
                    self.call_php(call, args, take)
                }
                _ => self.call_prepared(args, take, {
                    let instance = instance.clone();
                    |vm| vm.prepare_constructor(instance)
                }),
            },
        };
        match exit {
            // The object itself, when the interpreter ran the constructor.
            Aot2Exit::Return(value) => {
                if value.is_rc() {
                    self.request_heap_mut().dec(value);
                }
                Aot2Exit::Return(Aot2Val::NULL)
            }
            exit => exit,
        }
    }
}

impl BatchExit {
    /// For the statistics of compiled code.
    pub(crate) fn describe(&self) -> String {
        match self {
            Self::Instruction(instruction) => format!("{instruction:?}"),
            Self::NativeCall(_) => "a native call that may wait".to_owned(),
            Self::NativeView(..) => "a property getter".to_owned(),
            Self::NativeMethodHook(..) => "a property hook".to_owned(),
            Self::BindCall(_) => "an argument with __toString".to_owned(),
            Self::Compare(_) | Self::CompareBranch { .. } => "a comparison".to_owned(),
            Self::UndefinedBinary { .. } | Self::UndefinedBinaryBranch { .. } => {
                "an undefined operand".to_owned()
            }
            Self::Returned(_) => "a return".to_owned(),
            Self::GeneratorSuspended => "a generator".to_owned(),
            Self::Yield => "its share of time".to_owned(),
            Self::Handlers => "a handler".to_owned(),
            Self::Destructors => "a destructor".to_owned(),
            Self::GeneratorTracking => "the first generator".to_owned(),
        }
    }
}

/// A call after which the caller has to hand over its frame.
pub(super) const LEFT: Aot2Exit = Aot2Exit::Deopt { pc: 0 };

/// The thrown object of an error no frame handled, or the error itself when
/// it ends the script.
fn thrown(error: NativeError) -> Result<Rc<Object>, NativeError> {
    match error {
        NativeError::Unwind(payload) => match payload.0.downcast::<Thrown>() {
            Ok(thrown) => Ok(thrown.object),
            Err(payload) => Err(NativeError::Unwind(phera_extension_api::Unwind(payload))),
        },
        error => Err(error),
    }
}
