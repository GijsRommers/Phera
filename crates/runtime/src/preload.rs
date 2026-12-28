//! Composer preload compiles class-map entries and `autoload.files` before
//! a request can reach `require 'vendor/autoload.php'`.

mod composer;

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use crate::{Runtime, RuntimeError};

/// Work performed before the listener was opened.
pub struct PreloadSummary {
    pub compiled: usize,
    pub skipped: usize,
    pub elapsed: Duration,
}

impl Runtime {
    /// Read Composer metadata as data, then compile its source files on
    /// a bounded pool. Blank or absent maps leave the cache empty.
    pub fn preload_composer(&self, project: &Path) -> Result<PreloadSummary, RuntimeError> {
        self.preload_files(project, composer::files)
    }

    /// Compile a bounded sample of regular PHP files without running them.
    /// The map-free case uses the served directory as its only root.
    pub fn preload_tree(&self, root: &Path) -> Result<PreloadSummary, RuntimeError> {
        self.preload_files(root, tree_files)
    }

    fn preload_files(
        &self,
        project: &Path,
        discover: fn(&Path) -> (Vec<PathBuf>, usize),
    ) -> Result<PreloadSummary, RuntimeError> {
        let start = Instant::now();
        let threads = std::thread::available_parallelism().map_or(1, |count| count.get().min(4));
        let executor = tokio::runtime::Builder::new_current_thread()
            .max_blocking_threads(threads)
            .thread_stack_size(phera_parser::PARSER_STACK_BYTES)
            .build()
            .map_err(internal)?;
        let project = project.to_path_buf();
        let (compiled, skipped) = executor.block_on(async {
            let (paths, unavailable) = tokio::task::spawn_blocking(move || discover(&project))
                .await
                .map_err(internal)?;
            let mut groups = vec![Vec::new(); threads];
            for (index, path) in paths.into_iter().enumerate() {
                groups[index % threads].push(path);
            }

            let mut jobs = tokio::task::JoinSet::new();
            for group in groups.into_iter().filter(|group| !group.is_empty()) {
                let cache = self.web_cache.clone();
                jobs.spawn_blocking(move || {
                    let count = group.len();
                    let compiled = group
                        .into_iter()
                        .filter(|path| cache.preload_file(path).is_ok())
                        .count();
                    (compiled, count - compiled)
                });
            }
            let mut compiled = 0;
            let mut skipped = unavailable;
            while let Some(result) = jobs.join_next().await {
                let (success, failure) = result.map_err(internal)?;
                compiled += success;
                skipped += failure;
            }
            Ok::<_, RuntimeError>((compiled, skipped))
        })?;
        Ok(PreloadSummary {
            compiled,
            skipped,
            elapsed: start.elapsed(),
        })
    }
}

fn internal(error: impl std::fmt::Display) -> RuntimeError {
    RuntimeError::Internal(error.to_string())
}

/// Prefer shallow files so a large subtree cannot monopolize startup. Bound
/// directory work independently of the amount of PHP found. Files outside
/// the budget still compile on demand like any ordinary include.
fn tree_files(root: &Path) -> (Vec<PathBuf>, usize) {
    use std::collections::VecDeque;
    const MAX_FILES: usize = 4096;
    let mut bytes = 32 * 1024 * 1024u64;
    let mut entries = 32768;
    let mut paths = Vec::new();
    let mut skipped = 0;
    let Ok(root) = root.canonicalize() else {
        return (paths, 1);
    };
    let mut directories = VecDeque::from([root]);
    while let Some(directory) = directories.pop_front() {
        let Ok(children) = std::fs::read_dir(directory) else {
            skipped += 1;
            continue;
        };
        let mut children = children.take(entries).collect::<Vec<_>>();
        entries -= children.len();
        children.sort_by_cached_key(|child| child.as_ref().ok().map(|entry| entry.file_name()));
        for child in children.into_iter().flatten() {
            if child.file_name().as_encoded_bytes().starts_with(b".") {
                continue;
            }
            let Ok(kind) = child.file_type() else {
                continue;
            };
            let path = child.path();
            if kind.is_dir() {
                directories.push_back(path);
            } else if kind.is_file()
                && path
                    .extension()
                    .is_some_and(|ext| ext.eq_ignore_ascii_case("php"))
            {
                let Ok(meta) = child.metadata() else {
                    skipped += 1;
                    continue;
                };
                if meta.len() > bytes {
                    skipped += 1;
                    continue;
                }
                bytes -= meta.len();
                paths.push(path);
                if paths.len() == MAX_FILES {
                    return (paths, skipped);
                }
            }
        }
        if entries == 0 {
            break;
        }
    }
    (paths, skipped)
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use std::os::unix::fs::symlink;

    #[test]
    fn tree_preload_skips_symlinks_and_oversized_sources() {
        let root = tempfile::tempdir().unwrap();
        let other = tempfile::tempdir().unwrap();
        let file = other.path().join("outside.php");
        std::fs::write(&file, "<?php echo 1;").unwrap();
        symlink(&file, root.path().join("link.php")).unwrap();
        symlink(other.path(), root.path().join("sub")).unwrap();
        symlink(root.path(), root.path().join("cycle")).unwrap();
        std::fs::File::create(root.path().join("large.php"))
            .unwrap()
            .set_len(64 << 20)
            .unwrap();
        let kept = root.path().join("app.php");
        std::fs::write(&kept, "<?php echo 2;").unwrap();
        assert_eq!(
            tree_files(root.path()),
            (vec![kept.canonicalize().unwrap()], 1)
        );
    }
}
