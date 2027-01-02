//! Automatic checkpoints are local to the worker and its immutable environment.
//! There is no stale serving or class warmup for these checkpoints.
//!
//! The included files are checked as often as opcache checks a script:
//! never with `opcache.validate_timestamps=0`, else once per
//! `opcache.revalidate_freq`. What the script itself asked the filesystem
//! (`file_exists`) is asked again before every fork.
use crate::{WebWorker, cache::PrefixStamp, worker_code_cache::WorkerCodeCache};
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

/// How many scripts a worker remembers, with a checkpoint or without.
const SCRIPTS: usize = 64;

/// How many of them keep a checkpoint, which holds a copy of everything the
/// script has made up to there.
const CHECKPOINTS: usize = 8;

/// A checkpoint that served this many requests was worth observing one.
const WORTHWHILE: u32 = 32;

/// After so many lost checkpoints the pauses begin. The first ones can be a
/// cache that fills or files that are replaced.
const LOST_WITHOUT_PAUSE: u32 = 3;

/// How often the pause doubles: to 1023 requests.
const DOUBLINGS: u32 = 10;

/// The checkpoints of a worker's scripts, and what it knows about scripts
/// without one.
///
/// Observing a request makes it many times slower, so each script is observed
/// once for a version of it, and a second time when the first found a better
/// place for the copy. A checkpoint can be lost: a file that the script asks
/// for comes and goes, or other scripts need the room. Then the script is
/// observed again, after a pause that doubles when it happens again and again.
#[derive(Default)]
pub(crate) struct WorkerPrefix(RefCell<Scripts>);

#[derive(Default)]
struct Scripts {
    /// In no order. The least recently used one makes room for another.
    list: Vec<Script>,
    /// Counts the requests, to tell which script was used last.
    clock: u64,
    /// One bit per revision of a file (`UnitMetadata::id`): those that were
    /// observed. It outlives the entry in `list`, so that scripts in turn
    /// that are too many for the list are not observed at every request.
    observed: Vec<u64>,
    observations: usize,
}

struct Script {
    path: PathBuf,
    /// Its revision (`UnitMetadata::id`), 0 before the first request.
    version: u32,
    used: u64,
    /// After how many requests the script is observed. `None`: this version
    /// was, and is not again.
    observe_after: Option<u32>,
    /// The checkpoints lost since one that was worthwhile.
    lost: u32,
    /// The requests that started from the checkpoint.
    served: u32,
    /// Where the second try takes the copy, see [`Vm::prefix_lost`].
    copy_at: Option<PrefixPlace>,
    ready: Option<Box<Ready>>,
}

impl Scripts {
    fn get(&mut self, path: &Path) -> Option<&mut Script> {
        // As bytes: comparing paths takes them apart.
        self.list
            .iter_mut()
            .find(|script| script.path.as_os_str() == path.as_os_str())
    }

    /// The entry of `path`, which is used now.
    fn enter(&mut self, path: &Path) -> Option<&mut Script> {
        self.clock += 1;
        let used = self.clock;
        if self.get(path).is_none() {
            if self.list.len() == SCRIPTS
                && let Some(oldest) = (0..SCRIPTS).min_by_key(|&index| self.list[index].used)
            {
                self.list.swap_remove(oldest);
            }
            self.list.push(Script {
                path: path.to_owned(),
                version: 0,
                used,
                observe_after: None,
                lost: 0,
                served: 0,
                copy_at: None,
                ready: None,
            });
        }
        let script = self.get(path)?;
        script.used = used;
        Some(script)
    }

    /// Notes that `version` is observed. Whether it was before.
    fn note_observed(&mut self, version: u32) -> bool {
        let (word, bit) = (version as usize / 64, 1 << (version % 64));
        if self.observed.len() <= word {
            self.observed.resize(word + 1, 0);
        }
        let before = self.observed[word];
        self.observed[word] = before | bit;
        before & bit != 0
    }

    /// Takes the least recently used checkpoint when there are too many.
    fn make_room(&mut self) {
        let kept = self.list.iter_mut().filter(|script| script.ready.is_some());
        let (count, oldest) = kept.fold((0, None::<&mut Script>), |(count, oldest), script| {
            let older = match oldest {
                Some(oldest) if oldest.used <= script.used => oldest,
                _ => script,
            };
            (count + 1, Some(older))
        });
        if count > CHECKPOINTS
            && let Some(script) = oldest
        {
            // It may have served many requests. But with more scripts in turn
            // than there is room for, each takes the place of the next.
            script.served = 0;
            script.lost = script.lost.max(LOST_WITHOUT_PAUSE);
            script.lose_checkpoint();
        }
    }
}

