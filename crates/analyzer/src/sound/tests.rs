//! End-to-end tests of `discover_initial` and `close_and_analyze` on real
//! directories, with a stand-in for the compiler.
//!
//! A test file is a list of statements, one per line, that the stand-in
//! turns into the instructions the real compiler emits for them:
//!
//! ```text
//! require /lib/a.php        require __DIR__ . '/lib/a.php';
//! include-computed          include $file;
//! eval                      eval($code);
//! class App\A extends B     class A extends B {}   (in namespace App)
//! function helper           function helper() {}
//! broken                    a syntax error
//! ```

mod guarded;

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use phera_bytecode::facts::{
    Assumptions, BuildMode, ClassFlags, ClassRef, DeclUniqueness, DynamicKind, FunctionRef, UnitRef,
};
use phera_bytecode::{
    ClassId, CompiledUnit, ConstId, FunctionId, IncludeKind, Instruction, Reg, SymbolId,
};

use super::test_support::{class, function, method, named, symbol, text, unit_of};
use super::{
    AnalyzedWorld, BuildConfig, CompileFailure, audit_report_json, audit_report_text,
    close_and_analyze, discover_initial, strict_violations,
};

fn compile(path: &Path, bytes: &[u8]) -> Result<CompiledUnit, String> {
    let directory = path.parent().unwrap().to_string_lossy().into_owned();
    let source = std::str::from_utf8(bytes).unwrap();
    let mut unit = unit_of(Vec::new());
    unit.file = path.to_string_lossy().into_owned();
    let mut code = Vec::new();
    let mut lines = Vec::new();
    for (number, line) in source.lines().enumerate() {
        let line = line.trim();
        let (statement, rest) = line.split_once(' ').unwrap_or((line, ""));
        let before = code.len();
        match statement {
            "" => {}
            "require" => {
                let constant = ConstId(unit.constants.len() as u32);
                unit.constants.push(text(&format!("{directory}{rest}")));
                code.push(Instruction::LoadConst {
                    dst: Reg(1),
                    constant,
                });
                code.push(Instruction::Include {
                    kind: IncludeKind::Require,
                    dst: Reg(2),
                    path: Reg(1),
                });
            }
            "include-computed" => code.push(Instruction::Include {
                kind: IncludeKind::Include,
                dst: Reg(2),
                path: Reg(0),
            }),
            "eval" => code.push(Instruction::Eval {
                dst: Reg(2),
                source: Reg(0),
            }),
            "class-alias" => {
                let sym = SymbolId(unit.symbols.len() as u32);
                unit.symbols.push(symbol("class_alias", None));
                code.push(Instruction::InitCall { function: sym });
                code.push(Instruction::Call {
                    dst: Reg(2),
                    result: phera_bytecode::CallResult::Discarded,
                });
            }
            "class" => {
                let (name, parent) = match rest.split_once(" extends ") {
                    Some((name, parent)) => {
                        unit.symbols.push(symbol(parent, None));
                        (name, Some(SymbolId(unit.symbols.len() as u32 - 1)))
                    }
                    None => (rest, None),
                };
                unit.classes.push(class(name, parent));
            }
            "function" => {
                unit.hoisted.push(FunctionId(unit.functions.len() as u32));
                unit.functions.push(named(rest, function(Vec::new())));
            }
            "broken" => return Err("syntax error, unexpected end of file".to_owned()),
            other => panic!("the stand-in compiler does not know `{other}`"),
        }
        lines.resize(code.len(), number as u32 + 1);
        debug_assert!(code.len() >= before);
    }
    code.push(Instruction::ReturnNull);
    lines.push(0);
    unit.main.instructions = code.into();
    unit.main.lines = lines;
    Ok(unit)
}

/// Not a real digest: the length and the first bytes are enough to tell
/// the test files apart.
fn hash(bytes: &[u8]) -> [u8; 16] {
    let mut digest = [0; 16];
    digest[0] = bytes.len() as u8;
    for (slot, byte) in digest[1..].iter_mut().zip(bytes) {
        *slot = *byte;
    }
    digest
}

