//! Runtime loading and include-once history belong to the current PHP request.

use std::rc::Rc;
use std::sync::Arc;

use foldhash::HashSet;
use phera_bytecode::CompiledUnit;

use crate::{CodeLoader, IncludeCachePolicy, code_table::FunctionIndex};

/// The files that have run, in order, each path once.
#[derive(Clone, Default)]
struct IncludedFiles {
    /// The compiled files, which have the paths already.
    files: Vec<Arc<CompiledUnit>>,
    /// A bit for each path number in the process
    /// ([`phera_bytecode::UnitMetadata::path`]).
    numbers: Vec<u64>,
    /// The paths of the files that have no such number: code from a stream.
    unnumbered: HashSet<Box<str>>,
}

impl IncludedFiles {
    fn has_number(&self, number: u32) -> bool {
        let word = self.numbers.get(number as usize / 64);
        word.is_some_and(|word| word & 1 << (number % 64) != 0)
    }

    fn contains(&self, unit: &CompiledUnit) -> bool {
        let number = match &unit.metadata {
            Some(metadata) => Some(metadata.path),
            None => phera_bytecode::name_keys::known_path_number(&unit.file),
        };
        number.is_some_and(|number| self.has_number(number))
            || !self.unnumbered.is_empty() && self.unnumbered.contains(unit.file.as_str())
    }

    /// Adds `unit`, whose path is not there yet.
    fn push(&mut self, unit: &Arc<CompiledUnit>) {
        match &unit.metadata {
            Some(metadata) => {
                let word = metadata.path as usize / 64;
                if self.numbers.len() <= word {
                    self.numbers.resize(word + 1, 0);
                }
                self.numbers[word] |= 1 << (metadata.path % 64);
            }
            None => {
                self.unnumbered.insert(unit.file.as_str().into());
            }
        }
        self.files.push(unit.clone());
    }
}

/// The runtime supplies code; the VM remembers which files have executed.
///
/// A forked request shares the snapshot's included-file set through `base`
/// without copying its paths, recording any request-local includes in `added`.
#[derive(Clone)]
pub(crate) struct IncludeState {
    loader: Option<Rc<dyn CodeLoader>>,
    pub(crate) policy: IncludeCachePolicy,
    pub(crate) stream_wrappers: bool,
    base: Rc<IncludedFiles>,
    added: IncludedFiles,
    entry_script: Option<FunctionIndex>,
}

impl IncludeState {
    pub(crate) fn new() -> Self {
        Self {
            loader: None,
            policy: IncludeCachePolicy::default(),
            stream_wrappers: false,
            base: Rc::new(IncludedFiles::default()),
            added: IncludedFiles::default(),
            entry_script: None,
        }
    }

    /// Copy for a snapshot or a request forked from one.
    ///
    /// When taking the snapshot, `added` is flattened into `base` once so
    /// every subsequent fork shares the entire set via an O(1) `Rc::clone`.
    pub(crate) fn forked(&self) -> Self {
        let base = if self.added.files.is_empty() {
            self.base.clone()
        } else {
            let mut merged = (*self.base).clone();
            for file in &self.added.files {
                merged.push(file);
            }
            Rc::new(merged)
        };
        Self {
            loader: self.loader.clone(),
            policy: self.policy,
            stream_wrappers: self.stream_wrappers,
            base,
            added: IncludedFiles::default(),
            entry_script: self.entry_script,
        }
    }

    pub(crate) fn set_loader(&mut self, loader: Rc<dyn CodeLoader>) {
        self.loader = Some(loader);
    }

    /// Clone the runtime handle so an include may await loading without borrowing state.
    pub(crate) fn loader(&self) -> Option<Rc<dyn CodeLoader>> {
        self.loader.clone()
    }

    pub(crate) fn entry_script(&self) -> Option<FunctionIndex> {
        self.entry_script
    }

    pub(crate) fn record_entry(&mut self, main: FunctionIndex, unit: &Arc<CompiledUnit>) {
        self.entry_script = Some(main);
        self.record(unit);
    }

    pub(crate) fn files(&self) -> impl Iterator<Item = &String> {
        let files = self.base.files.iter().chain(&self.added.files);
        files.map(|file| &file.file)
    }

    /// Whether a file with the path of `unit` ran.
    pub(crate) fn contains(&self, unit: &CompiledUnit) -> bool {
        self.base.contains(unit) || self.added.contains(unit)
    }

    /// Notes that `unit` runs. `false` when a file with its path did before.
    pub(crate) fn record(&mut self, unit: &Arc<CompiledUnit>) -> bool {
        let is_new = !self.contains(unit);
        if is_new {
            self.added.push(unit);
        }
        is_new
    }
}

#[cfg(test)]
mod tests {
    use std::rc::Rc;

    use super::IncludeState;

    fn file(name: &str) -> std::sync::Arc<phera_bytecode::CompiledUnit> {
        phera_compiler::compile("<?php", name).unwrap().into()
    }

    #[test]
    fn forked_shares_snapshot_base_and_isolates_request_includes() {
        let mut boot = IncludeState::new();
        boot.record(&file("a.php"));
        boot.record(&file("b.php"));

        // Snapshot creation flattens boot's added files into a shared Rc base.
        let snapshot = boot.forked();
        assert!(snapshot.added.files.is_empty());

        let mut req1 = snapshot.forked();
        let req2 = snapshot.forked();
        assert!(Rc::ptr_eq(&snapshot.base, &req1.base));
        assert!(Rc::ptr_eq(&snapshot.base, &req2.base));

        req1.record(&file("c.php"));
        assert!(req1.contains(&file("a.php")));
        assert!(req1.contains(&file("c.php")));
        assert!(!req2.contains(&file("c.php")));
        assert!(Rc::ptr_eq(&snapshot.base, &req1.base));
        let files: Vec<&str> = req1.files().map(String::as_str).collect();
        assert_eq!(files, vec!["a.php", "b.php", "c.php"]);
    }
    #[test]
    fn a_path_counts_once_for_every_revision_and_for_a_stream() {
        let numbered = |name: &str| {
            let mut unit = phera_compiler::compile("<?php", name).unwrap();
            unit.metadata = Some(std::sync::Arc::new(phera_bytecode::UnitMetadata::new(
                &unit,
            )));
            std::sync::Arc::new(unit)
        };
        let mut state = IncludeState::new();
        assert!(state.record(&numbered("state/a.php")));
        assert!(!state.record(&numbered("state/a.php")));
        assert!(!state.record(&file("state/a.php")));
        assert!(state.record(&file("state/b.php")));
        let mut state = state.forked();
        assert!(!state.record(&file("state/b.php")));
        assert!(!state.record(&numbered("state/b.php")));
        assert!(!state.contains(&numbered("state/c.php")));
        let files: Vec<&str> = state.files().map(String::as_str).collect();
        assert_eq!(files, ["state/a.php", "state/b.php"]);
    }
}
