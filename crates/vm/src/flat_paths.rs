//! The paths of a file's functions in one table, for the interpreter loop.
//!
//! ```php
//! return $this->instances[$id];          // base $this, steps ->instances, [$id]
//! return self::$booted[$class] ?? null;  // base self::$booted, step [$class]
//! ```
//!
//! The compiled file keeps a list of paths per function and a list of steps
//! per path. A read that starts at the file follows five pointers before it
//! knows its first step. Here the paths of all functions are next to each
//! other, main's first, and a path has its steps with it: a function's paths
//! start at [`FunctionFacts::first_path`], where its property sites start too
//! (`UnitCache::prop_sites_slice`).

use std::rc::Rc;

use phera_bytecode::{CompiledUnit, Path, PathBase, PathId, Step};

use crate::code_table::CodeTable;
use crate::function_facts::FunctionFacts;

/// How many steps a [`PathRecord`] holds. The few longer paths are read from
/// the compiled file.
const STEPS: usize = 2;

/// One path of a function of the file.
#[repr(align(32))]
pub(crate) struct PathRecord {
    base: PathBase,
    /// The path's steps, when there are at most [`STEPS`].
    steps: [Step; STEPS],
    /// How many steps the path has, [`PathRecord::LONG`] for more than fit.
    length: u8,
}

const _: () = assert!(std::mem::size_of::<PathRecord>() == 32);

/// A path as the loop reads it: where it starts and the steps from there.
#[derive(Clone, Copy)]
pub(crate) struct PathView<'a> {
    pub(crate) base: PathBase,
    pub(crate) steps: &'a [Step],
}

impl PathRecord {
    const LONG: u8 = u8::MAX;

    fn new(path: &Path) -> Self {
        let mut steps = [Step::Append; STEPS];
        let length = match steps.get_mut(..path.steps.len()) {
            Some(place) => {
                place.copy_from_slice(&path.steps);
                path.steps.len() as u8
            }
            None => Self::LONG,
        };
        Self {
            base: path.base,
            steps,
            length,
        }
    }

    /// The paths of `unit`: those of its top-level code, then those of each
    /// function in turn.
    pub(crate) fn of(unit: &CompiledUnit) -> Rc<[Self]> {
        std::iter::once(&unit.main)
            .chain(&unit.functions)
            .flat_map(|function| function.paths.iter().map(Self::new))
            .collect()
    }
}

impl<'a> From<&'a Path> for PathView<'a> {
    fn from(path: &'a Path) -> Self {
        Self {
            base: path.base,
            steps: &path.steps,
        }
    }
}

impl CodeTable {
    /// Path `path` of the function that `facts` describes.
    #[inline(always)]
    pub(crate) fn path(&self, facts: &FunctionFacts, path: PathId) -> Option<PathView<'_>> {
        self.short_path(facts, path)
            .or_else(|| self.long_path(facts, path))
    }

    /// [`Self::path`] if its steps are in the record itself, as nearly all
    /// are. A caller that leaves the others to code of its own keeps the
    /// path in registers.
    #[inline(always)]
    pub(crate) fn short_path(&self, facts: &FunctionFacts, path: PathId) -> Option<PathView<'_>> {
        let paths = self.unit_cache(facts).paths();
        let record = paths.get(facts.first_path as usize + path.index())?;
        Some(PathView {
            base: record.base,
            steps: record.steps.get(..usize::from(record.length))?,
        })
    }

    #[cold]
    #[inline(never)]
    pub(crate) fn long_path(&self, facts: &FunctionFacts, path: PathId) -> Option<PathView<'_>> {
        self.function_of(facts)
            .paths
            .get(path.index())
            .map(PathView::from)
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use phera_bytecode::PathId;

    use crate::code_table::CodeTable;

    /// Every path of every function, short or long, is what the file says.
    #[test]
    fn a_view_is_the_path_of_the_file() {
        let source = r#"<?php
            $main['a']['b']['c'] = 1;
            function none($a) { return $a; }
            class C {
                private $list = []; private static $all = [];
                function short($k) { return $this->list[$k] ?? self::$all[$k] ?? $this->list; }
                function long($k) { return $this->list[$k][$k][$k][$k] ?? null; }
                function last($k) { $this->list[] = $k; return isset($k->a->b, $this->list[$k]); }
            }
        "#;
        let unit = Arc::new(phera_compiler::compile(source, "paths.php").unwrap());
        let mut code = CodeTable::default();
        code.load(&unit);
        let (mut paths, mut longest) = (0, 0);
        for local in std::iter::once(None).chain((0..unit.functions.len()).map(Some)) {
            let function = code.index_in(&unit, local);
            let facts = code.facts(function);
            for (number, path) in code.function(function).paths.iter().enumerate() {
                let view = code.path(facts, PathId(number as u32)).unwrap();
                assert_eq!((view.base, view.steps), (path.base, &path.steps[..]));
                paths += 1;
                longest = longest.max(path.steps.len());
            }
        }
        assert!(paths > 6 && longest > super::STEPS, "{paths} {longest}");
    }
}