fn write(root: &Path, name: &str, contents: &str) {
    let file = root.join(name);
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    std::fs::write(file, contents).unwrap();
}

fn project(files: &[(&str, &str)]) -> (tempfile::TempDir, PathBuf) {
    let directory = tempfile::tempdir().unwrap();
    let root = directory.path().canonicalize().unwrap();
    for (name, contents) in files {
        write(&root, name, contents);
    }
    (directory, root)
}

fn config(root: &Path, mode: BuildMode) -> BuildConfig {
    BuildConfig {
        project_root: root.to_path_buf(),
        mode,
        entries: Vec::new(),
        include_globs: Vec::new(),
        exclude_globs: Vec::new(),
        include_dev: false,
        allow: Vec::new(),
        native_functions: BTreeSet::new(),
        native_classes: BTreeSet::from(["countable".to_owned()]),
        native_supertypes: std::collections::BTreeMap::new(),
    }
}

fn analyze(config: &BuildConfig) -> Result<AnalyzedWorld, String> {
    let world = discover_initial(config)?;
    close_and_analyze(config, world, compile, hash)
}

fn unit_paths(analyzed: &AnalyzedWorld) -> Vec<&str> {
    analyzed
        .units
        .iter()
        .map(|unit| unit.file.relative_path.as_str())
        .collect()
}

#[test]
fn static_includes_are_followed_until_nothing_is_new() {
    let (_directory, root) = project(&[
        ("index.php", "require /lib/a.php\nrequire /lib/secret.php\n"),
        // a and b require each other; b also names a file that is not there.
        ("lib/a.php", "require /b.php\n"),
        (
            "lib/b.php",
            "require /a.php\nrequire /gone.php\nrequire /../outside.php\n",
        ),
        ("lib/secret.php", ""),
        ("lib/unreferenced.php", ""),
        ("outside.php", "include-computed\n"),
    ]);
    let config = BuildConfig {
        exclude_globs: vec!["lib/secret.php".into()],
        ..config(&root, BuildMode::Hybrid)
    };
    let analyzed = analyze(&config).unwrap();
    assert_eq!(
        unit_paths(&analyzed),
        ["index.php", "lib/a.php", "lib/b.php", "outside.php"]
    );
    // The world lists what was built, in the same order.
    let world_paths: Vec<&str> = analyzed
        .world
        .files
        .iter()
        .map(|file| file.relative_path.as_str())
        .collect();
    assert_eq!(world_paths, unit_paths(&analyzed));
    assert_eq!(
        &*analyzed.program_facts.units,
        [
            "index.php".into(),
            "lib/a.php".into(),
            "lib/b.php".into(),
            "outside.php".into()
        ]
    );

    let index = &analyzed.units[0];
    assert!(index.file.is_entry);
    assert_eq!(index.file.path, root.join("index.php"));
    let source = "require /lib/a.php\nrequire /lib/secret.php\n";
    assert_eq!(index.source_len, source.len() as u64);
    assert_eq!(index.source_hash, hash(source.as_bytes()));
    assert!(!analyzed.units[1].file.is_entry);

    // Every require names its file, found or not, so only the computed
    // include of outside.php is dynamic.
    let findings = &analyzed.program_facts.audit.findings;
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0].kind, DynamicKind::DynamicInclude);
    assert_eq!(
        findings[0].at,
        FunctionRef {
            unit: UnitRef(3),
            function: 0
        }
    );
    assert_eq!(findings[0].line, 1);
    assert!(analyzed.compile_failures.is_empty());
}

