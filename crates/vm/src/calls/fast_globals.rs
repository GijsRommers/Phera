//! Reads of superglobals and `$GLOBALS['name']`, in the interpreter loop.
//!
//! ```php
//! $method = $_SERVER['REQUEST_METHOD'];        // Fetch, Read
//! $page = $_GET['page'] ?? 1;                  // Fetch, Quiet
//! if (isset($_COOKIE[$name])) { ... }          // Fetch, Isset
//! array_key_exists($key, $_ENV);               // Fetch or SendPath
//! $GLOBALS['wp_query'];                        // Fetch, Read
//! ```
//!
//! The value is lent by the request's table of globals for the one read, so
//! that only the element is copied and the global itself stays what it was,
//! with no owner added.
//!
//! The VM reads the rest, of which nothing has been done here:
//! - a global that a file's running code holds in a register, and one that
//!   does not exist: the table has no value for either;
//! - a missing element in a plain read, which warns;
//! - a level that is not an array, and a key that PHP converts;
//! - every write, and `$GLOBALS` as a whole.

use phera_bytecode::{FetchMode, PathBase, Reg};
use phera_value::Value;

use crate::calls::execution_loop::{Machine, Position, Step};
use crate::calls::path_reads::global_read_step;
use crate::flat_paths::PathView;

impl<'a> Machine<'a> {
    /// `Fetch` in `mode` of a path that starts at a global. `None` has done
    /// nothing.
    #[inline(never)]
    pub(super) fn fetch_global<const GUARDED: bool>(
        &mut self,
        position: Position,
        destination: Reg,
        body: PathView<'_>,
        mode: FetchMode,
    ) -> Option<Step> {
        let global = self.table_global(position, body)?;
        let held;
        let root = match global {
            Value::Reference(cell) => {
                held = cell.try_borrow().ok()?;
                &*held
            }
            value => value,
        };
        global_read_step::<GUARDED, _>(
            root,
            body.steps,
            (destination, mode),
            self.code.instructions(position.frame.function),
            self.registers.frame_mut(position.frame.base()),
            position.ip,
        )
        .map(Step::Done)
    }

    /// The value of a path that starts at a global, for a callee that takes
    /// a value.
    #[inline(never)]
    pub(super) fn global_value(&self, position: Position, body: PathView<'_>) -> Option<Value> {
        let global = self.table_global(position, body)?;
        let root = global.try_deref().ok()?;
        if body.steps.is_empty() {
            return (!root.is_reference()).then(|| root.clone());
        }
        self.walk_array_indices(position, &root, body.steps, false)
    }

    /// What the table of globals holds for the global that `body` starts at.
    #[inline]
    fn table_global(&self, position: Position, body: PathView<'_>) -> Option<&'a Value> {
        let PathBase::GlobalNamed { name, .. } = body.base else {
            return None;
        };
        let name = self
            .registers
            .value_at(position.frame.base() + name.index())?
            .as_str_bytes()?;
        let name = std::str::from_utf8(name).ok()?;
        let globals: &'a crate::globals::Globals = self.globals;
        let value = globals.get(name)?;
        debug_assert!(
            !self.file_register(name),
            "global ${name} is in the table and in a register"
        );
        Some(value)
    }

    /// Whether the file-scope code that owns the globals has a register for
    /// `name`: its value is there, and its place in the table vacant.
    #[cfg(debug_assertions)]
    fn file_register(&self, name: &str) -> bool {
        let files = self
            .stack
            .frames()
            .iter()
            .take_while(|frame| self.code.local(frame.function).is_none());
        files.last().is_some_and(|frame| {
            let names = &self.code.unit(frame.function).names;
            let locals = &self.code.function(frame.function).locals;
            locals.iter().any(|local| names[local.index()] == name)
        })
    }

    #[cfg(not(debug_assertions))]
    fn file_register(&self, _name: &str) -> bool {
        false
    }
}
