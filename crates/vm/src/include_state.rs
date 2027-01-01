//! Runtime loading and include-once history belong to the current PHP request.

use std::hash::{Hash, Hasher};
use std::rc::Rc;
use std::sync::Arc;

use foldhash::fast::RandomState;
use indexmap::{Equivalent, IndexSet};
use phera_bytecode::CompiledUnit;

use crate::{CodeLoader, IncludeCachePolicy, code_table::FunctionIndex};

/// A file that has run, by its full path: the code has it already.
#[derive(Clone)]
struct IncludedFile(Arc<CompiledUnit>);

impl Hash for IncludedFile {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.0.file.as_str().hash(state);
    }
}

impl PartialEq for IncludedFile {
    fn eq(&self, other: &Self) -> bool {
        self.0.file == other.0.file
    }
}

impl Eq for IncludedFile {}

impl Equivalent<IncludedFile> for str {
    fn equivalent(&self, file: &IncludedFile) -> bool {
        self == file.0.file
    }
}

type IncludedSet = IndexSet<IncludedFile, RandomState>;

/// The runtime supplies code; the VM remembers which files have executed.
///
/// A forked request shares the snapshot's included-file set through `base`
/// without copying its paths, recording any request-local includes in `added`.
#[derive(Clone)]
pub(crate) struct IncludeState {
    loader: Option<Rc<dyn CodeLoader>>,
    pub(crate) policy: IncludeCachePolicy,
    pub(crate) stream_wrappers: bool,
    base: Rc<IncludedSet>,
    added: IncludedSet,
    entry_script: Option<FunctionIndex>,
}

impl IncludeState {
    pub(crate) fn new() -> Self {
        Self {
            loader: None,
            policy: IncludeCachePolicy::default(),
            stream_wrappers: false,
            base: Rc::new(IncludedSet::default()),
            added: IncludedSet::default(),
            entry_script: None,
        }
    }

    /// Copy for a snapshot or a request forked from one.
    ///
    /// When taking the snapshot, `added` is flattened into `base` once so
    /// every subsequent fork shares the entire set via an O(1) `Rc::clone`.
    pub(crate) fn forked(&self) -> Self {
        let base = if self.added.is_empty() {
            self.base.clone()
        } else {
            let mut merged = IncludedSet::with_capacity_and_hasher(
                self.base.len() + self.added.len(),
                RandomState::default(),
            );
            merged.extend(self.base.iter().cloned());
            merged.extend(self.added.iter().cloned());
            Rc::new(merged)
        };
        Self {
            loader: self.loader.clone(),
            policy: self.policy,
            stream_wrappers: self.stream_wrappers,
            base,
            added: IncludedSet::default(),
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
        let files = self.base.iter().chain(self.added.iter());
        files.map(|file| &file.0.file)
    }

    pub(crate) fn contains(&self, file: &str) -> bool {
        self.base.contains(file) || self.added.contains(file)
    }

    pub(crate) fn record(&mut self, unit: &Arc<CompiledUnit>) {
        if !self.base.contains(unit.file.as_str()) {
            self.added.insert(IncludedFile(unit.clone()));
        }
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
        assert!(snapshot.added.is_empty());

        let mut req1 = snapshot.forked();
        let req2 = snapshot.forked();
        assert!(Rc::ptr_eq(&snapshot.base, &req1.base));
        assert!(Rc::ptr_eq(&snapshot.base, &req2.base));

        req1.record(&file("c.php"));
        assert!(req1.contains("a.php"));
        assert!(req1.contains("c.php"));
        assert!(!req2.contains("c.php"));
        assert!(Rc::ptr_eq(&snapshot.base, &req1.base));
        let files: Vec<&str> = req1.files().map(String::as_str).collect();
        assert_eq!(files, vec!["a.php", "b.php", "c.php"]);
    }
}