/// Stands in for `include 'name.php';`: a path with no directory.
fn compile_relative_include(path: &Path, bytes: &[u8]) -> Result<CompiledUnit, String> {
    let mut unit = compile(path, b"")?;
    if let Some(name) = std::str::from_utf8(bytes)
        .unwrap()
        .strip_prefix("relative ")
    {
        unit.constants = vec![text(name.trim())];
        unit.main.instructions = vec![
            Instruction::LoadConst {
                dst: Reg(1),
                constant: ConstId(0),
            },
            Instruction::Include {
                kind: IncludeKind::Include,
                dst: Reg(2),
                path: Reg(1),
            },
        ]
        .into();
        unit.main.lines = vec![1, 1];
    }
    Ok(unit)
}

#[test]
fn a_relative_include_takes_the_file_beside_it_and_the_one_from_the_root() {
    let (_directory, root) = project(&[
        ("index.php", "relative lib/tool.php\n"),
        ("lib/tool.php", "relative helper.php\n"),
        ("lib/helper.php", ""),
        ("helper.php", ""),
        ("lib/lib/tool.php", ""),
    ]);
    let config = config(&root, BuildMode::Hybrid);
    let world = discover_initial(&config).unwrap();
    let analyzed = close_and_analyze(&config, world, compile_relative_include, hash).unwrap();
    // Which helper.php runs depends on the request's working directory.
    assert_eq!(
        unit_paths(&analyzed),
        ["helper.php", "index.php", "lib/helper.php", "lib/tool.php"]
    );
    assert!(analyzed.program_facts.audit.findings.is_empty());
}

#[test]
fn a_file_that_does_not_compile_is_left_out_and_reported() {
    let (_directory, root) = project(&[
        ("index.php", "require /lib/bad.php\nrequire /lib/good.php\n"),
        ("lib/bad.php", "broken\n"),
        ("lib/good.php", "class Good\n"),
    ]);
    let analyzed = analyze(&config(&root, BuildMode::Hybrid)).unwrap();
    assert_eq!(unit_paths(&analyzed), ["index.php", "lib/good.php"]);
    assert_eq!(
        analyzed.compile_failures,
        [CompileFailure {
            relative_path: "lib/bad.php".into(),
            message: "syntax error, unexpected end of file".into(),
        }]
    );
    assert!(audit_report_text(&analyzed).contains("Not compiled: 1\n  lib/bad.php: syntax error"));
}

#[test]
fn an_entry_or_an_always_loaded_file_that_does_not_compile_is_an_error() {
    let (_directory, root) = project(&[("index.php", "broken\n")]);
    let error = analyze(&config(&root, BuildMode::Hybrid)).unwrap_err();
    assert_eq!(error, "index.php: syntax error, unexpected end of file");

    let (_directory, root) = project(&[
        ("index.php", ""),
        ("vendor/acme/boot.php", "broken\n"),
        (
            "vendor/composer/autoload_files.php",
            "<?php $vendorDir = dirname(__DIR__); return array('a' => $vendorDir . '/acme/boot.php');",
        ),
    ]);
    // The stand-in compiler is also handed Composer's own data file.
    let tolerant = |path: &Path, bytes: &[u8]| {
        if path.ends_with("autoload_files.php") {
            Ok(unit_of(Vec::new()))
        } else {
            compile(path, bytes)
        }
    };
    let config = config(&root, BuildMode::Hybrid);
    let world = discover_initial(&config).unwrap();
    let error = close_and_analyze(&config, world, tolerant, hash).unwrap_err();
    assert_eq!(
        error,
        "vendor/acme/boot.php: syntax error, unexpected end of file"
    );
}

/// index.php   class App\Base / class App\Leaf extends App\Base / function boot
/// lib/more.php   class App\Other extends Countable / class app\leaf (again)
fn two_files() -> (tempfile::TempDir, PathBuf) {
    project(&[
        (
            "index.php",
            "require /lib/more.php\nclass App\\Base\nclass App\\Leaf extends App\\Base\nfunction boot\n",
        ),
        (
            "lib/more.php",
            "class App\\Other extends Countable\nclass app\\leaf\nfunction App\\helper\n",
        ),
    ])
}

