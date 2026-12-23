//! The PHP scripts the AOT 2.0 tests generate code for.

use std::path::{Path, PathBuf};

use crate::program::Program;

/// A PHP script, and the name of the code committed for it.
pub struct Fixture {
    pub name: &'static str,
    pub source: String,
    pub program: Program,
}

pub const SCRIPTS: [&str; 5] = ["loops", "objects", "exceptions", "strings", "references"];
pub const BENCHMARKS: [&str; 2] = ["bench_calls", "bench_framework_patterns"];

impl Fixture {
    /// One of [`SCRIPTS`], or of [`BENCHMARKS`] with fewer rounds. Only the
    /// `{main}` of a benchmark knows that number, and that is never compiled.
    pub fn new(name: &'static str) -> Self {
        let source = if SCRIPTS.contains(&name) {
            read(&directory().join(format!("{name}.php")))
        } else {
            let file = format!("../../benchmarks/{}.php", name.replace('_', "-"));
            let source = read(&Path::new(env!("CARGO_MANIFEST_DIR")).join(file));
            let (start, rest) = source.rsplit_once("echo run(").expect("a call of `run`");
            let (_, end) = rest.split_once(')').expect("its rounds");
            format!("{start}echo run(20){end}")
        };
        Self {
            name,
            program: Program::new(&source),
            source,
        }
    }

    /// Where the generated code is committed.
    pub fn path(&self) -> PathBuf {
        let dir = directory();
        let dir = if phera_bytecode::SPLIT_BUILTIN_FALLBACKS
            && matches!(self.name, "strings" | "bench_framework_patterns")
        {
            dir.join("split")
        } else {
            dir
        };
        dir.join(format!("{}.rs", self.name))
    }
}

fn directory() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/aot2")
}

fn read(path: &Path) -> String {
    std::fs::read_to_string(path).unwrap_or_else(|error| panic!("{}: {error}", path.display()))
}
