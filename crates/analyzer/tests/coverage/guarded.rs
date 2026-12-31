//! Standalone probe for a directory of PHP sources. Link the workspace
//! compiler externally to avoid a compiler dependency in the analyzer.
//! Run with --cfg baseline for the same measurement on a pre-change rlib.
//!
//! cargo build -p phera-analyzer -p phera-compiler -p phera-bytecode
//! d=target/debug
//! rustc --edition 2024 crates/analyzer/tests/coverage/guarded.rs -L dependency=$d/deps \
//!   --extern phera_compiler=$d/libphera_compiler.rlib \
//!   --extern phera_bytecode=$d/libphera_bytecode.rlib \
//!   --extern phera_analyzer=$d/libphera_analyzer.rlib -o $d/guarded
//! $d/guarded path/to/package [--close-only | --precompiled]
//! --precompiled moves bytecode into each run outside the compiler.
//! On Linux, thread CPU time excludes time waiting for other builders.
#![forbid(unsafe_code)]

use phera_analyzer::sound::*;
use phera_bytecode::facts::*;
use std::path::Path;
use std::time::Instant;

fn thread_ns() -> Option<u64> {
    std::fs::read_to_string("/proc/thread-self/schedstat")
        .ok()?
        .split_whitespace()
        .next()?
        .parse()
        .ok()
}

fn collect(root: &Path, dir: &Path, files: &mut Vec<DiscoveredFile>) {
    for entry in std::fs::read_dir(dir).unwrap() {
        let entry = entry.unwrap();
        let path = entry.path();
        if entry.file_type().unwrap().is_dir() {
            collect(root, &path, files);
        } else if path.extension().is_some_and(|ext| ext == "php") {
            files.push(DiscoveredFile {
                relative_path: path.strip_prefix(root).unwrap().to_string_lossy().into(),
                path,
                always_loaded: false,
                is_entry: false,
            });
        }
    }
}

fn main() {
    let root = std::fs::canonicalize(std::env::args_os().nth(1).unwrap()).unwrap();
    let mut files = Vec::new();
    collect(&root, &root, &mut files);
    files.sort_by(|a, b| a.path.cmp(&b.path));
    let world = DiscoveredWorld {
        files,
        project_root: root.clone(),
        framework: None,
        classmap: Default::default(),
        autoload_files: vec![],
        skipped_missing: 0,
    };
    let config = BuildConfig {
        project_root: root,
        mode: BuildMode::Hybrid,
        entries: vec![],
        include_globs: vec![],
        exclude_globs: vec![],
        include_dev: false,
        allow: vec![],
        native_classes: Default::default(),
        native_functions: Default::default(),
        native_supertypes: Default::default(),
    };
    let compile = |p: &Path, bytes: &[u8]| {
        phera_compiler::compile_bytes(bytes, &p.to_string_lossy()).map_err(|e| format!("{e:?}"))
    };
    if std::env::args_os()
        .nth(2)
        .is_some_and(|a| a == "--precompiled")
    {
        let inputs = world
            .files
            .iter()
            .map(|file| {
                let bytes = std::fs::read(&file.path).unwrap();
                (file.path.clone(), compile(&file.path, &bytes))
            })
            .collect::<std::collections::BTreeMap<_, _>>();
        for _ in 0..11 {
            let files = std::cell::RefCell::new(inputs.clone());
            let initial = world.clone();
            let cpu = thread_ns();
            let start = Instant::now();
            let result = close_and_analyze(
                &config,
                initial,
                |p, _| {
                    files
                        .borrow_mut()
                        .remove(p)
                        .expect("include outside the precompiled directory")
                },
                |_| [0; 16],
            )
            .unwrap();
            let wall = start.elapsed();
            let cpu = cpu
                .zip(thread_ns())
                .map(|(a, b)| b.saturating_sub(a) as f64 / 1e6);
            println!(
                "files={} close_ms={:.2} cpu_ms={cpu:?}",
                result.units.len(),
                wall.as_secs_f64() * 1000.
            );
        }
        return;
    }
    let start = Instant::now();
    let w = close_and_analyze(&config, world, compile, |_| [0; 16]).unwrap();
    let elapsed = start.elapsed();
    if std::env::args_os()
        .nth(2)
        .is_some_and(|a| a == "--close-only")
    {
        println!(
            "files={} close_ms={:.2}",
            w.units.len(),
            elapsed.as_secs_f64() * 1000.
        );
        return;
    }
    let mut layouts = 0;
    let mut nonempty = 0;
    let mut methods = 0;
    let mut checks = 0;
    #[cfg(baseline)]
    let docs = 0;
    #[cfg(not(baseline))]
    let mut docs = 0;
    for (i, _c) in w.program_facts.classes.iter().enumerate() {
        #[cfg(baseline)]
        let slots = w.program_facts.classes[i]
            .flags
            .contains(ClassFlags::LAYOUT_EXACT)
            .then_some(&_c.slots);
        #[cfg(not(baseline))]
        let slots = w.guarded_layout(ClassRef(i as u32)).map(|l| l.slots);
        if let Some(slots) = slots {
            layouts += 1;
            nonempty += usize::from(!slots.is_empty());
        }
    }
    for (unit, facts) in w.units.iter().zip(&w.unit_facts) {
        for (i, f) in std::iter::once(&unit.unit.main)
            .chain(&unit.unit.functions)
            .enumerate()
        {
            #[cfg(baseline)]
            {
                let mut last = None;
                for call in &facts.functions[i].calls {
                    if call.flags.contains(CallFlags::METHOD_GUARD) && last != Some(call.at) {
                        methods += 1;
                        last = Some(call.at);
                    }
                    if call.flags.contains(CallFlags::ARGS_EXACT) {
                        let count = match f.instructions[call.at as usize] {
                            phera_bytecode::Instruction::CallDirect { count, .. } => count,
                            phera_bytecode::Instruction::CallMethod { site, .. } => {
                                f.method_sites[site.index()].arguments
                            }
                            _ => 0,
                        };
                        let target = &w.units[call.target.unit.0 as usize].unit.functions
                            [call.target.function as usize - 1];
                        checks += target
                            .parameters
                            .iter()
                            .take(usize::from(count))
                            .filter(|p| p.ty.is_some())
                            .count();
                    }
                }
            }
            #[cfg(not(baseline))]
            {
                let id = FunctionRef {
                    unit: facts.unit,
                    function: i as u32,
                };
                for call in w.guarded_calls(id) {
                    methods += usize::from(call.method.is_some());
                    checks += call.exact_arguments.count_ones();
                }
                let hints = w.speculative_hints();
                if f.return_type.is_none()
                    && f.parameters.iter().all(|p| p.ty.is_none())
                    && (hints.returns(id).is_some()
                        || (0..f.parameters.len()).any(|j| hints.parameter(id, j).is_some()))
                {
                    docs += 1;
                }
            }
        }
    }
    println!(
        "files={} skipped={} layouts={layouts} nonempty={nonempty} methods={methods} checks={checks} docs={docs} close_ms={:.2} total_ms={:.2}",
        w.units.len(),
        w.compile_failures.len(),
        elapsed.as_secs_f64() * 1000.,
        start.elapsed().as_secs_f64() * 1000.
    );
}