#[test]
fn units_classes_functions_and_facts_refer_to_each_other() {
    let (_directory, root) = two_files();
    let analyzed = analyze(&config(&root, BuildMode::Strict)).unwrap();
    let facts = &analyzed.program_facts;
    assert_eq!(facts.mode, BuildMode::Strict);
    assert_eq!(unit_paths(&analyzed), ["index.php", "lib/more.php"]);

    let class_names: Vec<&str> = facts.classes.iter().map(|class| &*class.name).collect();
    assert_eq!(
        class_names,
        ["app\\base", "app\\leaf", "app\\other", "countable"]
    );
    let function_names: Vec<&str> = facts.functions.iter().map(|(name, _, _)| &**name).collect();
    assert_eq!(function_names, ["app\\helper", "boot"]);
    assert_eq!(
        facts.functions[1],
        (
            "boot".into(),
            DeclUniqueness::Unique {
                unit: UnitRef(0),
                hoisted: true
            },
            FunctionRef {
                unit: UnitRef(0),
                function: 1
            }
        )
    );

    // One entry per named declaration: the class declared twice has two.
    assert_eq!(
        analyzed.classmap,
        [
            ("app\\base".to_owned(), 0, ClassId(0), ClassRef(0)),
            ("app\\leaf".to_owned(), 0, ClassId(1), ClassRef(1)),
            ("app\\leaf".to_owned(), 1, ClassId(1), ClassRef(1)),
            ("app\\other".to_owned(), 1, ClassId(0), ClassRef(2)),
        ]
    );
    assert_eq!(facts.classes[1].decl, DeclUniqueness::Duplicate);
    assert_eq!(facts.descendants_of(ClassRef(0)), [ClassRef(1)]);
    assert_eq!(facts.descendants_of(ClassRef(3)), [ClassRef(2)]);

    // Unit facts are aligned with the units and shaped like them.
    assert_eq!(analyzed.unit_facts.len(), 2);
    for (index, (unit, unit_facts)) in analyzed.units.iter().zip(&analyzed.unit_facts).enumerate() {
        assert_eq!(unit_facts.unit, UnitRef(index as u32));
        assert_eq!(unit_facts.functions.len(), 1 + unit.unit.functions.len());
        assert_eq!(unit_facts.classes.len(), unit.unit.classes.len());
    }
    assert_eq!(&*analyzed.unit_facts[1].classes, [ClassRef(2), ClassRef(1)]);

    // Strict and nothing dynamic: the program is sealed, so a concrete class
    // nothing extends is closed.
    let sealed = Assumptions::SEALED_NAMES.union(Assumptions::SEALED_HIERARCHY);
    assert_eq!(facts.audit.holds, sealed);
    assert!(strict_violations(BuildMode::Strict, &facts.audit, &[]).is_empty());
    assert!(
        facts.classes[2]
            .flags
            .contains(ClassFlags::EFFECTIVELY_FINAL)
    );
    assert!(
        !facts.classes[0]
            .flags
            .contains(ClassFlags::EFFECTIVELY_FINAL)
    );
}

#[test]
fn a_hybrid_build_of_the_same_files_assumes_nothing() {
    let (_directory, root) = two_files();
    let analyzed = analyze(&config(&root, BuildMode::Hybrid)).unwrap();
    let facts = &analyzed.program_facts;
    assert_eq!(facts.audit.holds, Assumptions::NONE);
    assert!(
        facts
            .classes
            .iter()
            .all(|class| !class.flags.contains(ClassFlags::EFFECTIVELY_FINAL))
    );
}

