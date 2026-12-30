//! Automatic checkpoints are local to the worker and its immutable environment.
//! There is no stale serving or class warmup for these checkpoints.
use crate::{WebWorker, cache::FileStamp, worker_code_cache::WorkerCodeCache};
use phera_bytecode::CompiledUnit;
use phera_vm::{Snapshot, Vm};
use std::{
    cell::RefCell,
    collections::{HashMap, HashSet},
    path::{Path, PathBuf},
    rc::Rc,
    sync::Arc,
};

#[derive(Default)]
pub(crate) struct WorkerPrefix(RefCell<Option<Entry>>);

struct Entry {
    script: PathBuf,
    tried: Option<u32>,
    ready: Option<Ready>,
}

struct Ready {
    snapshot: Rc<Snapshot>,
    files: Vec<(PathBuf, FileStamp)>,
    directories: Vec<PathBuf>,
    cwd: PathBuf,
}

impl WorkerPrefix {
    pub(crate) fn lookup(&self, script: &Path) -> Option<Rc<Snapshot>> {
        let slot = self.0.borrow();
        let entry = slot.as_ref().filter(|e| e.script == script)?;
        let ready = entry.ready.as_ref()?;
        ready.valid().then(|| ready.snapshot.clone())
    }

    pub(crate) fn prepare(
        &self,
        script: &Path,
        worker: &WebWorker,
    ) -> Option<(Arc<CompiledUnit>, Box<Vm>)> {
        let mut slot = self.0.borrow_mut();
        if slot.as_ref().is_none_or(|e| e.script != script) {
            *slot = Some(Entry {
                script: script.to_owned(),
                tried: None,
                ready: None,
            });
        }
        let entry = slot.as_mut()?;
        let ready = entry.ready.as_ref()?;
        if ready.valid()
            && let Some(unit) = ready.snapshot.prefix_entry()
            && let Some(vm) = ready.snapshot.fork_prefix()
        {
            return Some((unit, vm));
        }
        entry.ready = None;
        entry.tried = None;
        worker.code.invalidate_paths();
        worker.server_storage.borrow_mut().clear();
        None
    }

    pub(crate) fn begin(&self, script: &Path, unit: &CompiledUnit) -> bool {
        let mut slot = self.0.borrow_mut();
        let Some(entry) = slot.as_mut().filter(|e| e.script == script) else {
            return false;
        };
        let Some(metadata) = unit.metadata.as_ref() else {
            return false;
        };
        entry.tried.replace(metadata.id) != Some(metadata.id)
    }

    pub(crate) fn publish(
        &self,
        script: &Path,
        (snapshot, paths): (Snapshot, Vec<PathBuf>),
        worker: &WebWorker,
    ) {
        let Some(ready) = Ready::new(snapshot, paths, &worker.code) else {
            worker.code.invalidate_paths();
            worker.server_storage.borrow_mut().clear();
            return;
        };
        if let Some(entry) = self.0.borrow_mut().as_mut().filter(|e| e.script == script) {
            entry.ready = Some(ready);
        }
    }
}

impl Ready {
    fn new(snapshot: Snapshot, paths: Vec<PathBuf>, cache: &WorkerCodeCache) -> Option<Self> {
        let cwd = std::env::current_dir().ok()?;
        let mut revisions = HashMap::new();
        for (file, id) in snapshot.prefix_revisions() {
            let id = id?;
            // A repeated include could have observed an edit between
            // executions. No single stamp can validate both versions.
            if revisions.insert(file, id).is_some_and(|prior| prior != id) {
                return None;
            }
        }
        let mut files = Vec::with_capacity(paths.len());
        let mut directories = HashSet::new();
        let mut seen = HashSet::new();
        for (index, path) in paths.into_iter().enumerate() {
            if !path.is_absolute() {
                return None;
            }
            for parent in path.ancestors().skip(1) {
                if !directories.insert(parent.to_owned()) {
                    break;
                }
            }
            let canonical = path.canonicalize().ok()?;
            let id = *revisions.get(canonical.to_str()?)?;
            seen.insert(id);
            let stamp =
                cache.prefix_stamp(&path, &canonical, id, snapshot.prefix_relative(index))?;
            files.push((path, stamp));
        }
        // An implicit load without a proven absolute spelling cannot be
        // validated. Never substitute the canonical path for such a lookup.
        if seen.len() != revisions.len() {
            return None;
        }
        let ready = Self {
            snapshot: Rc::new(snapshot),
            files,
            directories: directories.into_iter().collect(),
            cwd,
        };
        ready.valid().then_some(ready)
    }

    fn valid(&self) -> bool {
        // Check the spelling too. Retargeting a directory symlink can change
        // __FILE__ even when the new target is a hard link to the same inode.
        std::env::current_dir().ok().as_ref() == Some(&self.cwd)
            && self.snapshot.prefix_dependencies_valid()
            && self
                .directories
                .iter()
                .all(|path| std::fs::symlink_metadata(path).is_ok_and(|m| m.is_dir()))
            && self
                .files
                .iter()
                .all(|(path, stamp)| stamp.unchanged_file(path))
    }
}
