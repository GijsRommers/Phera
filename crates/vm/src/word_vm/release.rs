//! Giving up references: freeing what nobody holds, in PHP's order.
//!
//! ```php
//! $order = null;   // __destruct of the order, then of its lines, in order
//! ```
//!
//! An object's destructor runs first, then its properties are released from
//! first to last, and only then is its number free for the next object. This
//! is a loop over an explicit list rather than recursion, so a linked list of
//! a million nodes frees without touching the Rust stack.

use phera_bytecode::Visibility;

use super::classes::visibility_name;
use super::errors::Severity;
use super::frame::{FRAME_EXTRA_ARGUMENTS, FRAME_OWNS_THIS, FRAME_WIDE, NONE};
use super::heap::{OBJECT_DESTRUCTED, Other, Payload};
use super::val::WordVal;
use super::{Outcome, Res, Unwind, WordVm};

/// One thing still to release.
#[derive(Clone, Copy)]
pub(super) enum Drop {
    Value(WordVal),
    /// The slot of an object whose properties are gone.
    Object(u32),
}

impl WordVm<'_> {
    /// Gives up one reference. Fails with what a destructor threw.
    #[inline(always)]
    pub(super) fn release(&mut self, value: WordVal) -> Res {
        if self.heap.disown(value) {
            self.release_dead(value);
            return self.check_deferred();
        }
        Ok(())
    }

    #[inline(always)]
    pub(super) fn check_deferred(&mut self) -> Res {
        match self.deferred.take() {
            None => Ok(()),
            Some(unwind) => Err(unwind),
        }
    }

    /// Gives up one reference where an exception is already on its way, or
    /// where the value cannot have a destructor. What a destructor throws
    /// stays pending.
    pub fn drop_quietly(&mut self, value: WordVal) {
        if self.heap.disown(value) {
            self.release_dead(value);
        }
    }

    /// Lets go of a value that was on its way somewhere when a step before
    /// its arrival failed.
    pub(super) fn or_drop<T>(&mut self, result: Res<T>, value: WordVal) -> Res<T> {
        if result.is_err() {
            self.drop_quietly(value);
        }
        result
    }

    /// Frees a value whose last reference is gone, and everything only it
    /// held.
    #[inline(never)]
    pub(super) fn release_dead(&mut self, value: WordVal) {
        if self.heap.free_flat(value) {
            return;
        }
        let floor = self.drops.len();
        self.destroy(value);
        while self.drops.len() > floor {
            match self.drops.pop() {
                Some(Drop::Value(value)) => {
                    if !self.heap.let_go(value) {
                        self.destroy(value);
                    }
                }
                Some(Drop::Object(handle)) => self.heap.objects.free(handle),
                None => break,
            }
        }
    }

    /// Takes one dead value apart. Its parts go on the list, last one first.
    fn destroy(&mut self, value: WordVal) {
        let handle = value.handle();
        if value.is_heap_array() {
            let mut parts = std::mem::take(&mut self.scratch);
            let array = &mut self.heap.arrays.data[handle as usize];
            array.owned_reversed(&mut parts);
            array.recycle();
            self.heap.arrays.free(handle);
            self.drops.extend(parts.drain(..).map(Drop::Value));
            self.scratch = parts;
        } else if value.is_object() {
            if value.has_destructor() && !self.destruct(value) {
                return;
            }
            let mut parts = std::mem::take(&mut self.scratch);
            let object = self.heap.object_mut(value);
            self.drops.push(Drop::Object(handle));
            match std::mem::take(&mut object.payload) {
                Payload::None | Payload::Host(_) => {}
                Payload::Array(array) => parts.push(array),
                Payload::Closure(closure) => {
                    parts.extend(closure.captures.iter().rev());
                    parts.push(closure.this);
                }
            }
            // PHP lets go of undeclared properties before the declared ones.
            parts.extend(object.slots.drain(..).rev());
            if let Some(dynamic) = object.dynamic.take() {
                dynamic.owned_reversed(&mut parts);
            }
            let counted = parts.drain(..).filter(|part| part.is_rc());
            self.drops.extend(counted.map(Drop::Value));
            self.scratch = parts;
        } else {
            match std::mem::take(&mut self.heap.others.data[handle as usize]) {
                Other::Ref(inner, _) => self.drops.push(Drop::Value(inner)),
                Other::Iter(iterator) => self.drops.push(Drop::Value(iterator.subject)),
                Other::Host(_) | Other::Int(_) | Other::Free => {}
            }
            self.heap.others.free(handle);
        }
    }

    /// Runs the destructor of an object whose last reference is gone.
    /// `false` when the object is in use again because the destructor stored
    /// it somewhere.
    fn destruct(&mut self, value: WordVal) -> bool {
        let handle = value.handle() as usize;
        self.heap.objects.rc[handle] = 1;
        self.run_destructor(value);
        self.heap.objects.rc[handle] -= 1;
        self.heap.objects.rc[handle] == 0
    }

    /// Runs `__destruct` once. The caller holds the object meanwhile.
    fn run_destructor(&mut self, value: WordVal) {
        let object = self.heap.object_mut(value);
        if object.flags & OBJECT_DESTRUCTED != 0 {
            return;
        }
        object.flags |= OBJECT_DESTRUCTED;
        let class = object.class;
        let Some(method) = self.classes[class as usize].magic.destruct else {
            return;
        };
        if method.visibility != Visibility::Public && !self.may_call(&method, self.scope()) {
            self.refuse_destructor(class, method.visibility);
            return;
        }
        // An exception can be on its way already: a frame is being left, or
        // the destructor before this one threw it.
        let outer = std::mem::replace(&mut self.thrown, WordVal::UNDEF);
        let deferred = self.deferred.take();
        match self.call_sync(method.callee, value, class, &[]) {
            Ok(result) => {
                self.drop_quietly(result);
                self.thrown = outer;
                self.deferred = deferred;
            }
            Err(Unwind::Throw) if !outer.is_undef() => {
                self.chain_previous(self.thrown, outer);
                self.deferred = deferred;
            }
            Err(unwind) => {
                self.drop_quietly(outer);
                self.deferred = Some(unwind);
            }
        }
    }

    /// A `private` or `protected` destructor that is out of reach: an error
    /// while the program runs, a warning after its end.
    fn refuse_destructor(&mut self, class: u32, visibility: Visibility) {
        let call = format!(
            "Call to {} {}::__destruct() from {}",
            visibility_name(visibility),
            self.classes[class as usize].display,
            self.scope_name(),
        );
        let refused = if self.ending {
            self.diagnose(
                Severity::Warning,
                &format!("{call} during shutdown ignored"),
            )
        } else {
            let outer = std::mem::replace(&mut self.thrown, WordVal::UNDEF);
            let thrown = self.throw_error("Error", call);
            if !outer.is_undef() {
                self.chain_previous(self.thrown, outer);
            }
            thrown
        };
        if let Err(unwind) = refused {
            self.deferred = Some(unwind);
        }
    }

    /// Releases every register of the running frame, its `$this` and its
    /// surplus arguments, and removes it. It is removed first, because PHP
    /// runs the destructors of what it held as calls by its caller.
    pub(super) fn leave_frame(&mut self) {
        let frame = self.frames.pop().expect("a function is running");
        let base = frame.base as usize;
        if frame.rc_mask != 0 {
            // Wide frames share bit n across registers n, n+64, ... . Visit
            // each block in order so destructors still run in register order.
            let registers = if frame.flags & FRAME_WIDE != 0 {
                self.program.functions[frame.func_id as usize].registers as usize
            } else {
                64
            };
            for block in (0..registers).step_by(64) {
                let mut mask = frame.rc_mask;
                while mask != 0 {
                    let slot = block + mask.trailing_zeros() as usize;
                    if slot >= registers {
                        break;
                    }
                    mask &= mask - 1;
                    let value = std::mem::replace(&mut self.stack[base + slot], WordVal::UNDEF);
                    self.drop_quietly(value);
                }
            }
        }
        if frame.flags & FRAME_EXTRA_ARGUMENTS != 0
            && let Some((_, arguments)) = self.extra_arguments.pop()
        {
            for argument in arguments {
                self.drop_quietly(argument);
            }
        }
        if frame.flags & FRAME_OWNS_THIS != 0 && frame.this_handle != NONE {
            self.drop_quietly(self.object_word(frame.this_handle));
        }
        self.top = base;
    }

    /// The value word of an object known by its number.
    #[inline(always)]
    pub(super) fn object_word(&self, handle: u32) -> WordVal {
        let class = self.heap.objects.data[handle as usize].class;
        let has_dtor = self.classes[class as usize].magic.destruct.is_some();
        WordVal::object(handle, has_dtor)
    }

    /// The end of the request: reports an uncaught exception, runs the
    /// destructors of what is still alive and frees everything.
    pub(super) fn finish(&mut self, result: Res) -> Outcome {
        let result = match result {
            Err(Unwind::Throw) => self.report_uncaught(),
            result => result,
        };
        // `exit;` ends like the end of the file.
        if result == Err(Unwind::Unsupported) {
            self.run_destructors = false;
        }
        if self.unsupported_feature.is_none() && self.run_destructors {
            self.ending = true;
            self.destroy_globals();
        }
        self.free_everything();
        if self.lossy.get() {
            self.unsupported_feature
                .get_or_insert_with(|| "a message with text that is not UTF-8".to_owned());
        }
        match self.unsupported_feature.take() {
            Some(feature) => Outcome::Unsupported(feature),
            None => Outcome::Finished(self.exit_status),
        }
    }

    /// PHP destroys global variables from the last to the first as long as
    /// that frees an object, then runs the destructors that are left in the
    /// order the objects were created.
    fn destroy_globals(&mut self) {
        let locals = self.program.functions[0].locals as usize;
        loop {
            let mut progress = false;
            for at in (0..locals).rev() {
                let value = self.stack[at];
                let dies = value.is_object() && self.heap.count(value) == 1;
                if dies {
                    self.stack[at] = WordVal::UNDEF;
                    self.drop_quietly(value);
                    progress = true;
                }
                if self.report_deferred() {
                    return;
                }
            }
            if !progress {
                break;
            }
        }
        // A destructor can make objects, which then get their turn too: they
        // come after everything there is.
        self.heap.objects.stop_reuse();
        let mut handle = 0;
        while (handle as usize) < self.heap.objects.data.len() {
            if self.heap.objects.rc[handle as usize] != 0 {
                let value = self.object_word(handle);
                if value.has_destructor() {
                    let value = self.heap.own(value);
                    self.run_destructor(value);
                    self.drop_quietly(value);
                    if self.report_deferred() {
                        return;
                    }
                }
            }
            handle += 1;
        }
    }

    /// An exception out of a destructor at the end of the request ends it.
    fn report_deferred(&mut self) -> bool {
        match self.deferred.take() {
            None => false,
            Some(Unwind::Throw) => {
                // A failure to report has nowhere left to go.
                let _ = self.report_uncaught();
                true
            }
            Some(_) => true,
        }
    }

    /// Releases all the VM holds. Only reference cycles are left after it,
    /// and they are freed as PHP frees them: without destructors.
    fn free_everything(&mut self) {
        for object in &mut self.heap.objects.data {
            object.flags |= OBJECT_DESTRUCTED;
        }
        while let Some(pending) = self.pending.pop() {
            self.drop_pending(pending);
        }
        while !self.frames.is_empty() {
            self.leave_frame();
        }
        let thrown = std::mem::replace(&mut self.thrown, WordVal::UNDEF);
        let mut held: Vec<WordVal> = vec![thrown];
        held.append(&mut self.statics);
        held.push(std::mem::replace(&mut self.converted, WordVal::UNDEF));
        held.append(&mut self.constants);
        held.append(&mut self.captures);
        held.append(&mut self.error_handlers);
        held.extend(self.user_constants.drain().map(|(_, value)| value));
        held.extend(self.other_globals.drain().map(|(_, cell)| cell));
        held.extend(
            self.static_properties
                .drain(..)
                .map(|property| property.cell),
        );
        for constant in self.class_constants.drain(..) {
            if let super::classes::ConstantState::Value(value) = constant.value {
                held.push(value);
            }
        }
        for class in &mut self.classes {
            held.append(&mut class.defaults);
        }
        for value in held {
            self.drop_quietly(value);
        }
        if self.heap.live_count() != 0 {
            self.break_cycles();
        }
        self.leaked = self.heap.live_count();
        self.deferred = None;
    }

    /// Frees objects and arrays that only hold each other.
    fn break_cycles(&mut self) {
        for handle in 0..self.heap.objects.data.len() as u32 {
            if self.heap.objects.rc[handle as usize] == 0 {
                continue;
            }
            let value = self.heap.own(self.object_word(handle));
            let object = self.heap.object_mut(value);
            let mut parts: Vec<WordVal> = std::mem::take(&mut object.slots);
            if let Some(dynamic) = object.dynamic.take() {
                dynamic.owned_reversed(&mut parts);
            }
            if let Payload::Closure(closure) = std::mem::take(&mut object.payload) {
                parts.push(closure.this);
                parts.extend(closure.captures);
            }
            parts.push(value);
            for part in parts {
                self.drop_quietly(part);
            }
        }
        for handle in 0..self.heap.others.data.len() {
            if self.heap.others.rc[handle] != 0
                && let Other::Ref(inner, _) = &mut self.heap.others.data[handle]
            {
                let inner = std::mem::replace(inner, WordVal::NULL);
                self.drop_quietly(inner);
            }
        }
    }
}