impl Script {
    /// The checkpoint is no longer right, or gives way to another.
    fn lose_checkpoint(&mut self) {
        if self.served >= WORTHWHILE {
            self.lost = 0;
        }
        self.lost = (self.lost + 1).min(LOST_WITHOUT_PAUSE + DOUBLINGS);
        self.observe_after = Some((1 << self.lost.saturating_sub(LOST_WITHOUT_PAUSE)) - 1);
        self.served = 0;
        self.copy_at = None;
        self.ready = None;
    }
}

struct Ready {
    snapshot: Rc<Snapshot>,
    files: Vec<(PathBuf, PrefixStamp)>,
    directories: Vec<PathBuf>,
    cwd: PathBuf,
    policy: IncludeCachePolicy,
    /// When the files and directories were last found unchanged.
    checked: Cell<Instant>,
}

impl WorkerPrefix {
    pub(crate) fn lookup(&self, script: &Path) -> Option<Rc<Snapshot>> {
        let mut scripts = self.0.borrow_mut();
        let ready = scripts.get(script)?.ready.as_ref()?;
        ready.valid().then(|| ready.snapshot.clone())
    }

    /// How many requests were observed.
    pub(crate) fn observations(&self) -> usize {
        self.0.borrow().observations
    }

    pub(crate) fn prepare(
        &self,
        script: &Path,
        worker: &WebWorker,
    ) -> Option<(Arc<CompiledUnit>, Box<Vm>)> {
        let mut scripts = self.0.borrow_mut();
        let entry = scripts.enter(script)?;
        let ready = entry.ready.as_ref()?;
        if ready.valid()
            && let Some(unit) = ready.snapshot.prefix_entry()
            && let Some(vm) = ready.snapshot.fork_prefix()
        {
            entry.served = entry.served.saturating_add(1);
            return Some((unit, vm));
        }
        // The request runs the files again. The code cache checks each by the
        // same settings, so an edit does not show earlier because something
        // else ended the checkpoint.
        entry.lose_checkpoint();
        worker.server_storage.borrow_mut().clear();
        None
    }

    /// Whether this request of `script` is to be observed.
    pub(crate) fn begin(&self, script: &Path, unit: &CompiledUnit) -> bool {
        let Some(version) = unit.metadata.as_ref().map(|metadata| metadata.id) else {
            return false;
        };
        let mut scripts = self.0.borrow_mut();
        let observed = scripts.note_observed(version);
        let Some(entry) = scripts.get(script) else {
            return false;
        };
        if entry.version != version {
            // Observed without an entry here: others took its place.
            let forgotten = observed && entry.version == 0;
            entry.version = version;
            entry.lost = 0;
            entry.copy_at = None;
            entry.observe_after = (!forgotten).then_some(0);
        }
        let now = entry.observe_after == Some(0);
        entry.observe_after = entry.observe_after.and_then(|after| after.checked_sub(1));
        scripts.observations += usize::from(now);
        now
    }

    pub(crate) fn copy_at(&self, script: &Path) -> Option<PrefixPlace> {
        self.0.borrow_mut().get(script)?.copy_at
    }

    /// Lets the next request observe the script once more, to take the copy
    /// at `lost`. False when that was tried already.
    pub(crate) fn try_again(&self, script: &Path, lost: PrefixPlace, worker: &WebWorker) -> bool {
        let mut scripts = self.0.borrow_mut();
        let Some(entry) = scripts.get(script).filter(|e| e.copy_at.is_none()) else {
            return false;
        };
        entry.copy_at = Some(lost);
        entry.observe_after = Some(0);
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
        let mut scripts = self.0.borrow_mut();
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
        let Some(entry) = scripts.get(script) else {
            return;
        };
        if edited {
            entry.lose_checkpoint();
        } else {
            entry.served = 0;
            entry.ready = ready.map(Box::new);
            scripts.make_room();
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
            let canonical = match path.canonicalize() {
                Ok(target) => Some(target),
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => None,
                Err(_) => return None,
            };
            let id = *revisions.get(canonical.as_deref().unwrap_or(&path).to_str()?)?;
            seen.insert(id);
            let stamp = cache.prefix_stamp(
                &path,
                canonical.as_deref(),
                id,
                snapshot.prefix_relative(index),
            )?;
            // Image-only paths may lack whole directories. Their stamp
            // re-resolves the complete spelling when validation is due.
            if matches!(stamp, PrefixStamp::File(_)) {
                for parent in path.ancestors().skip(1) {
                    if !directories.insert(parent.to_owned()) {
                        break;
                    }
                }
            }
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
        self.files.iter().all(|(path, stamp)| stamp.unchanged(path))
    }
}
