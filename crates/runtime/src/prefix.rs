//! Automatic checkpoints are local to the worker and its immutable environment.
//! There is no stale serving or class warmup for these checkpoints.
//!
//! The included files are checked as often as opcache checks a script:
//! never with `opcache.validate_timestamps=0`, else once per
//! `opcache.revalidate_freq`. What the script itself asked the filesystem
//! (`file_exists`) is asked again before every fork.
use crate::{WebWorker, cache::FileStamp, worker_code_cache::WorkerCodeCache};
use phera_bytecode::CompiledUnit;
use phera_vm::{IncludeCachePolicy, PrefixPlace, Snapshot, Vm};
use std::{
    cell::{Cell, RefCell},
    collections::{HashMap, HashSet},
    path::{Path, PathBuf},
    rc::Rc,
    sync::Arc,
    time::Instant,
};

#[derive(Default)]
pub(crate) struct WorkerPrefix(RefCell<Option<Entry>>);

struct Entry {
    script: PathBuf,
    tried: Option<u32>,
    /// Where the second try takes the copy, see [`Vm::prefix_lost`].
    copy_at: Option<PrefixPlace>,
    ready: Option<Ready>,
}

struct Ready {
    snapshot: Rc<Snapshot>,
    files: Vec<(PathBuf, FileStamp)>,
    directories: Vec<PathBuf>,
    cwd: PathBuf,
    policy: IncludeCachePolicy,
    /// When the files and directories were last found unchanged.
    checked: Cell<Instant>,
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
                copy_at: None,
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
        // The request runs the files again. The code cache checks each by the
        // same settings, so an edit does not show earlier because something
        // else ended the checkpoint.
        entry.ready = None;
        entry.tried = None;
        entry.copy_at = None;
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

    pub(crate) fn copy_at(&self, script: &Path) -> Option<PrefixPlace> {
        let slot = self.0.borrow();
        slot.as_ref().filter(|e| e.script == script)?.copy_at
    }

    /// Lets the next request observe the script once more, to take the copy
    /// at `lost`. False when that was tried already.
    pub(crate) fn try_again(&self, script: &Path, lost: PrefixPlace, worker: &WebWorker) -> bool {
        let mut slot = self.0.borrow_mut();
        let Some(entry) = slot
            .as_mut()
            .filter(|e| e.script == script && e.copy_at.is_none())
        else {
            return false;
        };
        entry.copy_at = Some(lost);
        entry.tried = None;
        worker.server_storage.borrow_mut().clear();
        true
    }

    pub(crate) fn publish(
        &self,
        script: &Path,
        (snapshot, paths): (Snapshot, Vec<PathBuf>),
        worker: &WebWorker,
        policy: IncludeCachePolicy,
    ) {
        let mut slot = self.0.borrow_mut();
        let entry = slot.as_mut().filter(|e| e.script == script);
        let ready = Ready::new(snapshot, paths, &worker.code, policy);
        // An edited file: until the interval ends, the worker runs the code
        // from before the edit. A later request can keep a checkpoint.
        let edited = policy.validate_timestamps
            && ready.as_ref().is_some_and(|ready| !ready.files_unchanged());
        let ready = ready.filter(|ready| {
            !edited
                && (!policy.validate_timestamps || ready.directories_unchanged())
                && ready.valid()
        });
        if ready.is_none() {
            worker.server_storage.borrow_mut().clear();
        }
        if let Some(entry) = entry {
            if edited {
                entry.tried = None;
            }
            entry.ready = ready;
        }
    }
}

impl Ready {
    fn new(
        snapshot: Snapshot,
        paths: Vec<PathBuf>,
        cache: &WorkerCodeCache,
        policy: IncludeCachePolicy,
    ) -> Option<Self> {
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
        Some(Self {
            snapshot: Rc::new(snapshot),
            files,
            directories: directories.into_iter().collect(),
            cwd,
            policy,
            checked: Cell::new(Instant::now()),
        })
    }

    fn valid(&self) -> bool {
        std::env::current_dir().ok().as_ref() == Some(&self.cwd)
            && self.snapshot.prefix_dependencies_valid()
            && self.files_current()
    }

    /// Whether the files may be used without another look, or pass one.
    fn files_current(&self) -> bool {
        if !self.policy.validate_timestamps {
            return true;
        }
        let now = Instant::now();
        let elapsed = now.saturating_duration_since(self.checked.get());
        if elapsed < self.policy.revalidate_freq && !self.policy.revalidate_path {
            return true;
        }
        let unchanged = self.directories_unchanged() && self.files_unchanged();
        if unchanged {
            self.checked.set(now);
        }
        unchanged
    }

    /// Checks the spelling too. Retargeting a directory symlink can change
    /// `__FILE__` even when the new target is a hard link to the same inode.
    fn directories_unchanged(&self) -> bool {
        self.directories
            .iter()
            .all(|path| std::fs::symlink_metadata(path).is_ok_and(|m| m.is_dir()))
    }

    fn files_unchanged(&self) -> bool {
        self.files
            .iter()
            .all(|(path, stamp)| stamp.unchanged_file(path))
    }
}
