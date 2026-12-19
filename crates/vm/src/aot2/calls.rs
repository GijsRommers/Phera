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

use phera_bytecode::{Instruction, NameId, Reg, SymbolId, TypeMask, Visibility};
use phera_extension_api::NativeError;
use phera_value::{Object, Value};
use std::rc::Rc;

use super::abi::{Aot2Exit, Aot2Val, NO_THIS, ShadowFrame};
use super::frames::{Leave, MAX_ARGUMENTS, SHADOWS, begun_at, call_at};
use super::program::Kind;
use super::world::{METHOD_CACHE, MethodCache, Target};
use crate::Vm;
use crate::calls::call_execution::CallEntry;
use crate::calls::call_view::CallView;
use crate::calls::execution_loop::BatchExit;
use crate::calls::fast_magic::copy_plain;
use crate::calls::frame::Frame;
use crate::calls::native_signature::{direct_site, reading_method, relative_reader, run_direct};
use crate::calls::pending::php_window;
use crate::calls::prepared_call::CallKind;
use crate::class_function::ClassFunction;
use crate::classes::method_table::MethodKind;
use crate::classes::{Class, ClassIndex, MethodBody};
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
    fn result_register(&self) -> Option<Reg> {
        let (function, frame) = self.calling()?;
        Some(call_at(&self.code, function, frame.resume_pc as usize)?.dst)
    }

    // Lookups.

    /// The PHP method a call of `name` on an object reaches from inside
    /// function `func`, when a plain call is all it takes.
    #[inline]
    pub(super) fn aot2_method(
        &mut self,
        receiver: Aot2Val,
        name: u32,
        func: u32,
    ) -> Option<FunctionIndex> {
        self.remembered_method(receiver, (name, func), |vm| {
            vm.find_aot2_method(receiver, name, func)
        })
    }

    /// `find`'s answer for this class, `name` (any number that stands for
    /// it) and the class of function `func`.
    #[inline(always)]
    fn remembered_method(
        &mut self,
        receiver: Aot2Val,
        (name, func): (u32, u32),
        find: impl FnOnce(&mut Self) -> Option<FunctionIndex>,
    ) -> Option<FunctionIndex> {
        let object = self.request_heap().object(receiver.handle())?;
        let class = object.class.class_index();
        let scope = self.aot2_scope(func).map_or(0, |scope| scope.number() + 1);
        let place = (class ^ name.wrapping_mul(0x9E37_79B1) >> 7 ^ scope) as usize % METHOD_CACHE;
        if let Some(cached) = self.aot2.methods.get(place)
            && (cached.class, cached.name, cached.scope) == (class, name, scope)
            && cached.function != 0
        {
            return Some(FunctionIndex(cached.function - 1));
        }
        let function = find(self)?;
        if let Some(slot) = self.aot2.methods.get_mut(place) {
            *slot = MethodCache {
                class,
                name,
                scope,
                function: function.0 + 1,
            };
        }
        Some(function)
    }

    #[inline(never)]
    fn find_aot2_method(&self, receiver: Aot2Val, name: u32, func: u32) -> Option<FunctionIndex> {
        let object = self.request_heap().object(receiver.handle())?;
        let class = object.class.as_any().downcast_ref::<Class>()?;
        let (first, name) = self.aot2_name(name)?;
        self.visible_method(class, self.code.unit_name_key(first, name), func, false)
    }

    /// [`Self::aot2_method`] for a computed name.
    pub(super) fn named_method(
        &mut self,
        receiver: Aot2Val,
        name: Aot2Val,
        func: u32,
    ) -> Option<FunctionIndex> {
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
    fn find_named_method(
        &self,
        receiver: Aot2Val,
        name: Aot2Val,
        func: u32,
    ) -> Option<FunctionIndex> {
        let object = self.request_heap().object(receiver.handle())?;
        let class = object.class.as_any().downcast_ref::<Class>()?;
        let mut temp = Value::Null;
        let name = self.request_heap().view(name, &mut temp).as_str_bytes()?;
        let mut buffer = [0; 64];
        let name = std::str::from_utf8(name).ok()?;
        let name = crate::class_member_queries::lowercase_method(name, &mut buffer)?;
        // A method of the class, so its name has a key.
        class.methods.get(name)?;
        self.visible_method(class, phera_bytecode::name_keys::key(name), func, false)
    }

    fn visible_method(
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

    /// The PHP method `class::method()` reaches from the waiting frame.
    fn aot2_static(
        &self,
        class: u32,
        method: u32,
        caller: FunctionIndex,
        frame: ShadowFrame,
        named: SymbolId,
    ) -> Option<PhpCall> {
        let target = self.aot2_class(class)?;
        let linked = self.classes.class(target);
        let (first, method) = self.aot2_place(Kind::Symbol, method)?;
        let key = self.code.unit_symbol_key(first, SymbolId(method));
        if let Some(function) = self.visible_method(linked, key, frame.func_id, true) {
            let word = self.code.unit_symbol_key(caller, named);
            let forwards = word == phera_bytecode::name_keys::key_self()
                || word == phera_bytecode::name_keys::key_parent();
            let called = match forwards {
                true => self.called_by(frame).unwrap_or(target),
                false => target,
            };
            return Some(PhpCall {
                function,
                this: This::Class(called),
                kind: CallKind::Method,
            });
        }
        if frame.flags & ShadowFrame::STATIC_CLASS != 0 {
            return None;
        }
        let object = self.request_heap().object(frame.this_handle)?;
        let own = object.class.as_any().downcast_ref::<Class>()?;
        let function = self.visible_method(linked, key, frame.func_id, false)?;
        own.derives_from_index(target).then_some(PhpCall {
            function,
            this: This::Object(frame.this_handle),
            kind: CallKind::Method,
        })
    }

    /// The PHP method behind `class::method()`, static or not.
    pub(super) fn static_method(
        &self,
        class: u32,
        method: u32,
        func: u32,
    ) -> Option<FunctionIndex> {
        let class = self.classes.class(self.aot2_class(class)?);
        let (first, method) = self.aot2_place(Kind::Symbol, method)?;
        let key = self.code.unit_symbol_key(first, SymbolId(method));
        self.visible_method(class, key, func, true)
            .or_else(|| self.visible_method(class, key, func, false))
    }

    /// The called class of a waiting frame.
    fn called_by(&self, frame: ShadowFrame) -> Option<ClassIndex> {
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
        if !value.is_object() {
            return None;
        }
        let object = self.request_heap().cell(value.handle());
        let declared = self.code.function(function).parameters.get(index)?.ty?;
        let matches = crate::class_types::fast_class_type_matches(
            &self.code,
            &self.classes,
            function,
            declared,
            object,
        ) || crate::types::closure_for_callable(
            object,
            &self.code.unit(function).types[declared.index()],
        );
        matches.then_some(value)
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
            return self.call_bound(call, args, take);
        }
        // A complete, by-value argument window already has the callee's
        // representation. Only padding and coercion need a second window.
        let mut small;
        let mut medium;
        let mut large;
        let words = if count == parameters
            && facts.takes_values_only()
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
        if let Some((number, entry)) = compiled
            && self.aot2.shadows.len() < SHADOWS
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
            let exit = entry(self, this, words);
            return match exit {
                Aot2Exit::Deopt { .. } => {
                    if count < parameters {
                        self.record_passed(count);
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
        if prepare(self).is_err() || self.binds_reference(args.len()) {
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
            let value = self.take_argument(arg, take >> index & 1 != 0);
            if let Err(error) = self.store_sent_value(index, value) {
                return self.run_callee((stop, start), Some(Err(error)), None);
            }
        }
        match self.enter_prepared_call(None) {
            Ok(CallEntry::Php) => self.run_callee((stop, start), None, None),
            Ok(CallEntry::ConvertStrings) => {
                self.suspend((stop, start), Ok(BatchExit::BindCall(destination)))
            }
            Ok(CallEntry::Native) => {
                let result = self.call_lean_native(destination);
                self.after_native((stop, start), result, destination)
            }
            Err(error) => self.run_callee((stop, start), Some(Err(error)), None),
        }
    }

    fn binds_reference(&self, count: usize) -> bool {
        let Ok(view) = CallView::top(&self.code, &self.call_stack) else {
            return true;
        };
        if view.is_extract() {
            return true;
        }
        let parameters = view.parameters();
        (0..count).any(|index| {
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
        match result {
            Ok(None) if self.call_stack.depth() > place.0 => {
                self.run_callee(place, None, Some(destination))
            }
            Ok(None) => self.native_result(destination),
            Ok(Some(exit)) => self.suspend(place, Ok(exit)),
            Err(error) => self.run_callee(place, Some(Err(error)), None),
        }
    }

    fn native_result(&mut self, destination: Reg) -> Aot2Exit {
        let value = self.call_stack.current().copied().and_then(|frame| {
            self.registers
                .take_defined(frame.base() + destination.index())
        });
        self.finish_callee(value.unwrap_or_default())
    }

    /// A body the runtime called left: the interpreter finishes it.
    #[cold]
    #[inline(never)]
    fn resume_body(&mut self, exit: Aot2Exit, function: FunctionIndex, number: u32) -> Aot2Exit {
        if exit == Aot2Exit::DECLINED && self.aot2.recorded.is_empty() {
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
            let exit = match first.take() {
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
            if crate::autoload::ClassMiss::is(&error)
                || !self.error_handlers.pending.is_empty()
                || self.generator_releases_pending()
                || self.object_ids.has_due()
                || self.destructors_due()
            {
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
            self.aot2.answer = Some(value);
            return LEFT;
        }
        let value = match value {
            reference @ Value::Reference(_) => reference.deref().clone(),
            value => value,
        };
        Aot2Exit::Return(self.request_heap_mut().import(value))
    }

    /// Ends the arrangement: every waiting body hands over its frame, and
    /// the interpreter goes on with `leave` on top of them.
    #[cold]
    #[inline(never)]
    pub(super) fn suspend(&mut self, (stop, start): (usize, usize), leave: Leave) -> Aot2Exit {
        self.lift(stop, start);
        self.aot2.leave = Some(leave);
        LEFT
    }

    // The entry points of `Aot2Runtime`.

    /// A native reader cannot inspect its caller or run user code. Leave
    /// the shadow stack in place and lend the argument its existing cell.
    /// A decline leaves ownership and the fallback call unchanged.
    fn read_native_method(
        &self,
        object: &Object,
        entry: phera_extension_api::MethodEntry,
        args: &[Aot2Val],
    ) -> Option<Value> {
        if self.aot2.spread
            || self
                .call_stack
                .depth()
                .saturating_add(self.aot2.shadows.len())
                >= self.frame_limit
        {
            return None;
        }
        let heap = self.request_heap();
        if self.classes.has_lazy_objects && object.lazy().is_some() {
            return None;
        }
        let (handler, masks) = direct_site(entry, args.len())?;
        let mut scalar = None;
        let values = match args {
            [] => &[][..],
            [word] if !word.is_undef() && !word.is_ref() && !word.is_iterator() => {
                std::slice::from_ref(heap.view_slot(*word, &mut scalar))
            }
            _ => return None,
        };
        run_direct((handler, &masks), object, values)
    }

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
        if let Some(function) = self.aot2_method(receiver, name, frame.func_id) {
            let call = PhpCall {
                function,
                this: This::Object(receiver.handle()),
                kind: CallKind::Method,
            };
            return self.call_php(call, args, take);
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
        let key = self.code.unit_name_key(first, NameId(local));
        if !self.aot2_scope(frame.func_id).is_some_and(|scope| {
            self.classes
                .method_table(self.classes.class(scope))
                .private(key)
                .is_some()
        }) && let Some(entry) = reading_method(&self.classes, class, key)
            && let Some(answer) = self.read_native_method(object, entry, args)
        {
            self.release_taken(args, take);
            return self.finish_callee(answer);
        }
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
        if let Some(function) = self.named_method(receiver, name, frame.func_id) {
            let call = PhpCall {
                function,
                this: This::Object(receiver.handle()),
                kind: CallKind::Method,
            };
            return self.call_php(call, args, take);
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
            Target::Intrinsic(function) => {
                if cfg!(feature = "aot2-class-queries")
                    && let Some(answer) = self.compiled_class_relations(function, args)
                {
                    self.release_taken(args, take);
                    return self.finish_callee(answer);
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

    /// Like the interpreter's class queries, a linked class needs no
    /// autoload or callback. Leave coercion and misses to the regular call.
    fn compiled_class_relations(&self, function: ClassFunction, args: &[Aot2Val]) -> Option<Value> {
        if !matches!(
            function,
            ClassFunction::ClassParents | ClassFunction::ClassImplements | ClassFunction::ClassUses
        ) {
            return None;
        }
        let subject = match args {
            [subject] => subject,
            [subject, autoload] if autoload.is_bool() => subject,
            _ => return None,
        };
        let mut temp = Value::Null;
        let class = match self.request_heap().view(*subject, &mut temp) {
            Value::Object(object) => self.classes.borrow_for_object(object)?,
            name => self
                .classes
                .get_ref(str::from_utf8(name.as_str_bytes()?).ok()?)?,
        };
        Some(crate::class_listings::class_relations(function, class))
    }

    pub(super) fn slow_body(
        &mut self,
        number: u32,
        this: u32,
        args: &[Aot2Val],
        take: u32,
    ) -> Aot2Exit {
        let Some(function) = self.aot2_function(number) else {
            return Aot2Exit::DECLINED;
        };
        let (this, kind) = match self.code.facts(function).class() {
            None => (This::None, CallKind::Function),
            Some(_) if self.is_static_method(function) => match self.aot2.class_index(this) {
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

    fn is_static_method(&self, function: FunctionIndex) -> bool {
        let class = self.code.facts(function).class();
        class.is_some_and(|class| {
            let methods = &self.classes.class(class).methods;
            methods.values().any(|method| {
                method.is_static && matches!(method.body, MethodBody::User(own) if own == function)
            })
        })
    }

    pub(super) fn slow_static(
        &mut self,
        class: u32,
        method: u32,
        args: &[Aot2Val],
        take: u32,
    ) -> Aot2Exit {
        let Some((caller, frame)) = self.calling() else {
            return Aot2Exit::DECLINED;
        };
        let begun = begun_at(&self.code, caller, frame.resume_pc as usize)
            .and_then(|(pc, _)| self.code.instructions(caller).get(pc));
        let Some(&Instruction::InitStaticCall {
            class: named,
            method: member,
            binding,
        }) = begun
        else {
            return Aot2Exit::DECLINED;
        };
        if let Some(call) = self.aot2_static(class, method, caller, frame, named) {
            return self.call_php(call, args, take);
        }
        // A forwarding call to a native instance method still has $this.
        // Resolve self/parent in the declaring scope.
        if binding == phera_bytecode::ClassBinding::Forward
            && frame.flags & ShadowFrame::STATIC_CLASS == 0
            && let Some(scope) = self.code.facts(caller).class()
            && let Some(object) = self.request_heap().object(frame.this_handle)
            && object
                .class
                .as_any()
                .downcast_ref::<Class>()
                .is_some_and(|c| c.derives_from_index(scope))
            && let Some(entry) = relative_reader(&self.code, &self.classes, caller, named, member)
            && let Some(answer) = self.read_native_method(object, entry, args)
        {
            self.release_taken(args, take);
            return self.finish_callee(answer);
        }
        self.call_prepared(args, take, |vm| {
            vm.prepare_known_static_call(named, member, binding)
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
            Aot2Exit::Deopt { .. } if exit != Aot2Exit::DECLINED => {
                if let Some(answer) = &mut self.aot2.answer {
                    *answer = Value::Object(copied);
                } else if let Some(lifted) = &mut self.aot2.lifted {
                    lifted.returns_this();
                }
            }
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