#[test]
fn the_same_input_gives_the_same_reports() {
    let (_directory, root) = project(&[
        ("public/index.php", "require /../src/run.php\neval\n"),
        (
            "src/run.php",
            "include-computed\nclass-alias\nclass Runner\n",
        ),
        ("bootstrap/app.php", ""),
        ("artisan", "eval\n"),
    ]);
    let config = BuildConfig {
        allow: vec![DynamicKind::Eval],
        ..config(&root, BuildMode::Strict)
    };
    let analyzed = analyze(&config).unwrap();
    let report = audit_report_text(&analyzed);
    assert_eq!(
        report,
        "Closed-world audit: strict build of 4 files (laravel)\n\
         \x20 classes 1, functions 0\n\
         \x20 holds: nothing (code outside the build can be loaded at run time)\n\
         \n\
         Dynamic features: 4\n\
         \x20 eval                     2  names\n\
         \x20 dynamic_include          1  names\n\
         \x20 class_alias              1  names\n\
         \n\
         Findings\n\
         \x20 artisan:1  eval [names]  {main}: eval()\n\
         \x20 public/index.php:2  eval [names]  {main}: eval()\n\
         \x20 src/run.php:1  dynamic_include [names]  {main}: include of a path not known at build time\n\
         \x20 src/run.php:2  class_alias [names]  {main}: class_alias()\n"
    );
    // The allowed eval is accepted; dynamic_include is sealed by the strict
    // loader; class_alias is still refused unless allowed.
    let refused = strict_violations(
        BuildMode::Strict,
        &analyzed.program_facts.audit,
        &config.allow,
    );
    assert_eq!(refused.len(), 1);
    assert_eq!(refused[0].kind, DynamicKind::ClassAlias);

    let json: serde_json::Value = serde_json::from_str(&audit_report_json(&analyzed)).unwrap();
    assert_eq!(json["mode"], "strict");
    assert_eq!(json["framework"], "laravel");
    assert_eq!(json["files"], 4);
    assert_eq!(json["holds"]["sealed_names"], false);
    assert_eq!(json["summary"]["eval"], 2);
    assert_eq!(json["findings"][2]["file"], "src/run.php");
    assert_eq!(json["findings"][2]["kind"], "dynamic_include");
    assert_eq!(json["findings"][2]["radius"], "names");
    assert_eq!(json["findings"][2]["function"], "{main}");
    assert_eq!(json["findings"][2]["line"], 1);

    let again = analyze(&config).unwrap();
    assert_eq!(audit_report_text(&again), report);
    assert_eq!(audit_report_json(&again), audit_report_json(&analyzed));
    assert_eq!(again.program_facts, analyzed.program_facts);
    assert_eq!(again.unit_facts, analyzed.unit_facts);
    assert_eq!(again.classmap, analyzed.classmap);
}

