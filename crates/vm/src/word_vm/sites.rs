//! What calls, constants and type tests remember at the word they stand at.
//!
//! The general code finds a method once, with every check PHP makes, and
//! then notes its answer in the word's [`MethodSiteCache`] when the same
//! answer will hold next time. Two things can make it differ: the class of
//! the receiver, or the class `static` means. Either is the key of the two
//! entries. An answer that depends on neither is [`FIXED`].

use phera_bytecode::{ClassBinding, SymbolId, WordOpcode};

use super::calls::{Callee, Pending};
use super::frame::NONE;
use super::val::WordVal;
use super::{MethodSiteCache, WordVm};

/// What a site remembers when the general code has to look each time.
pub(super) const GENERAL: u32 = u32::MAX;
/// `new` of a class without a constructor.
pub(super) const NO_CONSTRUCTOR: u32 = u32::MAX - 1;
/// Set beside a function's number when it is called on the caller's `$this`.
pub(super) const PASSES_THIS: u32 = 1 << 31;
/// Set beside the number of a host function, which gets no frame.
const HOST: u32 = 1 << 30;
/// The same for a built-in of this VM.
const BUILT_IN: u32 = 1 << 29;
/// Either of the two.
pub(super) const NATIVE: u32 = HOST | BUILT_IN;
/// In place of the first class: the entry holds for every class, and the
/// second class is the one the call is made on.
const FIXED: u32 = u32::MAX - 1;

impl MethodSiteCache {
    /// What the site found while `static` meant `called`, and the class it
    /// found it for. [`GENERAL`] when it has not looked yet.
    #[inline(always)]
    pub(super) fn found(&self, called: u32) -> (u32, u32) {
        if self.class[0] == FIXED {
            (self.target[0], self.class[1])
        } else {
            // An empty entry has the class `NONE` and the target `GENERAL`.
            (self.get(called).unwrap_or(GENERAL), called)
        }
    }

    fn put_fixed(&mut self, target: u32, class: u32) {
        *self = Self {
            class: [FIXED, class],
            target: [target, GENERAL],
        };
    }
}

impl WordVm<'_> {
    /// The cache of the running word, when it is one of these words: a fused
    /// word keeps something else there.
    pub(super) fn own_site(&self, opcodes: &[WordOpcode]) -> Option<usize> {
        let function = self.function();
        let at = self.frame().ip as usize - 1;
        let running = function.word.ops[at].op;
        let own = opcodes.iter().any(|&opcode| opcode as u8 == running);
        own.then_some(function.first_cache as usize + at)
    }

    /// Whether a name in the source always means the same class there.
    pub(super) fn is_fixed_class(&self, class: SymbolId) -> bool {
        self.lower_symbols[class.index()] != self.words.static_
    }

    /// Keeps `target` at the running word, for every class or for the one
    /// `static` means now.
    pub(super) fn remember(&mut self, opcode: WordOpcode, fixed: bool, target: u32, class: u32) {
        let called = self.frame().called_class;
        let Some(site) = self.own_site(&[opcode]) else {
            return;
        };
        if fixed {
            self.caches[site].put_fixed(target, class);
        } else if called != NONE && class == called {
            self.caches[site].put(called, target);
        }
    }

    /// Keeps the function a call by name was just prepared for, when it
    /// takes every argument by value.
    pub(super) fn remember_call(&mut self, opcode: WordOpcode, fixed: bool) {
        let Some(&pending) = self.pending.last() else {
            return;
        };
        let target = match pending.callee {
            Callee::User(function) => function,
            Callee::Host(function) => function | HOST,
            Callee::Builtin(function) => function | BUILT_IN,
            Callee::None if pending.constructs => NO_CONSTRUCTOR,
            _ => return,
        };
        if pending.by_value && pending.magic.is_undef() && pending.closure.is_undef() {
            self.remember(opcode, fixed, target, pending.class);
        }
    }

    /// The same for `Order::find(`, which may pass on `$this`.
    pub(super) fn remember_static_call(&mut self, class: SymbolId, binding: ClassBinding) {
        let passes_this = self
            .pending
            .last()
            .is_some_and(|pending| pending.this.is_object());
        if !passes_this {
            let fixed = matches!(binding, ClassBinding::Explicit) && self.is_fixed_class(class);
            return self.remember_call(WordOpcode::InitStaticCall, fixed);
        }
        if let Some(Pending {
            callee: Callee::User(function),
            class,
            by_value: true,
            magic,
            ..
        }) = self.pending.last().copied()
            && magic.is_undef()
        {
            self.remember(
                WordOpcode::InitStaticCall,
                false,
                function | PASSES_THIS,
                class,
            );
        }
    }

    /// Opens a call a site knows everything about. `this` changes owner.
    #[inline(never)]
    pub(super) fn prepare(&mut self, function: u32, this: WordVal, class: u32, constructs: bool) {
        self.pending.push(Pending {
            this,
            class,
            base: self.top as u32,
            depth: self.frames.len() as u32,
            constructs,
            by_value: true,
            ..Pending::new(Callee::User(function))
        });
    }

    /// Opens the call of a built-in a site knows.
    #[inline(never)]
    pub(super) fn prepare_native(&mut self, target: u32) {
        let number = target & !NATIVE;
        let callee = if target & HOST != 0 {
            Callee::Host(number)
        } else {
            Callee::Builtin(number)
        };
        self.pending.push(Pending {
            base: self.top as u32,
            depth: self.frames.len() as u32,
            by_value: true,
            ..Pending::new(callee)
        });
    }

    /// Opens the call of a closure of the program. `false` for any other
    /// callable.
    #[inline(never)]
    pub(super) fn prepare_closure(&mut self, callable: WordVal) -> bool {
        if !callable.is_object() {
            return false;
        }
        let super::heap::Payload::Closure(closure) = &self.heap.object(callable).payload else {
            return false;
        };
        let (callee, this, class) = (closure.callee, closure.this, closure.called_class);
        if !matches!(callee, Callee::User(_)) {
            return false;
        }
        let pending = Pending {
            this: self.heap.own(this),
            closure: self.heap.own(callable),
            class,
            ..Pending::new(callee)
        };
        self.begin_call(pending);
        true
    }
}
