//! Preparing calls, entering functions and calling PHP from Rust.

use phera_bytecode::word_op::WordOpcode;
use phera_bytecode::{ClassBinding, SymbolId, TypeMask, Visibility};
use phera_source::deprecations::{self, ItemKind};
use smallvec::SmallVec;

use super::array::WordArray;
use super::classes::{Method, is, visibility_name};
use super::frame::{
    FRAME_CLOSURE, FRAME_CONSTRUCTS, FRAME_DISCARDS, FRAME_EXTRA_ARGUMENTS, FRAME_OWNS_THIS,
    FRAME_STOP, NONE, WordFrame,
};
use super::heap::{Payload, WordClosure};
use super::val::WordVal;
use super::{
    HostCall, HostFunction, HostMethodEntry, MOST_REGISTERS, NESTING_LIMIT, NativeCall, Res,
    WordExit, WordVm,
};

/// What a call runs.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Callee {
    /// Nothing: the constructor of a class without one.
    #[default]
    None,
    /// A function of the program, by its number.
    User(u32),
    /// A built-in of the host, by its place in `WordVm::host_functions`.
    Host(u32),
    /// A built-in this VM has itself, because it calls PHP code or looks at
    /// the VM's state: a place in [`super::builtins::BUILTINS`].
    Builtin(u32),
    /// A method of a built-in class.
    Native(u32),
}

/// A call whose arguments are being evaluated. They are already in the
/// window the callee will run in, from `base` on.
#[derive(Clone, Copy, Debug)]
pub struct Pending {
    pub callee: Callee,
    /// The receiver, owned, or `UNDEF`.
    pub this: WordVal,
    /// The closure being called, owned, for its captured variables.
    pub closure: WordVal,
    /// The method name `__call` receives, when it stands in for one.
    pub magic: WordVal,
    /// The parameter the next argument is for, when it was named.
    pub named: WordVal,
    pub class: u32,
    pub base: u32,
    pub argc: u32,
    /// How many frames there were when the call was begun.
    pub depth: u32,
    pub constructs: bool,
    /// An argument was named; none may follow by position.
    pub was_named: bool,
    /// `call_user_func('strlen', $x)`: built-ins convert arguments then, also
    /// under strict types.
    pub weak: bool,
    /// Every argument is passed as a plain value, in order.
    pub by_value: bool,
}

impl Pending {
    pub(super) fn new(callee: Callee) -> Self {
        Self {
            callee,
            this: WordVal::UNDEF,
            closure: WordVal::UNDEF,
            magic: WordVal::UNDEF,
            named: WordVal::UNDEF,
            class: NONE,
            base: 0,
            argc: 0,
            depth: 0,
            constructs: false,
            was_named: false,
            weak: false,
            by_value: false,
        }
    }
}

/// How control goes on after an instruction.
#[derive(Clone, Copy, Debug)]
pub(super) enum Flow {
    Next,
    Jump(u32),
    /// Another frame is on top now.
    Entered,
    /// Leave the function with this value, which is already checked.
    Return(WordVal),
}

