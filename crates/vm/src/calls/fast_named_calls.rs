//! Calls by name that the interpreter loop prepares without the VM.
//!
//! ```php
//! namespace App;
//! $name = trim($input);   // InitCall: App\trim if declared, else \trim
//! log_line($name);        // InitCall of a PHP function declared elsewhere
//! ```
//!
//! The first `InitCall` of a name goes through the VM, which finds the
//! function (with PHP's namespace fallback, at the instruction itself for an
//! unqualified name in a namespace) and remembers what it found for the
//! file, or for that instruction. A declared function cannot go away, so
//! from then on the loop prepares the call from that record: a window for a
//! PHP function, or a window and the callee's description for native code.
//! A name not linked yet, or a callee that is a method or closure, answers
//! [`Step::Slow`] without having changed anything.

use phera_bytecode::SymbolId;

use phera_extension_api::{NativeFn, NativeId, Registry};

use crate::calls::call_state::{CallTarget, Callee};
use crate::calls::callback_binding::ArgumentBinding;
use crate::calls::execution_loop::{Machine, Position, Step};
use crate::calls::pending::{LinkedFunction, prepare_general};
use crate::calls::php_windows::push_php_call;
use crate::calls::prepared_call::CallKind;
use crate::calls::prepared_call::{PreparedCall, PreparedCallee};
use crate::code_table::FunctionIndex;
use crate::unit_caches::{CachedSite, NamedTarget};

/// What the loop does for an `InitCall`, decided while the file's record
/// is borrowed, so that nothing of it is cloned but a general callee.
enum NamedCall {
    Php(FunctionIndex),
    /// A synchronous native function: its number and how many registers
    /// its arguments take.
    Native(NativeId, usize),
    General(Callee),
}

impl Machine<'_> {
    /// `InitCall` of a function the file has linked already.
    #[inline(never)]
    pub(super) fn init_call<const GUARDED: bool>(
        &mut self,
        position: Position,
        symbol: SymbolId,
    ) -> Step {
        let call = match self.named_target(position, symbol) {
            NamedTarget::Php(function) => NamedCall::Php(function),
            NamedTarget::Native(id, slots) => NamedCall::Native(id, slots as usize),
            // The full record: a general callee, or what this site bound.
            NamedTarget::Other | NamedTarget::Diverged => {
                match self
                    .linked(position, symbol, |linked| named_call(linked, self.registry))
                    .flatten()
                {
                    Some(call) => call,
                    None => return Step::Slow,
                }
            }
            NamedTarget::Unknown => return Step::Slow,
        };

        match call {
            NamedCall::Php(function) => {
                let position = if GUARDED {
                    position
                } else {
                    self.path_operands(position)
                };
                if !GUARDED
                    && let Some(step) =
                        self.enter_positional(position, function, CallKind::Function, None, None)
                {
                    return step;
                }
                push_php_call(
                    self.code,
                    (self.stack, self.registers),
                    function,
                    CallKind::Function,
                    [],
                );
                return self.continue_call::<GUARDED>(position, true);
            }
            // A lean record (see `calls::native_calls`).
            NamedCall::Native(id, slots) => {
                let (stack, registers) = (&mut *self.stack, &mut *self.registers);
                let base = registers.len();
                registers.grow_to(base + slots);
                stack.push_call(PreparedCall::new(PreparedCallee::Native(id), base), None);
            }
            NamedCall::General(callee) => prepare_general(self.stack, self.registers, callee),
        }
        self.continue_call::<GUARDED>(position, self.runs_lean())
    }

    /// What the file's cell for `symbol` says this site calls: no `RefCell`
    /// is borrowed and nothing is looked up (see `NamedCalls`). A cell of
    /// an unqualified name in a namespace holds only at a site that bound
    /// its callee; [`NamedTarget::Unknown`] anywhere else.
    #[inline(always)]
    fn named_target(&self, position: Position, symbol: SymbolId) -> NamedTarget {
        let (_, cache, facts) = self.code.function_parts(position.frame.function);
        let Some(calls) = cache.named_calls() else {
            return NamedTarget::Unknown;
        };
        let Some(link) = calls.links.get(symbol.index()).map(std::cell::Cell::get) else {
            return NamedTarget::Unknown;
        };
        if link.per_site
            && !cache
                .site_position(facts, position.ip)
                .is_some_and(|at| calls.is_bound(at))
        {
            return NamedTarget::Unknown;
        }
        link.target
    }

    /// `decide` applied to what the file, or for a namespace fallback this
    /// instruction, linked the name to.
    fn linked<R>(
        &self,
        position: Position,
        symbol: SymbolId,
        decide: impl FnOnce(&LinkedFunction) -> R,
    ) -> Option<R> {
        self.linked_at((position.frame.function, position.ip), symbol, decide)
    }

    /// [`Self::linked`] for the instruction before position `ip` of
    /// `function`.
    pub(crate) fn linked_at<R>(
        &self,
        (function, ip): (FunctionIndex, usize),
        symbol: SymbolId,
        decide: impl FnOnce(&LinkedFunction) -> R,
    ) -> Option<R> {
        let cache = self.code.cache(function);
        let symbols = cache.symbols.try_borrow().ok()?;
        let linked = symbols.get(symbol.index())?.as_ref()?;
        if !matches!(linked, LinkedFunction::NamespaceFallback) {
            return Some(decide(linked));
        }
        // The VM keys the site by the position after the instruction,
        // which is where the loop stands now.
        self.code
            .read_site(function, ip, |site| match site {
                CachedSite::Function(linked) => Some(decide(linked)),
                _ => None,
            })
            .flatten()
    }
}

/// How the loop prepares a call of `linked`, if it does: a PHP function, a
/// synchronous native function linked from a name, or other native code
/// (the callee's description). Methods and closures go to the VM.
fn named_call(linked: &LinkedFunction, registry: &Registry) -> Option<NamedCall> {
    match linked {
        LinkedFunction::Php(function) => Some(NamedCall::Php(*function)),
        LinkedFunction::Other(Callee {
            argument_binding: ArgumentBinding::Caller,
            target: CallTarget::Native(id),
            ..
        }) if let Some(entry) = registry.function_at(*id)
            && matches!(entry.handler, NativeFn::Sync(_) | NativeFn::Lean(_)) =>
        {
            Some(NamedCall::Native(*id, entry.params.len().max(1)))
        }
        LinkedFunction::Other(callee)
            if matches!(
                callee.target,
                CallTarget::Native(_) | CallTarget::Intrinsic(_)
            ) =>
        {
            Some(NamedCall::General(callee.clone()))
        }
        _ => None,
    }
}