#[test]
fn guarded_methods_slots_and_leaf_facts_follow_the_seal() {
    use phera_bytecode::{Instruction as I, facts::*, *};
    let (_dir, root) = project(&[("index.php", "")]);
    let mut unit = unit_of(vec![I::Eval {
        dst: Reg(1),
        source: Reg(2),
    }]);
    unit.names = ["value", "Base", "get", "Child", "x"]
        .map(String::from)
        .into();
    unit.symbols.push(symbol("Base", None));
    unit.symbols.push(symbol("Child", None));
    let mut base = class("Base", None);
    base.methods.push(method(2, 0));
    base.properties.push(PropertyDeclaration {
        metadata: Default::default(),
        name: NameId(0),
        ty: Some(TypeId(0)),
        default: Some(Initializer::Literal(ConstId(0))),
        visibility: Visibility::Public,
        set_visibility: None,
        is_final: false,
        promoted: false,
        is_static: false,
        is_readonly: false,
        hooks: None,
    });
    let mut child = class("Child", Some(SymbolId(0)));
    child.is_final = true;
    child.methods.push(method(2, 1));
    unit.classes = vec![base, child];
    unit.constants.push(Constant::Int(0));
    unit.hoisted_classes = vec![ClassId(0), ClassId(1)];
    unit.types.push(Type {
        mask: TypeMask::INT,
        classes: vec![],
        intersection: false,
        display: "int".into(),
    });
    for nullable in [false, true] {
        unit.types.push(Type {
            mask: if nullable {
                TypeMask::NULL
            } else {
                TypeMask::default()
            },
            classes: vec![NameId(1)],
            intersection: false,
            display: "Base".into(),
        });
    }
    unit.functions.push(function(vec![
        I::LoadInt {
            dst: Reg(1),
            value: 1,
        },
        I::Return { src: Reg(1) },
    ]));
    let mut getter = function(vec![
        I::FetchProp {
            dst: Reg(1),
            object: Reg(0),
            path: PathId(0),
            mode: FetchMode::Read,
            is_this: true,
        },
        I::Return { src: Reg(1) },
    ]);
    getter.paths.push(phera_bytecode::Path {
        base: PathBase::This { scratch: Reg(0) },
        steps: vec![Step::Property(NameId(0))],
    });
    unit.functions.push(getter);
    for ty in [1, 2] {
        let mut caller = function(vec![
            I::InitMethodCall {
                receiver: Reg(0),
                method: NameId(2),
            },
            I::Call {
                dst: Reg(1),
                result: CallResult::Used,
            },
            I::Return { src: Reg(1) },
        ]);
        caller.locals.push(NameId(4));
        caller.parameters.push(Parameter {
            name: NameId(4),
            ty: Some(TypeId(ty)),
            by_reference: false,
            variadic: false,
            has_default: false,
            line: 1,
            default_display: None,
        });
        unit.functions.push(caller);
    }
    unit.functions.push(function(vec![
        I::InstanceOfBranch {
            src: Reg(0),
            class: SymbolId(1),
            target: Target(2),
        },
        I::Return { src: Reg(0) },
        I::ReturnNull,
    ]));
    unit.functions.push(function(vec![
        I::New { class: SymbolId(0) },
        I::Call {
            dst: Reg(0),
            result: CallResult::Used,
        },
        I::Return { src: Reg(0) },
    ]));
    let mut cfg = config(&root, BuildMode::Strict);
    let build = |cfg: &BuildConfig| {
        close_and_analyze(
            cfg,
            discover_initial(cfg).unwrap(),
            |_, _| Ok(unit.clone()),
            hash,
        )
        .unwrap()
    };
    let world = build(&cfg);
    let facts = &world.unit_facts[0].functions;
    let needs = Assumptions::SEALED_NAMES.union(Assumptions::SEALED_HIERARCHY);
    assert_eq!(facts[2].props[0].slot, 0);
    assert_eq!(facts[2].props[0].needs, needs);
    assert_eq!(facts[2].flags.type_needs(), needs);
    assert_eq!(facts[2].returns, SoundType::INT);
    assert!(facts[2].flags.contains(FunctionFlags::INLINE_LEAF));
    assert_eq!(
        facts[3].block_types[0].2,
        SoundType::within_class(ClassRef(0))
    );
    assert_eq!(facts[3].calls.len(), 2);
    assert!(
        facts[3]
            .calls
            .iter()
            .all(|c| c.flags.contains(CallFlags::BIMORPHIC) && c.needs == needs)
    );
    assert!(facts[4].calls.is_empty());
    assert_eq!(
        facts[5].returns,
        SoundType::exact_class(ClassRef(1)).union(SoundType::NULL)
    );
    assert_eq!(facts[6].returns, SoundType::exact_class(ClassRef(0)));
    cfg.allow.push(DynamicKind::Eval);
    let open = build(&cfg);
    assert_eq!(open.program_facts.audit.holds, Assumptions::NONE);
    assert!(open.unit_facts[0].functions[2].props.is_empty());
    assert!(open.unit_facts[0].functions[3].calls.is_empty());
    assert!(open.unit_facts[0].functions[6].returns.is_unknown());
    assert!(open.guarded_method(ClassRef(0), "get").is_none());
    let derived = open.guarded_layout(ClassRef(1)).unwrap();
    assert_eq!(derived.exact_class, ClassRef(1));
    assert_eq!(derived.slots, world.program_facts.classes[1].slots.as_ref());
    assert_eq!(open.slot_type(ClassRef(1), 0).unwrap().mask, SoundMask::INT);
    assert!(open.class_candidates(ClassRef(1)).unwrap().declared_final);
    assert_eq!(
        open.guarded_method(ClassRef(1), "GET").unwrap().guard,
        super::MethodGuard::Exact(ClassRef(1))
    );
    assert!(open.sealed_method(ClassRef(1), "get").is_none());
}