impl WordVm<'_> {
    /// Opens a call: its arguments follow.
    pub(super) fn begin_call(&mut self, mut pending: Pending) {
        pending.base = self.top as u32;
        pending.depth = self.frames.len() as u32;
        pending.by_value = match pending.callee {
            Callee::User(function) => {
                let parameters = &self.program.functions[function as usize].source.parameters;
                parameters.iter().all(|parameter| !parameter.by_reference)
            }
            Callee::Host(function) => self.host_functions[function as usize].by_reference == 0,
            Callee::Builtin(function) => {
                super::builtins::BUILTINS[function as usize].by_reference == 0
            }
            Callee::None | Callee::Native(_) => true,
        };
        self.pending.push(pending);
    }

    /// Releases a call that will not be made.
    pub(super) fn drop_pending(&mut self, pending: Pending) {
        for at in pending.base..pending.base + pending.argc {
            let value = std::mem::replace(&mut self.stack[at as usize], WordVal::UNDEF);
            self.drop_quietly(value);
        }
        self.top = pending.base as usize;
        if pending.constructs {
            self.heap.object_mut(pending.this).flags |= super::heap::OBJECT_DESTRUCTED;
        }
        for value in [pending.this, pending.closure, pending.magic] {
            self.drop_quietly(value);
        }
    }

    /// Adds an argument, which then belongs to the call.
    pub(super) fn push_argument(&mut self, value: WordVal) -> Res {
        self.reserve(self.top + 1);
        let pending = self.pending.last_mut().expect("a call is being prepared");
        if !pending.named.is_undef() {
            return self.push_named_argument(value);
        }
        pending.argc += 1;
        self.stack[self.top] = value;
        self.top += 1;
        Ok(())
    }

    /// `f(limit: 5)`: puts the argument where the parameter is. Parameters
    /// skipped on the way are `UNDEF`, which is how a default is asked for.
    fn push_named_argument(&mut self, value: WordVal) -> Res {
        let pending = *self.pending.last().expect("a call is being prepared");
        let Callee::User(function) = pending.callee else {
            self.drop_quietly(value);
            return self.unsupported("named arguments of a built-in");
        };
        if !pending.magic.is_undef() {
            self.drop_quietly(value);
            return self.unsupported("named arguments of a magic call");
        }
        let program = self.program;
        let parameters = &program.functions[function as usize].source.parameters;
        let position = parameters
            .iter()
            .position(|p| !p.variadic && self.names[p.name.index()] == pending.named);
        let Some(position) = position else {
            self.drop_quietly(value);
            if parameters.last().is_some_and(|p| p.variadic) {
                return self.unsupported("named arguments for a variadic parameter");
            }
            let message = format!("Unknown named parameter ${}", self.text(pending.named));
            return self.throw_error("Error", message);
        };
        let at = pending.base as usize + position;
        self.reserve(at + 1);
        while self.top <= at {
            self.stack[self.top] = WordVal::UNDEF;
            self.top += 1;
        }
        if !self.stack[at].is_undef() {
            self.drop_quietly(value);
            let name = self.text(pending.named);
            let message = format!("Named parameter ${name} overwrites previous argument");
            return self.throw_error("Error", message);
        }
        self.stack[at] = value;
        let pending = self.pending.last_mut().expect("a call is being prepared");
        pending.named = WordVal::UNDEF;
        pending.was_named = true;
        pending.argc = self.top as u32 - pending.base;
        Ok(())
    }

    /// Whether a function binds this argument to a parameter written `&$x`.
    fn takes_reference(&self, callee: Callee, position: usize) -> bool {
        match callee {
            Callee::User(function) => {
                let parameters = &self.program.functions[function as usize].source.parameters;
                let parameter = parameters
                    .get(position)
                    .or(parameters.last().filter(|p| p.variadic));
                parameter.is_some_and(|parameter| parameter.by_reference)
            }
            Callee::Host(function) => {
                self.host_functions[function as usize].takes_reference(position)
            }
            Callee::Builtin(function) => {
                super::builtins::BUILTINS[function as usize].by_reference >> position.min(31) & 1
                    != 0
            }
            Callee::None | Callee::Native(_) => false,
        }
    }

    /// Whether the next argument binds to a parameter written `&$x`.
    pub(super) fn next_takes_reference(&self) -> bool {
        let pending = self.pending.last().expect("a call is being prepared");
        if !pending.magic.is_undef() {
            return false;
        }
        if let Callee::User(function) = pending.callee
            && !pending.named.is_undef()
        {
            let parameters = &self.program.functions[function as usize].source.parameters;
            return parameters.iter().any(|parameter| {
                self.names[parameter.name.index()] == pending.named && parameter.by_reference
            });
        }
        self.takes_reference(pending.callee, pending.argc as usize)
    }

    /// ` ($name)` of a parameter, as messages write it behind its number.
    pub(super) fn parameter_label(&self, callee: Callee, position: usize) -> String {
        let name = match callee {
            Callee::User(function) => {
                let parameters = &self.program.functions[function as usize].source.parameters;
                let parameter = parameters.get(position).filter(|p| !p.variadic);
                parameter.map(|parameter| self.program.name(parameter.name))
            }
            Callee::Host(function) => {
                let id = self.host_functions[function as usize].id;
                self.program.host.parameter_name(id, position)
            }
            Callee::Builtin(function) => {
                let name = super::builtins::BUILTINS[function as usize].name;
                let known = crate::intrinsics::Intrinsic::resolve_folded(name);
                let host = &self.program.host;
                known
                    .and_then(|known| known.parameter_names().get(position).copied())
                    .or_else(|| host.parameter_name(host.function(name)?.id, position))
            }
            Callee::None | Callee::Native(_) => None,
        };
        name.map_or(String::new(), |name| format!(" (${name})"))
    }

    /// PHP's warning about a callback that wants a variable where a built-in
    /// has only a value.
    pub(super) fn warn_about_value(&mut self, callee: Callee, position: usize) -> Res {
        let message = format!(
            "{}(): Argument #{}{} must be passed by reference, value given",
            self.callee_name(callee),
            position + 1,
            self.parameter_label(callee, position)
        );
        self.warn(&message)
    }

    /// The name of a call, as messages write it: `App\total` or `Cart::add`.
    pub(super) fn callee_name(&self, callee: Callee) -> String {
        match callee {
            Callee::None => "__construct".to_owned(),
            Callee::User(function) => self.program.functions[function as usize]
                .source
                .name
                .clone(),
            Callee::Host(function) => self.host_functions[function as usize].name.to_owned(),
            Callee::Builtin(function) => {
                super::builtins::BUILTINS[function as usize].name.to_owned()
            }
            Callee::Native(method) => self.native_methods[method as usize].name.to_owned(),
        }
    }

    /// Makes the innermost prepared call.
    pub(super) fn make_call(&mut self, dst: u16, discard: bool) -> Res<Flow> {
        let pending = self.pending.pop().expect("a call is being prepared");
        let mut flags = if discard { FRAME_DISCARDS } else { 0 };
        if pending.constructs {
            flags |= FRAME_CONSTRUCTS;
        }
        if !pending.magic.is_undef() {
            return self.call_stand_in(pending, dst, flags);
        }
        let Callee::User(function) = pending.callee else {
            return self.call_built_in(pending, dst);
        };
        self.enter(function, &pending, dst, flags)?;
        Ok(Flow::Entered)
    }

    /// `__call($name, $arguments)` in place of a method that is not there.
    fn call_stand_in(&mut self, pending: Pending, dst: u16, flags: u16) -> Res<Flow> {
        let base = pending.base as usize;
        let arguments = self.stack[base..base + pending.argc as usize].to_vec();
        self.reserve(base + 2);
        self.stack[base] = pending.magic;
        self.stack[base + 1] = self.heap.array(WordArray::list(arguments));
        self.top = base + 2;
        let pending = Pending {
            argc: 2,
            magic: WordVal::UNDEF,
            ..pending
        };
        let Callee::User(function) = pending.callee else {
            return self.call_built_in(pending, dst);
        };
        self.enter(function, &pending, dst, flags)?;
        Ok(Flow::Entered)
    }

    /// Runs a built-in to its end and stores the result.
    fn call_built_in(&mut self, pending: Pending, dst: u16) -> Res<Flow> {
        let base = pending.base as usize;
        self.weak_call = pending.weak;
        let result = self.run_built_in(
            pending.callee,
            pending.this,
            pending.class,
            base,
            pending.argc,
        );
        for at in base..base + pending.argc as usize {
            let value = std::mem::replace(&mut self.stack[at], WordVal::UNDEF);
            self.drop_quietly(value);
        }
        self.top = base;
        self.drop_quietly(pending.closure);
        let result = match result {
            Ok(result) if pending.constructs => {
                self.drop_quietly(result);
                pending.this
            }
            Ok(result) => {
                self.drop_quietly(pending.this);
                result
            }
            Err(error) => {
                if pending.constructs {
                    self.heap.object_mut(pending.this).flags |= super::heap::OBJECT_DESTRUCTED;
                }
                self.drop_quietly(pending.this);
                return Err(error);
            }
        };
        self.put(dst, result)?;
        self.check_deferred()?;
        Ok(Flow::Next)
    }

    /// Runs a built-in on arguments in the register stack.
    fn run_built_in(
        &mut self,
        callee: Callee,
        this: WordVal,
        class: u32,
        base: usize,
        argc: u32,
    ) -> Res<WordVal> {
        let arguments: SmallVec<[WordVal; 6]> =
            SmallVec::from_slice(&self.stack[base..base + argc as usize]);
        let called_on = class;
        let (name, class) = match callee {
            Callee::None => return Ok(WordVal::NULL),
            Callee::Native(method) => {
                let name = self.native_methods[method as usize].name;
                let class = if class != NONE {
                    self.method_owner(class, name)
                } else {
                    NONE
                };
                (self.heap.strings.intern(name.as_bytes()), class)
            }
            Callee::Host(function) => (self.host_names[function as usize], NONE),
            Callee::Builtin(function) => (self.builtin_name(function), NONE),
            Callee::User(_) => unreachable!("a function of the program gets a frame"),
        };
        self.native_calls.push(NativeCall {
            depth: self.frames.len() as u32,
            name,
            class,
            is_static: this.is_undef(),
            base: base as u32,
            argc,
            is_weak: std::mem::take(&mut self.weak_call),
        });
        let result = match callee {
            Callee::Native(method) => {
                let HostMethodEntry { call, kernel, .. } = self.native_methods[method as usize];
                let quick = match (kernel, &*arguments) {
                    (Some(kernel), []) => kernel(self, this, WordVal::UNDEF, WordVal::UNDEF),
                    (Some(kernel), &[a]) => kernel(self, this, a, WordVal::UNDEF),
                    (Some(kernel), &[a, b]) => kernel(self, this, a, b),
                    _ => WordExit::DECLINED,
                };
                match call {
                    _ if quick.is_value() => Ok(quick.val()),
                    HostCall::Method(run) => run(self, this, &arguments),
                    HostCall::Numbered(id) => self
                        .program
                        .host
                        .call_method(self, id, this, called_on, &arguments),
                }
            }
            Callee::Host(function) => {
                let HostFunction {
                    id,
                    name,
                    kernel,
                    parameters,
                    ..
                } = self.host_functions[function as usize];
                let quick = match (kernel, &*arguments) {
                    (Some(kernel), args) if args.len() <= 3.min(parameters as usize) => {
                        let at = |at: usize| args.get(at).copied().unwrap_or(WordVal::UNDEF);
                        kernel(self, at(0), at(1), at(2))
                    }
                    _ => WordExit::DECLINED,
                };
                if quick.is_value() {
                    Ok(quick.val())
                } else if kernel.is_some()
                    && let Some(own) = super::builtins::find(name)
                {
                    super::builtins::BUILTINS[own as usize].call(self, &arguments)
                } else {
                    self.program.host.call(self, id, &arguments)
                }
            }
            Callee::Builtin(function) => {
                super::builtins::BUILTINS[function as usize].call(self, &arguments)
            }
            Callee::None | Callee::User(_) => Ok(WordVal::NULL),
        };
        self.native_calls.pop();
        result
    }

    /// The class that declares a built-in method, as traces name it.
    fn method_owner(&self, class: u32, name: &str) -> u32 {
        let lower = name.to_ascii_lowercase();
        self.heap
            .strings
            .find_interned(lower.as_bytes())
            .and_then(|name| self.classes[class as usize].methods.get(&name))
            .map_or(class, |method| method.declaring)
    }

    /// Pushes the frame of a function whose arguments are in place, and
    /// checks and completes them as its parameters ask.
    pub(super) fn enter(
        &mut self,
        function: u32,
        pending: &Pending,
        dst: u16,
        mut flags: u16,
    ) -> Res {
        let linked = &self.program.functions[function as usize];
        let base = pending.base as usize;
        let passed = pending.argc as usize;
        let parameters = linked.parameters as usize;
        let locals = linked.locals as usize;
        let variadic = linked.source.parameters.last().is_some_and(|p| p.variadic);
        let top = base + (linked.registers as usize).max(passed);
        self.reserve(top);
        if top > MOST_REGISTERS {
            self.drop_pending(*pending);
            return self.unsupported("recursion without an end");
        }
        flags |= super::frame::width(linked.registers);
        if pending.this.is_object() {
            flags |= FRAME_OWNS_THIS;
        }
        let depth = self.frames.len() as u32;
        let fixed = if variadic { parameters - 1 } else { parameters };
        let mut rest = WordVal::UNDEF;
        if passed > fixed {
            let surplus = self.stack[base + fixed..base + passed].to_vec();
            self.stack[base + fixed..base + passed].fill(WordVal::UNDEF);
            if variadic {
                let mut array = WordArray::list(surplus);
                array.has_refs = linked.source.parameters[fixed].by_reference;
                rest = self.heap.array(array);
            } else {
                flags |= FRAME_EXTRA_ARGUMENTS;
                self.extra_arguments.push((depth, surplus));
            }
        } else if variadic {
            rest = WordVal::EMPTY_ARR;
        }
        self.stack[base + passed.min(fixed)..base + locals].fill(WordVal::UNDEF);
        if variadic {
            self.stack[base + fixed] = rest;
        }
        // The remainder of the local window was just filled with UNDEF.
        // Only arguments and closure captures can contribute counted slots.
        let mut initialized = passed.min(parameters);
        let closure = pending.closure;
        if closure.is_object() {
            flags |= FRAME_CLOSURE;
            if let Payload::Closure(payload) = &self.heap.object(closure).payload {
                let scope = payload.scope;
                let captures: SmallVec<[WordVal; 8]> = payload.captures.iter().copied().collect();
                initialized = parameters + captures.len();
                for (at, capture) in captures.into_iter().enumerate() {
                    self.stack[base + parameters + at] = self.heap.own(capture);
                }
                if self.function_scopes[function as usize] != scope {
                    self.change_scope(function, scope)?;
                }
            }
        }
        // Temporaries hold nothing yet; what an earlier frame left there is
        // plain data.
        let rc_mask = self.stack[base..base + initialized]
            .iter()
            .zip(0u32..)
            .fold(0, |mask, (value, at)| {
                mask | u64::from(value.is_rc()) << (at & 63)
            });
        self.frames.push(WordFrame {
            rc_mask,
            func_id: function,
            base: base as u32,
            ip: 0,
            this_handle: if pending.this.is_object() {
                pending.this.handle()
            } else {
                NONE
            },
            called_class: pending.class,
            dst,
            flags,
            argc: passed as u16,
            step: 0,
            silence: self.silence,
        });
        self.top = base + linked.registers as usize;
        self.drop_quietly(closure);
        if passed < linked.required as usize || self.misses_required(function) {
            // The arguments there are come first, so their errors do too.
            self.check_arguments(function)?;
            return self.too_few_arguments(function, passed);
        }
        self.check_arguments(function)
    }

    /// `Closure::bind` gives one function another scope. What its inline
    /// caches found was right for the old one.
    #[cold]
    #[inline(never)]
    fn change_scope(&mut self, function: u32, scope: u32) -> Res {
        if self.frames.iter().any(|frame| frame.func_id == function) {
            return self.unsupported("one closure running with two scopes");
        }
        self.function_scopes[function as usize] = scope;
        let linked = &self.program.functions[function as usize];
        let first = linked.first_cache as usize;
        self.caches[first..first + linked.word.ops.len()].fill(super::MethodSiteCache::EMPTY);
        Ok(())
    }

    /// Whether named arguments skipped a parameter without a default.
    fn misses_required(&self, function: u32) -> bool {
        let linked = &self.program.functions[function as usize];
        (0..linked.required as u16).any(|at| self.raw(at).is_undef())
    }

    #[cold]
    #[inline(never)]
    fn too_few_arguments(&mut self, function: u32, passed: usize) -> Res {
        let linked = &self.program.functions[function as usize];
        if passed >= linked.required as usize {
            let missing = (0..linked.required as u16).find(|&at| self.raw(at).is_undef());
            let position = usize::from(missing.unwrap_or_default());
            let parameter = self.program.name(linked.source.parameters[position].name);
            let message = format!(
                "{}(): Argument #{} (${parameter}) not passed",
                linked.source.name,
                position + 1
            );
            return self.throw_error("ArgumentCountError", message);
        }
        let optional = linked.required != linked.parameters;
        let bound = if optional { "at least" } else { "exactly" };
        let place = match self.frames.len() - 1 {
            below if self.called_from_php() => format!(
                " in {} on line {}",
                self.program.unit.file,
                self.line_of(below - 1)
            ),
            _ => String::new(),
        };
        let message = format!(
            "Too few arguments to function {}(), {passed} passed{place} and {bound} {} expected",
            linked.source.name, linked.required
        );
        let line = linked.source.definition_line;
        self.throw_at_definition("ArgumentCountError", message, line)
    }

    /// Whether PHP code, not a built-in, made the call that is starting.
    fn called_from_php(&self) -> bool {
        let depth = self.frames.len() as u32 - 1;
        depth > 0
            && self
                .native_calls
                .last()
                .is_none_or(|call| call.depth != depth)
    }

    /// Errors about arguments carry the line of the function.
    fn throw_at_definition(&mut self, class: &str, message: String, line: u32) -> Res {
        let result = self.throw_error(class, message);
        if self.thrown.is_object() {
            let slots = &mut self.heap.object_mut(self.thrown).slots;
            slots[super::classes::exception_slot::LINE] = WordVal::small(line as i32);
        }
        result
    }

    /// Checks every passed argument against its declared type, converting
    /// where PHP does.
    fn check_arguments(&mut self, function: u32) -> Res {
        let linked = &self.program.functions[function as usize];
        let strict = self.caller_is_strict();
        for (at, parameter) in (0u16..).zip(&linked.source.parameters) {
            let Some(ty) = parameter.ty else { continue };
            if parameter.variadic {
                self.check_rest(function, at, ty, strict)?;
                continue;
            }
            let slot = self.raw(at);
            if slot.is_undef() || linked.masks[usize::from(at)].intersects(slot.type_bit()) {
                continue;
            }
            let value = self.heap.deref(slot);
            if linked.masks[usize::from(at)].intersects(value.type_bit()) {
                continue;
            }
            let value = self.heap.own(value);
            match self.coerce(value, ty, strict)? {
                Ok(converted) if slot.is_ref() => {
                    let old = std::mem::replace(self.heap.referent_mut(slot), converted);
                    self.release(old)?;
                }
                Ok(converted) => self.put(at, converted)?,
                Err(value) => {
                    let result = self.argument_error(function, usize::from(at), ty, value);
                    self.drop_quietly(value);
                    return result;
                }
            }
        }
        Ok(())
    }

    /// `f(int ...$numbers)`: checks each collected argument.
    fn check_rest(
        &mut self,
        function: u32,
        at: u16,
        ty: phera_bytecode::TypeId,
        strict: bool,
    ) -> Res {
        let rest = self.raw(at);
        for position in 0..self.heap.array_len(rest) {
            let element = self
                .heap
                .array_ref(rest)
                .map_or(WordVal::UNDEF, |a| a.at(position));
            let value = self.heap.deref(element);
            let value = self.heap.own(value);
            match self.coerce(value, ty, strict)? {
                Ok(converted) => {
                    let array = &mut self.heap.arrays.data[rest.handle() as usize];
                    let old = if element.is_ref() {
                        std::mem::replace(self.heap.referent_mut(element), converted)
                    } else {
                        std::mem::replace(array.at_mut(position), converted)
                    };
                    self.release(old)?;
                }
                Err(value) => {
                    let result =
                        self.argument_error(function, usize::from(at) + position, ty, value);
                    self.drop_quietly(value);
                    return result;
                }
            }
        }
        Ok(())
    }

    fn argument_error(
        &mut self,
        function: u32,
        position: usize,
        ty: phera_bytecode::TypeId,
        value: WordVal,
    ) -> Res {
        let linked = &self.program.functions[function as usize];
        let parameters = &linked.source.parameters;
        let parameter = parameters.get(position).or(parameters.last());
        let name = parameter
            .filter(|parameter| !parameter.variadic)
            .map_or(String::new(), |parameter| {
                format!(" (${})", self.program.name(parameter.name))
            });
        let place = if self.called_from_php() {
            let line = self.line_of(self.frames.len() - 2);
            format!(", called in {} on line {line}", self.program.unit.file)
        } else {
            String::new()
        };
        let message = format!(
            "{}(): Argument #{}{name} must be of type {}, {} given{place}",
            linked.source.name,
            position + 1,
            self.type_display(ty, self.function_scopes[function as usize]),
            self.type_name(value),
        );
        let line = linked.source.definition_line;
        self.throw_at_definition("TypeError", message, line)
    }

    /// The strictness of a call is that of the file making it; a callback
    /// from a built-in is never strict.
    fn caller_is_strict(&self) -> bool {
        self.called_from_php()
            && self.frames.iter().rev().nth(1).is_some_and(|f| {
                self.program.functions[f.func_id as usize]
                    .source
                    .strict_types
            })
    }

    /// Checks a value against the declared return type, converting where PHP
    /// does. The value changes owner.
    #[inline(never)]
    pub(super) fn check_return(&mut self, value: WordVal) -> Res<WordVal> {
        let linked = self.function();
        let Some(ty) = linked.source.return_type else {
            return Ok(value);
        };
        if linked.returns.intersects(value.type_bit()) {
            return Ok(value);
        }
        if value.is_ref() {
            return self.check_returned_reference(value);
        }
        let declared = &self.program.unit.types[ty.index()];
        let problem = match self.coerce(value, ty, linked.source.strict_types)? {
            Ok(value) => return Ok(value),
            Err(value) => value,
        };
        let given = if declared.mask.intersects(TypeMask::NEVER) {
            let message = format!(
                "{}(): never-returning function must not implicitly return",
                linked.source.name
            );
            return self.throw_error("TypeError", message);
        } else {
            self.type_name(problem)
        };
        self.drop_quietly(problem);
        let message = format!(
            "{}(): Return value must be of type {}, {given} returned",
            linked.source.name,
            self.type_display(ty, self.scope()),
        );
        self.throw_error("TypeError", message)
    }

    /// What a `&function()` returns is converted where it is.
    fn check_returned_reference(&mut self, cell: WordVal) -> Res<WordVal> {
        let inner = self.heap.own(self.heap.referent(cell));
        let checked = self.check_return(inner);
        let checked = self.or_drop(checked, cell)?;
        if checked == self.heap.referent(cell) {
            self.drop_quietly(checked);
            return Ok(cell);
        }
        let stored = self.assign_reference(cell, checked);
        self.or_drop(stored, cell)?;
        Ok(cell)
    }

    /// `return;` and the end of a function: null, unless the type forbids it.
    pub(super) fn check_return_nothing(&mut self) -> Res<WordVal> {
        let linked = self.function();
        let allowed = TypeMask::NULL.union(TypeMask::VOID);
        if linked.source.return_type.is_none() || linked.returns.intersects(allowed) {
            return Ok(WordVal::NULL);
        }
        let name = &linked.source.name;
        let message = if linked.returns.intersects(TypeMask::NEVER) {
            format!("{name}(): never-returning function must not implicitly return")
        } else {
            let display = linked
                .source
                .return_type
                .map(|ty| self.type_display(ty, self.scope()));
            format!(
                "{name}(): Return value must be of type {}, none returned",
                display.unwrap_or_default()
            )
        };
        self.throw_error("TypeError", message)
    }

    /// Leaves the running function with `value`. Answers the value when
    /// Rust code made the call, and gives it to the caller's register
    /// otherwise.
    pub(super) fn finish_return(&mut self, value: WordVal) -> Res<Option<WordVal>> {
        if self.frames.len() == 1 {
            // The file's own frame holds the globals; `finish` ends it.
            return Ok(Some(value));
        }
        let frame = *self.frame();
        let value = match value.is_rc() && frame.flags & FRAME_DISCARDS != 0 {
            true => self.discard_result(frame, value),
            false => value,
        };
        let result = if frame.flags & FRAME_CONSTRUCTS != 0 {
            self.drop_quietly(value);
            let object = self.object_word(frame.this_handle);
            self.heap.own(object)
        } else {
            value
        };
        self.leave_frame();
        if let Some(unwind) = self.deferred.take() {
            self.drop_quietly(result);
            return if frame.flags & FRAME_STOP != 0 {
                Err(unwind)
            } else {
                self.unwind(unwind).map(|()| None)
            };
        }
        if frame.flags & FRAME_STOP != 0 {
            return Ok(Some(result));
        }
        if let Err(error) = self.put(frame.dst, result) {
            self.unwind(error)?;
        }
        Ok(None)
    }

    /// Lets go of a result that no one uses: before the variables of the
    /// function that returned it, unless it is one of them. That one keeps
    /// its turn among the others.
    #[cold]
    #[inline(never)]
    pub(super) fn discard_result(&mut self, frame: WordFrame, value: WordVal) -> WordVal {
        let op = self.program.functions[frame.func_id as usize].word.ops[frame.ip as usize - 1];
        let register = frame.base as usize + usize::from(op.a);
        // A variable that is a reference still has it, and gave a copy.
        if op.op == WordOpcode::ReturnLocal as u8 && self.stack[register].is_undef() {
            self.stack[register] = value;
        } else {
            self.drop_quietly(value);
        }
        WordVal::NULL
    }

    /// Calls a function from Rust and waits for its result. The arguments
    /// stay the caller's.
    pub(super) fn call_sync(
        &mut self,
        callee: Callee,
        this: WordVal,
        class: u32,
        arguments: &[WordVal],
    ) -> Res<WordVal> {
        let mut pending = Pending::new(callee);
        pending.this = self.heap.own(this);
        pending.class = class;
        let keeps_converted = std::mem::take(&mut self.keeps_converted);
        let result = self.call_prepared(pending, arguments);
        self.keeps_converted = keeps_converted;
        result
    }

    /// Makes a call described by `pending`, which owns its receiver.
    pub(super) fn call_prepared(
        &mut self,
        mut pending: Pending,
        arguments: &[WordVal],
    ) -> Res<WordVal> {
        for (position, &argument) in arguments.iter().enumerate() {
            if !argument.is_ref()
                && pending.magic.is_undef()
                && self.takes_reference(pending.callee, position)
            {
                let warned = self.warn_about_value(pending.callee, position);
                if warned.is_err() {
                    pending.base = self.top as u32;
                    self.drop_pending(pending);
                }
                warned?;
            }
        }
        pending.base = self.top as u32;
        self.reserve(self.top + arguments.len() + 2);
        if !pending.magic.is_undef() {
            let elements = arguments.iter().map(|&a| self.heap.own(a)).collect();
            self.stack[self.top] = pending.magic;
            self.stack[self.top + 1] = self.heap.array(WordArray::list(elements));
            pending.magic = WordVal::UNDEF;
            pending.argc = 2;
        } else {
            for (at, &argument) in arguments.iter().enumerate() {
                let value = self.heap.own(argument);
                let wrapped = !value.is_ref()
                    && !matches!(pending.callee, Callee::User(_))
                    && self.takes_reference(pending.callee, at);
                let value = if wrapped {
                    self.heap.reference(value)
                } else {
                    value
                };
                self.stack[self.top + at] = value;
            }
            pending.argc = arguments.len() as u32;
        }
        let top = self.top;
        let Callee::User(function) = pending.callee else {
            self.top += pending.argc as usize;
            let result = self.run_built_in(
                pending.callee,
                pending.this,
                pending.class,
                top,
                pending.argc,
            );
            for at in top..top + pending.argc as usize {
                let value = std::mem::replace(&mut self.stack[at], WordVal::UNDEF);
                self.drop_quietly(value);
            }
            self.top = top;
            self.drop_quietly(pending.this);
            self.drop_quietly(pending.closure);
            return result;
        };
        if self.nested > NESTING_LIMIT {
            self.top += pending.argc as usize;
            self.drop_pending(pending);
            return self.unsupported("callbacks nested hundreds deep");
        }
        self.nested += 1;
        let entered = self.enter(function, &pending, 0, FRAME_STOP);
        let result = match entered {
            Ok(()) => self.run(),
            Err(error) => self.unwind(error).and_then(|()| self.run()),
        };
        self.nested -= 1;
        self.top = top;
        result
    }

    /// Calls what a PHP value names: a closure, `'strlen'`, `[$o, 'run']`.
    pub fn call_value(&mut self, callable: WordVal, arguments: &[WordVal]) -> Res<WordVal> {
        let Some(pending) = self.resolve_callable(callable)? else {
            return self.not_callable(callable);
        };
        self.call_prepared(pending, arguments)
    }

    /// The call a value stands for, or `None` when it is not callable. The
    /// result owns its receiver and closure.
    pub(super) fn resolve_callable(&mut self, value: WordVal) -> Res<Option<Pending>> {
        let value = self.heap.deref(value);
        if value.is_object() {
            let object = self.heap.object(value);
            if let Payload::Closure(closure) = &object.payload {
                let WordClosure {
                    callee,
                    this,
                    called_class,
                    ..
                } = **closure;
                let mut pending = Pending::new(callee);
                pending.this = self.heap.own(this);
                pending.closure = self.heap.own(value);
                pending.class = called_class;
                return Ok(Some(pending));
            }
            let class = object.class;
            let Some(method) = self.classes[class as usize].magic.invoke else {
                return Ok(None);
            };
            let mut pending = Pending::new(method.callee);
            pending.this = self.heap.own(value);
            pending.class = class;
            return Ok(Some(pending));
        }
        if value.is_string() {
            let text = self.text(value);
            if let Some((class, method)) = text.split_once("::") {
                let class = self.heap.strings.create(class.as_bytes());
                let method = self.heap.strings.create(method.as_bytes());
                let result = self.callable_method(class, method);
                self.drop_quietly(class);
                self.drop_quietly(method);
                return result;
            }
            let lower = text.trim_start_matches('\\').to_ascii_lowercase();
            return Ok(self.named_function(&lower).map(Pending::new));
        }
        let Some(pair) = self.heap.array_ref(value).filter(|pair| pair.len() == 2) else {
            return Ok(None);
        };
        let strings = &self.heap.strings;
        let part = |key| pair.get(super::WordKey::int(key), strings);
        let (Some(target), Some(method)) = (part(0), part(1)) else {
            return Ok(None);
        };
        let (target, method) = (self.heap.deref(target), self.heap.deref(method));
        if !method.is_string() || !(target.is_string() || target.is_object()) {
            return Ok(None);
        }
        self.callable_method(target, method)
    }

    fn callable_method(&mut self, target: WordVal, method: WordVal) -> Res<Option<Pending>> {
        let (class, this) = if target.is_object() {
            (self.heap.object(target).class, target)
        } else {
            let relative = [self.words.self_, self.words.static_, self.words.parent];
            let lower = self.heap.strings.bytes(target).to_ascii_lowercase();
            if self
                .heap
                .strings
                .find_interned(&lower)
                .is_some_and(|word| relative.contains(&word))
            {
                return self.unsupported("callables with parent::, self:: or static::");
            }
            let Some(class) = self.class_argument(target)? else {
                return Ok(None);
            };
            // `['Cart', 'add']` in a method of a cart means `$this->add()`.
            let handle = self.frames.last().map_or(NONE, |frame| frame.this_handle);
            let this = (handle != NONE).then(|| self.object_word(handle));
            let this = this.filter(|&this| self.is_subclass(self.heap.object(this).class, class));
            (class, this.unwrap_or(WordVal::UNDEF))
        };
        let name = self.text(method);
        if name.contains("::") {
            // `[$this, 'parent::run']`
            return self.unsupported("callables with parent::, self:: or static::");
        }
        let lower = self
            .heap
            .strings
            .intern(name.to_ascii_lowercase().as_bytes());
        if this.is_object()
            && self.classes[class as usize].is(is::CLOSURE)
            && lower == self.words.invoke
        {
            return self.resolve_callable(this);
        }
        let scope = if self.frames.is_empty() {
            NONE
        } else {
            self.scope()
        };
        let found = self
            .method_in_scope(class, lower, scope)
            .filter(|m| self.may_call(m, scope));
        let magic = &self.classes[class as usize].magic;
        let call = magic.call.filter(|_| this.is_object());
        let call_static = magic.call_static.filter(|_| !target.is_object());
        let (found, stands_in) = match (found, call.or(call_static)) {
            (Some(found), _) => (found, false),
            (None, _) if lower == self.words.construct => return Ok(None),
            (None, Some(magic)) => (magic, true),
            (None, None) => return Ok(None),
        };
        if !found.is_static && this.is_undef() || found.is_abstract {
            return Ok(None);
        }
        let mut pending = Pending::new(found.callee);
        pending.class = class;
        if !found.is_static {
            pending.this = self.heap.own(this);
        }
        if stands_in {
            pending.magic = self.heap.own(method);
        }
        Ok(Some(pending))
    }

    /// Stops the run when an unknown name is a function that only the
    /// general VM has, such as `ob_start`.
    pub(super) fn refuse_lacking_function(&mut self, name: &str) -> Res {
        let is_known = crate::intrinsics::Intrinsic::resolve_folded(&name.to_ascii_lowercase())
            .is_some()
            || deprecations::omitted(ItemKind::Function, name).is_some();
        if is_known {
            self.unsupported(&format!("{name}()"))
        } else {
            Ok(())
        }
    }

    /// Why `$callable()` cannot be called.
    pub(super) fn not_callable<T>(&mut self, callable: WordVal) -> Res<T> {
        let callable = self.heap.deref(callable);
        if callable.is_string() {
            let name = self.text(callable);
            let Some((class, method)) = name.split_once("::") else {
                self.refuse_lacking_function(&name)?;
                return self.throw_error("Error", format!("Call to undefined function {name}()"));
            };
            let target = self.class_named(class.as_bytes())?;
            return self.no_such_method(target, class, method, WordVal::UNDEF);
        }
        if !callable.is_array() {
            let message = if callable.is_object() {
                let class = self.heap.object(callable).class;
                format!(
                    "Object of type {} is not callable",
                    self.classes[class as usize].display
                )
            } else {
                format!("Value of type {} is not callable", self.type_name(callable))
            };
            return self.throw_error("Error", message);
        }
        let strings = &self.heap.strings;
        let pair = self.heap.array_ref(callable).filter(|pair| pair.len() == 2);
        let part = |key| {
            let part = pair.and_then(|pair| pair.get(super::WordKey::int(key), strings));
            part.map(|part| self.heap.deref(part))
        };
        let problem = match (part(0), part(1)) {
            _ if pair.is_none() => "Array callback must have exactly two elements",
            (Some(target), Some(method)) if !target.is_string() && !target.is_object() => {
                let _ = method;
                "First array member is not a valid class name or object"
            }
            (Some(_), Some(method)) if !method.is_string() => {
                "Second array member is not a valid method"
            }
            (Some(target), Some(method)) => {
                let method = self.text(method);
                if target.is_object() {
                    let class = self.heap.object(target).class;
                    return self.no_such_method(Some(class), "", &method, target);
                }
                let written = self.text(target);
                let class = self.class_named(written.as_bytes())?;
                return self.no_such_method(class, &written, &method, WordVal::UNDEF);
            }
            _ => "Array callback has to contain indices 0 and 1",
        };
        self.throw_error("Error", problem.to_owned())
    }

    /// Why a method a callable names cannot be called.
    fn no_such_method<T>(
        &mut self,
        class: Option<u32>,
        written: &str,
        method: &str,
        this: WordVal,
    ) -> Res<T> {
        let Some(class) = class else {
            return self.throw_error("Error", format!("Class \"{written}\" not found"));
        };
        let name = self
            .heap
            .strings
            .find_interned(method.to_ascii_lowercase().as_bytes());
        let linked = &self.classes[class as usize];
        let Some(found) = name.and_then(|name| linked.methods.get(&name)).copied() else {
            self.refuse_lacking_method(class)?;
            let linked = &self.classes[class as usize];
            let message = format!("Call to undefined method {}::{method}()", linked.display);
            return self.throw_error("Error", message);
        };
        if !self.may_call(&found, self.scope()) {
            return self.inaccessible_method(found);
        }
        if found.is_abstract {
            return self
                .abstract_call(found)
                .and_then(|()| self.unsupported("this callable"));
        }
        debug_assert!(this.is_undef());
        self.called_statically(found)
    }

    fn called_statically<T>(&mut self, method: Method) -> Res<T> {
        let message = format!(
            "Non-static method {}::{}() cannot be called statically",
            self.classes[method.declaring as usize].display,
            self.text(method.name)
        );
        self.throw_error("Error", message)
    }

    /// A function by its lowercase name: the program's, this VM's or the
    /// host's.
    pub(super) fn named_function(&mut self, lower: &str) -> Option<Callee> {
        let known = self.heap.strings.find_interned(lower.as_bytes());
        if let Some(&function) = known.and_then(|name| self.functions.get(&name)) {
            return Some(Callee::User(function));
        }
        let function = self.program.host.function(lower);
        // With a kernel it goes there first, and then to this VM's own one.
        if let Some(builtin) = super::builtins::find(lower)
            && function.is_none_or(|function| function.kernel.is_none())
        {
            return Some(Callee::Builtin(builtin));
        }
        Some(self.host_callee(function?))
    }

    /// The name of one of this VM's built-ins, for traces.
    fn builtin_name(&mut self, function: u32) -> WordVal {
        let known = self.builtin_names[function as usize];
        if !known.is_undef() {
            return known;
        }
        let name = super::builtins::BUILTINS[function as usize].name;
        let name = self.heap.strings.intern(name.as_bytes());
        self.builtin_names[function as usize] = name;
        name
    }

    /// The number of a host function in this VM's table.
    pub(super) fn host_callee(&mut self, function: super::HostFunction) -> Callee {
        let at = self
            .host_functions
            .iter()
            .position(|known| known.id == function.id)
            .unwrap_or_else(|| {
                self.host_functions.push(function);
                self.host_names
                    .push(self.heap.strings.intern(function.name.as_bytes()));
                self.host_functions.len() - 1
            });
        Callee::Host(at as u32)
    }

    /// What a function symbol of the file means. A name in a namespace falls
    /// back to the global function.
    pub(super) fn function_of_symbol(&mut self, symbol: SymbolId) -> Res<Callee> {
        let name = self.lower_symbols[symbol.index()];
        if let Some(&function) = self.functions.get(&name) {
            return Ok(Callee::User(function));
        }
        let program = self.program;
        let written = &program.unit.symbols[symbol.index()];
        let global = written.fallback.as_ref().unwrap_or(&written.name);
        match self.named_function(&global.to_ascii_lowercase()) {
            Some(callee) => Ok(callee),
            None => {
                self.refuse_lacking_function(global)?;
                let message = format!("Call to undefined function {}()", written.written);
                self.throw_error("Error", message)
            }
        }
    }

    /// The method of a class by its lowercase name. A private method of the
    /// running class hides what a subclass calls the same.
    fn method_in_scope(&self, class: u32, name: WordVal, scope: u32) -> Option<Method> {
        if scope != NONE
            && scope != class
            && let Some(own) = self.classes[scope as usize].methods.get(&name)
            && own.visibility == Visibility::Private
            && own.declaring == scope
            && self.is_subclass(class, scope)
        {
            return Some(*own);
        }
        self.classes[class as usize].methods.get(&name).copied()
    }

    /// Finds the method `$object->name()` means here. `Err(method)` in the
    /// result is `__call`, which stands in for a missing one.
    pub(super) fn find_method(&mut self, class: u32, name: WordVal) -> Res<Result<Method, Method>> {
        let scope = self.scope();
        let found = self.method_in_scope(class, name, scope);
        let linked = &self.classes[class as usize];
        let stand_in = linked.magic.call;
        let display = linked.display.clone();
        let Some(method) = found else {
            if let Some(call) = stand_in {
                return Ok(Err(call));
            }
            self.refuse_lacking_method(class)?;
            return self.undefined_method(&display, name);
        };
        if self.may_call(&method, scope) {
            return Ok(Ok(method));
        }
        if let Some(call) = stand_in {
            return Ok(Err(call));
        }
        self.inaccessible_method(method)
    }

    /// Stops the run when a class may have a method that this VM does not
    /// know: to say it is undefined would be a wrong answer.
    pub(super) fn refuse_lacking_method(&mut self, class: u32) -> Res {
        if self.classes[class as usize].is(is::HOST | is::PARTIAL) {
            return self.unsupported("this method of a built-in class");
        }
        Ok(())
    }

    pub(super) fn undefined_method<T>(&mut self, class: &str, name: WordVal) -> Res<T> {
        // Messages spell the name as the call did.
        let lower = self.lower_names.iter().position(|&known| known == name);
        let written = lower.map_or(name, |at| self.names[at]);
        let message = format!("Call to undefined method {class}::{}()", self.text(written));
        self.throw_error("Error", message)
    }

    fn inaccessible_method<T>(&mut self, method: Method) -> Res<T> {
        let message = format!(
            "Call to {} method {}::{}() from {}",
            visibility_name(method.visibility),
            self.classes[method.declaring as usize].display,
            self.text(method.name),
            self.scope_name(),
        );
        self.throw_error("Error", message)
    }

    pub(super) fn scope_name(&self) -> String {
        match self.classes.get(self.scope() as usize) {
            None => "global scope".to_owned(),
            Some(class) => format!("scope {}", class.display),
        }
    }

    /// `$object->name(` with the receiver in a register.
    pub(super) fn begin_method_call(
        &mut self,
        receiver: WordVal,
        name: WordVal,
        written: WordVal,
    ) -> Res {
        if !receiver.is_object() {
            let message = format!(
                "Call to a member function {}() on {}",
                self.text(written),
                self.type_name(receiver)
            );
            return self.throw_error("Error", message);
        }
        let class = self.heap.object(receiver).class;
        if self.classes[class as usize].is(is::CLOSURE) && name == self.words.invoke {
            if self.function().source.strict_types {
                // PHP makes this call from a built-in, so it converts.
                return self.unsupported("__invoke() of a closure under strict types");
            }
            let pending = self.resolve_callable(receiver)?;
            if let Some(pending) = pending {
                self.begin_call(pending);
                return Ok(());
            }
        }
        let (method, stands_in) = match self.find_method(class, name)? {
            Ok(method) => (method, false),
            Err(call) => (call, true),
        };
        if method.is_abstract {
            return self.abstract_call(method);
        }
        let mut pending = Pending::new(method.callee);
        pending.class = class;
        if !method.is_static {
            pending.this = self.heap.own(receiver);
        }
        if stands_in {
            pending.magic = self.heap.own(written);
        }
        self.begin_call(pending);
        Ok(())
    }

    fn abstract_call(&mut self, method: Method) -> Res {
        let message = format!(
            "Cannot call abstract method {}::{}()",
            self.classes[method.declaring as usize].display,
            self.text(method.name)
        );
        self.throw_error("Error", message)
    }

    /// `Order::find(`, `parent::__construct(`, `static::create(`.
    pub(super) fn begin_static_call(
        &mut self,
        class: u32,
        binding: ClassBinding,
        name: WordVal,
        written: WordVal,
    ) -> Res {
        let frame = *self.frame();
        let called = match binding {
            ClassBinding::Forward if frame.called_class != NONE => frame.called_class,
            _ => class,
        };
        let this = match frame.this_handle {
            NONE => WordVal::UNDEF,
            handle => self.object_word(handle),
        };
        let related = this.is_object() && self.is_subclass(self.heap.object(this).class, class);
        let scope = self.scope();
        let linked = &self.classes[class as usize];
        let found = linked.methods.get(&name).copied();
        let usable = found.filter(|m| self.may_call(m, scope));
        let (method, stands_in) = match usable {
            Some(method) => (method, false),
            None if found.is_none() && name == self.words.construct => {
                return self.throw_error("Error", "Cannot call constructor".into());
            }
            None if related && linked.magic.call.is_some() => {
                // The object's own `__call`, whatever class was named.
                let own = &self.classes[self.heap.object(this).class as usize];
                (own.magic.call.expect("a subclass inherits `__call`"), true)
            }
            None => match (linked.magic.call_static, found) {
                (Some(method), _) => (method, true),
                (None, Some(method)) => {
                    return self.inaccessible_method(method);
                }
                (None, None) => {
                    let display = linked.display.clone();
                    self.refuse_lacking_method(class)?;
                    let message = format!(
                        "Call to undefined method {display}::{}()",
                        self.text(written)
                    );
                    return self.throw_error("Error", message);
                }
            },
        };
        if method.is_abstract {
            return self.abstract_call(method);
        }
        let mut pending = Pending::new(method.callee);
        pending.class = called;
        if !method.is_static {
            if !related {
                return self.called_statically(method);
            }
            pending.this = self.heap.own(this);
            pending.class = self.heap.object(this).class;
        }
        if stands_in {
            pending.magic = self.heap.own(written);
        }
        self.begin_call(pending);
        Ok(())
    }

    /// `new Order(`: makes the object and opens its constructor call.
    pub(super) fn begin_new(&mut self, class: u32) -> Res {
        if self.classes[class as usize].is(is::CLOSURE) {
            let message = "Instantiation of class Closure is not allowed";
            return self.throw_error("Error", message.into());
        }
        let object = self.instantiate(class)?;
        let constructor = self.classes[class as usize].magic.construct;
        if let Some(method) = constructor
            && method.visibility != Visibility::Public
            && !self.may_call(&method, self.scope())
        {
            // An object that was never constructed is not destructed either.
            self.heap.object_mut(object).flags |= super::heap::OBJECT_DESTRUCTED;
            self.drop_quietly(object);
            let message = format!(
                "Call to {} {}::__construct() from {}",
                visibility_name(method.visibility),
                self.classes[method.declaring as usize].display,
                self.scope_name()
            );
            return self.throw_error("Error", message);
        }
        let mut pending = Pending::new(constructor.map_or(Callee::None, |m| m.callee));
        pending.this = object;
        pending.class = class;
        pending.constructs = true;
        self.begin_call(pending);
        Ok(())
    }

    /// Opens a call to a computed callable: `$handler(`.
    pub(super) fn begin_dynamic_call(&mut self, callable: WordVal) -> Res {
        match self.resolve_callable(callable)? {
            Some(pending) => {
                self.begin_call(pending);
                Ok(())
            }
            None => self.not_callable(callable),
        }
    }

    /// Opens a call to a function known by a symbol.
    pub(super) fn begin_function_call(&mut self, callee: Callee) {
        self.begin_call(Pending::new(callee));
    }

    /// The prepared call as a closure: `strlen(...)`.
    pub(super) fn call_to_closure(&mut self) -> Res<WordVal> {
        let pending = self.pending.pop().expect("a call is being prepared");
        self.top = pending.base as usize;
        if pending.closure.is_object() {
            self.drop_quietly(pending.this);
            return Ok(pending.closure);
        }
        if !pending.magic.is_undef() || pending.constructs {
            self.drop_pending(pending);
            return self.unsupported("a closure of a magic method");
        }
        let scope = match pending.callee {
            Callee::User(function) => self.function_scopes[function as usize],
            _ => NONE,
        };
        self.create_closure(WordClosure {
            callee: pending.callee,
            this: pending.this,
            called_class: pending.class,
            scope,
            is_static: true,
            of_callable: true,
            captures: Vec::new(),
        })
    }

    pub(super) fn create_closure(&mut self, closure: WordClosure) -> Res<WordVal> {
        let class = self.known_class("Closure");
        let object = self.instantiate(class)?;
        self.heap.object_mut(object).payload = Payload::Closure(Box::new(closure));
        Ok(object)
    }
}
