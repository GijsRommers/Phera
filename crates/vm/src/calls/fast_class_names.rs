//! Class names that the interpreter loop reads without the VM.
//!
//! ```php
//! class Repository {
//!     public function name(): string { return static::class; }  // FetchClassName
//! }
//! $type = User::class;                                           // FetchClassName
//! ```
//!
//! `Foo::class` is the name as the file resolved it, a string the file's
//! request-local values already hold; `self::class`, `static::class` and
//! `parent::class` are the name of the running code's class scope, called
//! class or parent class. When there is none (`self::class` outside a
//! class), the VM raises PHP's error: this answers [`Step::Slow`].

use phera_bytecode::{Reg, SymbolId};
use phera_value::Value;

use crate::calls::execution_loop::{Machine, Position, Step};
use crate::fast::{ScalarStep, store_value};

impl Machine<'_> {
    /// `FetchClassName`, as `Vm::class_symbol_value` gives it.
    pub(super) fn fetch_class_name<const GUARDED: bool>(
        &mut self,
        position: Position,
        destination: Reg,
        symbol: SymbolId,
    ) -> Step {
        let Some(name) = self.class_name(position, symbol) else {
            return Step::Slow;
        };
        let base = position.frame.base();
        let (slots, rc_bits, heap) = self.registers.tail_parts_mut(base);
        match store_value::<GUARDED, _>(slots, rc_bits, base, heap, destination, name) {
            ScalarStep::Complete | ScalarStep::Released => Step::Done(position.ip),
            ScalarStep::Fallback => Step::Slow,
        }
    }

    /// The name `symbol::class` gives in the running frame.
    pub(super) fn class_name(&self, position: Position, symbol: SymbolId) -> Option<Value> {
        let function = position.frame.function;
        let written = &self
            .code
            .unit(function)
            .symbols
            .get(symbol.index())?
            .written;
        let class = match written.as_str() {
            phera_bytecode::TRAIT_CLASS_NAME => self
                .code
                .facts(function)
                .class()
                .map(|class| self.classes.class(class))
                .or_else(|| self.caller_scope(position))?,
            "self" => self.caller_scope(position)?,
            "static" => {
                let context = self.current_context()?;
                if let Some(this) = context.this() {
                    return Some(self.classes.borrow_for_object(this)?.name_value.clone());
                }
                self.classes.class(context.called_index()?)
            }
            "parent" => self.caller_scope(position)?.parent.as_ref()?,
            _ => {
                return self
                    .code
                    .cache(function)
                    .class_names
                    .get(symbol.index())
                    .cloned();
            }
        };
        Some(class.name_value.clone())
    }
}

impl Machine<'_> {
    /// `Foo::class`, `self::class`, `parent::class` or `static::class` of a
    /// direct form (`crate::native_aot::direct`) running as `function`,
    /// whose class scope is `scope` and called class `called`: the name
    /// [`Self::fetch_class_name`] reads, or `None` where it goes to the VM.
    pub(crate) fn direct_class_name(
        &self,
        function: crate::code_table::FunctionIndex,
        symbol: SymbolId,
        scope: Option<crate::classes::ClassIndex>,
        called: Option<crate::classes::ClassIndex>,
    ) -> Option<Value> {
        let written = &self
            .code
            .unit(function)
            .symbols
            .get(symbol.index())?
            .written;
        let class = match written.as_str() {
            phera_bytecode::TRAIT_CLASS_NAME | "self" => self.classes.class(scope?),
            "static" => self.classes.class(called?),
            "parent" => self.classes.class(scope?).parent.as_ref()?,
            _ => {
                return self
                    .code
                    .cache(function)
                    .class_names
                    .get(symbol.index())
                    .cloned();
            }
        };
        Some(class.name_value.clone())
    }
}