#[test]
fn forward_join_overflow_and_builtin_results() {
    use phera_bytecode::{Instruction as I, facts::*, *};
    let (_dir, root) = project(&[("index.php", "")]);
    let cfg = config(&root, BuildMode::Hybrid);
    let mut u = unit_of(vec![]);
    let r = Reg(1);
    u.functions.push(function(vec![
        I::JumpIf {
            condition: Reg(0),
            target: Target(3),
        },
        I::LoadInt { dst: r, value: 3 },
        I::Jump { target: Target(4) },
        I::LoadNull { dst: r },
        I::Return { src: r },
    ]));
    u.functions.push(function(vec![
        I::LoadInt { dst: r, value: 3 },
        I::BinaryInt {
            op: BinaryOp::Add,
            dst: r,
            lhs: r,
            rhs: 1,
        },
        I::Return { src: r },
    ]));
    for op in [
        BuiltinUnary::Strlen,
        BuiltinUnary::Count,
        BuiltinUnary::TypeCheck(TypeMask::STRING),
    ] {
        u.functions.push(function(vec![
            I::BuiltinUnary {
                op,
                dst: r,
                src: Reg(0),
            },
            I::Return { src: r },
        ]));
    }
    let world = close_and_analyze(
        &cfg,
        discover_initial(&cfg).unwrap(),
        |_, _| Ok(u.clone()),
        hash,
    )
    .unwrap();
    let facts = &world.unit_facts[0].functions;
    assert_eq!(facts[1].returns, SoundType::INT.union(SoundType::NULL));
    assert_eq!(facts[2].returns, SoundType::INT.union(SoundType::FLOAT));
    assert_eq!(facts[3].returns, SoundType::INT);
    assert_eq!(facts[4].returns, SoundType::INT);
    assert_eq!(facts[5].returns, SoundType::BOOL);
}

#[test]
fn native_return_worklist_propagates_through_forwarders_and_stops_at_cycles() {
    use phera_bytecode::{CallResult, Instruction as I, facts::SoundType};
    let (_dir, root) = project(&[("index.php", "")]);
    let mut unit = unit_of(vec![I::ReturnNull]);
    let forward = |target| {
        function(vec![
            I::CallDirect {
                function: FunctionId(target),
                args: Reg(0),
                count: 0,
                dst: Reg(0),
                result: CallResult::Used,
                by_copy: true,
            },
            I::Return { src: Reg(0) },
        ])
    };
    unit.functions = vec![
        forward(1),
        forward(2),
        function(vec![
            I::LoadInt {
                dst: Reg(0),
                value: 7,
            },
            I::Return { src: Reg(0) },
        ]),
        forward(4),
        forward(3),
    ];
    let cfg = config(&root, BuildMode::Strict);
    let mut world = close_and_analyze(
        &cfg,
        discover_initial(&cfg).unwrap(),
        |_, _| Ok(unit.clone()),
        hash,
    )
    .unwrap();
    assert_eq!(super::native::refine_returns(&mut world), 2);
    let facts = &world.unit_facts[0].functions;
    assert_eq!(facts[1].returns, SoundType::INT);
    assert_eq!(facts[1].calls[0].result, SoundType::INT);
    assert!(facts[4].returns.is_unknown() && facts[5].returns.is_unknown());
    assert_eq!(super::native::refine_returns(&mut world), 0);
}
