//! Which function an unqualified built-in call in a namespace means.
//!
//! ```php
//! namespace App;
//! function check($x) { return is_null($x); }
//! check(1);                                   // the global is_null
//! if (true) { function is_null($x) { return 'mine'; } }     // declared later
//! check(1);                                   // still the global is_null
//! function fresh($x) { return is_null($x); }
//! fresh(1);                                   // 'mine': a site that had not run
//! ```
//!
//! `GuardBuiltin` stands before such a call (see the compiler's
//! `namespaced_builtins`). The first time a site runs, PHP's rule decides:
//! `App\is_null` when a function of that name is declared then, the global
//! function otherwise. A global binding sticks even after a later declaration.
//! The VM can fold a fully bound group of sites to one bit in its function facts.
//! On the global answer the built-in's own instruction runs next; otherwise
//! the guard jumps to the general call that follows it.

use phera_bytecode::{SymbolId, Target};
use phera_extension_api::{NativeError, Registry};

use crate::Vm;
use crate::code_table::{CodeTable, FunctionIndex};
use crate::function_table::FunctionTable;
use crate::unit_caches::CachedSite;

#[derive(Clone, Copy)]
pub(crate) enum Resolution {
    Builtin,
    Namespaced,
}

impl CodeTable {
    #[inline]
    pub(crate) fn builtin_resolution(
        &self,
        function: FunctionIndex,
        ip: usize,
    ) -> Option<Resolution> {
        self.read_site(function, ip, |site| match site {
            CachedSite::BuiltinGuard(resolution) => Some(*resolution),
            _ => None,
        })
        .flatten()
    }

    /// Resolve on first execution, including names installed by eval or an
    /// include. The request's own entries are discarded when it is recycled.
    #[cold]
    pub(crate) fn bind_builtin(
        &self,
        functions: &FunctionTable,
        registry: &Registry,
        function: FunctionIndex,
        ip: usize,
        symbol: SymbolId,
    ) -> Option<Resolution> {
        let name = &self.unit(function).symbols.get(symbol.index())?.name;
        let result = if functions.exists(registry, name) {
            Resolution::Namespaced
        } else {
            Resolution::Builtin
        };
        self.write_builtin_site(function, ip, result);
        Some(result)
    }
}

impl Vm {
    pub(crate) fn execute_guard_builtin(
        &mut self,
        symbol: SymbolId,
        call: Target,
    ) -> Result<(), NativeError> {
        let frame = self
            .current()
            .ok_or_else(|| internal_error!("builtin guard frame"))?;
        let function = frame.frame.function;
        let ip = frame.ip();
        let result = self
            .code
            .builtin_resolution(function, ip)
            .or_else(|| {
                self.code
                    .bind_builtin(&self.function_table, &self.registry, function, ip, symbol)
            })
            .ok_or_else(|| internal_error!("builtin guard symbol"))?;
        if matches!(result, Resolution::Namespaced) {
            self.jump(call)?;
        }
        Ok(())
    }

    /// `GuardedNativeSite`: the guard of its site as `GuardBuiltin` checks
    /// it, then, when the built-in stands, the site's call.
    pub(crate) fn guarded_native_site(
        &mut self,
        site: phera_bytecode::NativeSiteId,
        destination: phera_bytecode::Reg,
        call: Target,
    ) -> Result<Option<crate::calls::execution_loop::BatchExit>, NativeError> {
        let frame = self
            .current()
            .ok_or_else(|| internal_error!("builtin guard frame"))?;
        let function = frame.frame.function;
        let ip = frame.ip();
        let symbol = self
            .code
            .function(function)
            .native_sites
            .get(site.index())
            .and_then(|site| site.guard)
            .ok_or_else(|| internal_error!("native site guard"))?;
        let result = self
            .code
            .builtin_resolution(function, ip)
            .or_else(|| {
                self.code
                    .bind_builtin(&self.function_table, &self.registry, function, ip, symbol)
            })
            .ok_or_else(|| internal_error!("builtin guard symbol"))?;
        if matches!(result, Resolution::Namespaced) {
            self.jump(call)?;
            return Ok(None);
        }
        self.call_native_site(site, destination)
    }
}
