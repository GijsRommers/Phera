//! Every `.phpt` fixture of the repository on the word VM.
//!
//! A fixture ends in one of three ways. The word VM refuses it, because it
//! uses something the word VM does not have; that is allowed, and counted.
//! Its output is what the fixture expects. Or it differs: then it is a
//! defect, and has to be in `known-differences.txt`. A name in that list that
//! no longer differs fails as well, so the list only gets shorter.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

use phera_runtime::ImageTarget;
use phera_runtime::image::compile_bytes_for_target;
use phera_runtime::word_vm_host::RuntimeHost;
use phera_vm::word_vm::Outcome;

/// At least this many fixtures run to their end. Raise it with the support.
const SUPPORTED_AT_LEAST: usize = 1450;

fn fixtures(directory: &Path, found: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(directory).expect("the fixtures") {
        let path = entry.expect("a fixture").path();
        if path.is_dir() {
            fixtures(&path, found);
        } else if path
            .extension()
            .is_some_and(|extension| extension == "phpt")
        {
            found.push(path);
        }
    }
}

/// The script and the exact output of a fixture. One with settings, or with
/// a pattern for its output, is for the `phpt` runner.
fn sections(fixture: &str) -> Option<(&str, &str)> {
    if ["--INI--", "--SKIPIF--", "--EXTENSIONS--"]
        .iter()
        .any(|name| fixture.contains(name))
    {
        return None;
    }
    let (_, rest) = fixture.split_once("--FILE--\n")?;
    rest.split_once("--EXPECT--\n")
}

enum Ending {
    Same,
    Different,
    Refused,
}

/// Runs a script that stands in a file, as for PHP: some read their own.
fn run(host: &RuntimeHost, script: &Path, source: &str, expected: &str) -> Ending {
    std::fs::write(script, source).expect("a temporary file");
    let name = script.to_string_lossy();
    let unit = compile_bytes_for_target(source.as_bytes(), &name, ImageTarget::Cli);
    let Ok(run) = unit
        .map_err(drop)
        .and_then(|unit| host.run(&unit).map_err(drop))
    else {
        // Not even PHP code, or a feature that is known to be missing.
        return Ending::Refused;
    };
    let same = String::from_utf8_lossy(&run.output).trim() == expected.trim();
    match run.outcome {
        Outcome::Unsupported(_) => Ending::Refused,
        Outcome::Finished(_) if same => Ending::Same,
        Outcome::Finished(_) => Ending::Different,
    }
}

#[test]
fn fixtures_are_equal_or_refused() {
    let root = super::repository().join("tests/fixtures");
    let mut found = Vec::new();
    fixtures(&root, &mut found);
    let directory = std::env::temp_dir().join(format!("phera-word-vm-{}", std::process::id()));
    std::fs::create_dir_all(&directory).expect("a temporary directory");

    let next = AtomicUsize::new(0);
    let supported = AtomicUsize::new(0);
    let refused = AtomicUsize::new(0);
    let different = Mutex::new(BTreeSet::new());
    let work = || {
        let host = RuntimeHost::default();
        while let Some(path) = found.get(next.fetch_add(1, Ordering::Relaxed)) {
            let Ok(fixture) = std::fs::read_to_string(path) else {
                continue;
            };
            let Some((source, expected)) = sections(&fixture) else {
                continue;
            };
            let name = path
                .strip_prefix(&root)
                .expect("below the root")
                .with_extension("");
            let name = name.to_string_lossy().into_owned();
            let script = directory.join(format!("{}.php", name.replace('/', "__")));
            match run(&host, &script, source, expected) {
                Ending::Same => supported.fetch_add(1, Ordering::Relaxed),
                Ending::Refused => refused.fetch_add(1, Ordering::Relaxed),
                Ending::Different => usize::from(different.lock().expect("no panic").insert(name)),
            };
        }
    };
    std::thread::scope(|scope| {
        for _ in 0..std::thread::available_parallelism()
            .map_or(4, usize::from)
            .min(8)
        {
            // Callbacks inside callbacks use the Rust stack, in a debug build
            // a lot of it.
            let thread = std::thread::Builder::new().stack_size(64 << 20);
            thread.spawn_scoped(scope, work).expect("a thread");
        }
    });
    let _ = std::fs::remove_dir_all(&directory);

    let different = different.into_inner().expect("no panic");
    let list = std::fs::read_to_string(super::programs().join("known-differences.txt"));
    let list = list.expect("the known differences");
    let known = list
        .lines()
        .filter(|line| !line.is_empty() && !line.starts_with('#'));
    let known: BTreeSet<String> = known.map(str::to_owned).collect();
    let (supported, refused) = (supported.into_inner(), refused.into_inner());
    println!(
        "{supported} equal, {refused} refused, {} known to differ",
        known.len()
    );
    let new: Vec<_> = different.difference(&known).collect();
    assert!(new.is_empty(), "these fixtures differ now: {new:#?}");
    let solved: Vec<_> = known.difference(&different).collect();
    assert!(
        solved.is_empty(),
        "take these from known-differences.txt: {solved:#?}"
    );
    assert!(
        supported >= SUPPORTED_AT_LEAST,
        "only {supported} fixtures still run"
    );
}
