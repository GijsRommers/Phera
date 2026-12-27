//! Closed-world discovery, whole-program audit, and native or bytecode AOT builds.

pub(crate) mod profile;

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};
use std::sync::Arc;
use std::time::Instant;

use phera_analyzer::sound::{
    self, AnalyzedWorld, BuildConfig, DiscoveredFile, DiscoveredWorld, audit_report_json,
    audit_report_text, close_and_analyze, discover_initial, strict_violations,
};
use phera_aot::{
    AotImage, FileFlags, ImageClassEntry, ImageFileEntry, ImageInput, ImageManifest, ImageTarget,
    blake2b_128, encode_image, write_encoded_image,
};
use phera_bytecode::facts::{BuildMode, DynamicKind, SoundMask};
use phera_native_gen::aot2::Native;
use phera_native_gen::aot2::emit::{Build, emit};
use phera_native_gen::{
    CrateEmitConfig, HotEntry, HotFilter, NativeBodies, NativeLto, SOURCES_LINK, emit_crate,
    hot_document, hot_entries,
};
use phera_vm::aot2::{Kernel, kernel_functions};

use profile::{Compiler, Process, Recording, Training};

pub(crate) const HELP: &str = "\
Usage:
  phera build [OPTIONS] [PATH]            compile a project into a native AOT executable

Options:
  -o, --output FILE                       executable or image path (relative to project root)
                                          defaults: var/phera/app (app.exe on Windows),
                                          var/phera/app.phb with --bytecode
  --bytecode                              write a .phb image without generating or linking Rust
  --native-out DIR                        output directory for generated Rust crate (default: var/phera/native)
  --emit-rust-only                        emit the Rust crate without linking an executable
                                          (use --native-out to set the crate directory)
  --hot FILE                              JSON filter limiting native compilation to listed (source_hash, ordinal) functions
  --native-lto thin|fat|off               release LTO mode for the generated binary (also accepted
                                          as --lto; default: thin with a compiler profile, which
                                          needs about 3 GB of memory instead of 6, else fat)
  --emit-guarded                          also compile each function for the guarded loop (live
                                          objects with destructors); by default that loop interprets
  --native-bodies auto|all|callers|direct|whole
                                          which functions get native code (default: auto): every
                                          eligible function, those with a direct form and those
                                          calling one, only those with a direct form, or only the
                                          whole-program bodies below; auto keeps all while the
                                          compiled functions are small (8192 bytecode
                                          instructions), then direct forms, and in a large program
                                          (262144) only the whole-program bodies
  --aot2-budget BYTES                     machine code the compact whole-program bodies of the
                                          hottest functions may take together (default: 57344, or
                                          262144 with --hot; 0 compiles none)
  --aot2-all                              also compile the functions whose whole-program bodies are
                                          expected to be slower than what they replace
  --train ROUTE                           build for how the application runs: request this route of
                                          the project, record which functions are hot, build an
                                          instrumented executable, request it again and build with
                                          that profile (repeatable; `404:/missing` for a route that
                                          must answer 404). THE ROUTES REALLY RUN, 100 times each,
                                          with your environment: use a test database, and no route
                                          that sends mail or charges money. An unexpected status
                                          stops the build. Takes about twice as long
  --train-script FILE                     the same for a PHP script, which runs once for each of the
                                          two profiles (repeatable); with --train the server is at
                                          the address in PHERA_TRAIN_URL, for requests that need a
                                          login or a body
  --no-profile                            do not use the runtime profile that ships with Phera
  --write-runtime-profile DIR             only train, and write what the training says about the
                                          runtime as the runtime profile of this Phera version
  --pgo-generate DIR                      instrument the native executable for LLVM PGO; running it
                                          writes .profraw files into DIR
  --pgo-use FILE                          compile the native executable with LLVM PGO profile data
                                          (a .profdata merged from a --pgo-generate build of the same
                                          project and Phera version)
  --mode hybrid|strict                    build mode (default: hybrid)
  --entry PATH                            entrypoint PHP script (repeatable)
  --include GLOB                          extra PHP files/globs to include (repeatable)
  --exclude GLOB                          paths/globs to exclude (repeatable)
  --target web|cli|both                   runtime inventory (default: web, or cli for a native single
                                          file); native builds with both lower web units to Rust
  --no-dev                                exclude Composer autoload-dev and dev packages
  --allow KIND                            allow a dynamic feature in strict mode (repeatable:
                                          eval, dynamic_include, dynamic_new, dynamic_static_call,
                                          dynamic_method_call, class_alias, extract, compact,
                                          unserialize, reflection, variable_variable)
  --audit[=text|json]                     print the closed-world dynamic-feature audit report
  --audit-only                            run discovery & audit without producing build artifacts
  --verify                                validate every unit in the bytecode image before output
  -h, --help                              show this help";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum BuildTarget {
    Web,
    Cli,
    Both,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum AuditFormat {
    Text,
    Json,
}

#[derive(Debug, Clone)]
pub(crate) struct BuildOptions {
    pub path: PathBuf,
    pub output: Option<PathBuf>,
    pub mode: Option<BuildMode>,
    pub entries: Vec<PathBuf>,
    pub include: Vec<String>,
    pub exclude: Vec<String>,
    pub target: BuildTarget,
    pub target_explicit: bool,
    pub no_dev: bool,
    pub allow: Vec<DynamicKind>,
    pub audit: Option<AuditFormat>,
    pub audit_only: bool,
    pub verify: bool,
    pub bytecode: bool,
    pub native_out: Option<PathBuf>,
    pub emit_rust_only: bool,
    pub emit_guarded: bool,
    pub native_bodies: Option<NativeBodies>,
    /// For the AOT 2.0 bodies, in bytes.
    pub aot2_budget: Option<u32>,
    /// Not only the bodies that are expected to gain something.
    pub aot2_all: bool,
    pub hot_filter: Option<PathBuf>,
    pub native_lto: Option<NativeLto>,
    pub pgo: Option<Pgo>,
    pub train: Vec<Training>,
    pub no_profile: bool,
    pub write_runtime_profile: Option<PathBuf>,
}

/// LLVM profile-guided optimization of the generated crate's build.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Pgo {
    /// `-Cprofile-generate=DIR`: an instrumented executable.
    Generate(PathBuf),
    /// `-Cprofile-use=FILE`: optimized with merged profile data.
    Use(PathBuf),
}

impl Pgo {
    /// The rustc flags for the generated crate's build, with an absolute
    /// path (cargo runs rustc from each package's directory).
    fn rustc_flags(&self) -> Result<String, String> {
        let absolute = |path: &Path| -> Result<PathBuf, String> {
            if path.is_absolute() {
                Ok(path.to_path_buf())
            } else {
                std::env::current_dir()
                    .map(|dir| dir.join(path))
                    .map_err(|error| format!("cannot resolve `{}`: {error}", path.display()))
            }
        };
        let (flag, path) = match self {
            Self::Generate(dir) => {
                let dir = absolute(dir)?;
                std::fs::create_dir_all(&dir).map_err(|error| {
                    format!("cannot create PGO directory `{}`: {error}", dir.display())
                })?;
                ("-Cprofile-generate=", dir)
            }
            Self::Use(file) => {
                let file = absolute(file)?;
                if !file.is_file() {
                    return Err(format!(
                        "PGO profile `{}` does not exist (merge .profraw files with `llvm-profdata merge -o FILE DIR`)",
                        file.display()
                    ));
                }
                ("-Cprofile-use=", file)
            }
        };
        let path = path
            .to_str()
            .ok_or_else(|| format!("PGO path `{}` is not valid UTF-8", path.display()))?;
        // Cargo takes the flags as one text, with this between them.
        if path.contains('\x1f') {
            return Err(format!("PGO path `{path}` contains a control character"));
        }
        Ok(match self {
            Self::Generate(_) => format!("{flag}{path}"),
            Self::Use(_) => format!("{flag}{path}\x1f{QUIET_PROFILE}"),
        })
    }
}

impl BuildOptions {
    pub(crate) fn parse(mut arguments: impl Iterator<Item = String>) -> Result<Self, String> {
        let mut options = Self {
            path: PathBuf::from("."),
            output: None,
            mode: None,
            entries: Vec::new(),
            include: Vec::new(),
            exclude: Vec::new(),
            target: BuildTarget::Web,
            target_explicit: false,
            no_dev: false,
            allow: Vec::new(),
            audit: None,
            audit_only: false,
            verify: false,
            bytecode: false,
            native_out: None,
            emit_rust_only: false,
            emit_guarded: false,
            native_bodies: None,
            aot2_budget: None,
            aot2_all: false,
            hot_filter: None,
            native_lto: None,
            pgo: None,
            train: Vec::new(),
            no_profile: false,
            write_runtime_profile: None,
        };
        let mut path_given = false;
        while let Some(arg) = arguments.next() {
            match arg.as_str() {
                "-o" | "--output" => {
                    let value = arguments.next().ok_or("--output needs a file path.")?;
                    options.output = Some(PathBuf::from(value));
                }
                "--bytecode" => options.bytecode = true,
                "--native-out" => {
                    let value = arguments
                        .next()
                        .ok_or("--native-out needs a directory path.")?;
                    options.native_out = Some(PathBuf::from(value));
                }
                "--emit-rust-only" => options.emit_rust_only = true,
                "--emit-guarded" => options.emit_guarded = true,
                "--native-bodies" => {
                    let value = arguments.next().ok_or(
                        "--native-bodies needs `auto`, `all`, `callers`, `direct`, or `whole`.",
                    )?;
                    options.native_bodies = Some(NativeBodies::parse(&value).ok_or_else(|| {
                        format!(
                            "Unknown --native-bodies `{value}`. Expected `auto`, `all`, `callers`, `direct`, or `whole`."
                        )
                    })?);
                }
                "--aot2-budget" => {
                    let value = arguments
                        .next()
                        .ok_or("--aot2-budget needs a number of bytes.")?;
                    options.aot2_budget = Some(value.parse().map_err(|_| {
                        format!("Invalid --aot2-budget `{value}`. Expected a number of bytes.")
                    })?);
                }
                "--aot2-all" => options.aot2_all = true,
                "--hot" => {
                    let value = arguments.next().ok_or("--hot needs a JSON file path.")?;
                    options.hot_filter = Some(PathBuf::from(value));
                }
                "--pgo-generate" | "--pgo-use" => {
                    let value = arguments
                        .next()
                        .ok_or_else(|| format!("{arg} needs a path."))?;
                    if options.pgo.is_some() {
                        return Err(
                            "--pgo-generate and --pgo-use can be given once, not both.".into()
                        );
                    }
                    options.pgo = Some(if arg == "--pgo-use" {
                        Pgo::Use(PathBuf::from(value))
                    } else {
                        Pgo::Generate(PathBuf::from(value))
                    });
                }
                "--train" => {
                    let value = arguments.next().ok_or("--train needs a route.")?;
                    options.train.push(Training::route(&value)?);
                }
                "--train-script" => {
                    let value = arguments
                        .next()
                        .ok_or("--train-script needs a PHP file path.")?;
                    options.train.push(Training::Script(PathBuf::from(value)));
                }
                "--no-profile" => options.no_profile = true,
                "--write-runtime-profile" => {
                    let value = arguments
                        .next()
                        .ok_or("--write-runtime-profile needs a directory path.")?;
                    options.write_runtime_profile = Some(PathBuf::from(value));
                }
                "--native-lto" | "--lto" => {
                    let value = arguments
                        .next()
                        .ok_or("--native-lto needs `thin`, `fat`, or `off`.")?;
                    options.native_lto = Some(match value.as_str() {
                        "thin" => NativeLto::Thin,
                        "fat" => NativeLto::Fat,
                        "off" => NativeLto::Off,
                        _ => {
                            return Err(format!(
                                "Unknown --native-lto `{value}`. Expected `thin`, `fat`, or `off`."
                            ));
                        }
                    });
                }
                "--mode" => {
                    let value = arguments
                        .next()
                        .ok_or("--mode needs `hybrid` or `strict`.")?;
                    options.mode = Some(parse_mode(&value)?);
                }
                "--entry" => {
                    let value = arguments.next().ok_or("--entry needs a PHP path.")?;
                    options.entries.push(PathBuf::from(value));
                }
                "--include" => {
                    let value = arguments.next().ok_or("--include needs a glob pattern.")?;
                    options.include.push(value);
                }
                "--exclude" => {
                    let value = arguments.next().ok_or("--exclude needs a glob pattern.")?;
                    options.exclude.push(value);
                }
                "--target" => {
                    let value = arguments
                        .next()
                        .ok_or("--target needs `web`, `cli`, or `both`.")?;
                    options.target = match value.as_str() {
                        "web" => BuildTarget::Web,
                        "cli" => BuildTarget::Cli,
                        "both" => BuildTarget::Both,
                        _ => {
                            return Err(format!(
                                "Unknown --target `{value}`. Expected `web`, `cli`, or `both`."
                            ));
                        }
                    };
                    options.target_explicit = true;
                }
                "--no-dev" => options.no_dev = true,
                "--allow" => {
                    let value = arguments.next().ok_or("--allow needs a feature name.")?;
                    for part in value.split(',') {
                        let trimmed = part.trim();
                        if trimmed.is_empty() {
                            continue;
                        }
                        let kind = DynamicKind::parse_allow(trimmed).ok_or_else(|| {
                            format!("Unknown --allow dynamic feature `{trimmed}`.")
                        })?;
                        if !options.allow.contains(&kind) {
                            options.allow.push(kind);
                        }
                    }
                }
                "--audit" => options.audit = Some(AuditFormat::Text),
                "--audit=text" => options.audit = Some(AuditFormat::Text),
                "--audit=json" => options.audit = Some(AuditFormat::Json),
                "--audit-only" => {
                    options.audit_only = true;
                    if options.audit.is_none() {
                        options.audit = Some(AuditFormat::Text);
                    }
                }
                "--verify" => options.verify = true,
                other if other.starts_with("--audit=") => {
                    return Err(format!(
                        "Unknown --audit format `{}`. Expected `text` or `json`.",
                        &other["--audit=".len()..]
                    ));
                }
                other if other.starts_with('-') => {
                    return Err(format!("Unknown build option: {other}"));
                }
                other => {
                    if path_given {
                        return Err("phera build takes at most one project path.".into());
                    }
                    path_given = true;
                    options.path = PathBuf::from(other);
                }
            }
        }
        if options.bytecode {
            for (given, option) in [
                (options.native_out.is_some(), "--native-out"),
                (options.emit_rust_only, "--emit-rust-only"),
                (options.emit_guarded, "--emit-guarded"),
                (options.native_bodies.is_some(), "--native-bodies"),
                (options.aot2_budget.is_some(), "--aot2-budget"),
                (options.aot2_all, "--aot2-all"),
                (options.hot_filter.is_some(), "--hot"),
                (options.native_lto.is_some(), "--lto/--native-lto"),
                (options.pgo.is_some(), "--pgo-generate/--pgo-use"),
                (!options.train.is_empty(), "--train/--train-script"),
                (options.no_profile, "--no-profile"),
                (
                    options.write_runtime_profile.is_some(),
                    "--write-runtime-profile",
                ),
            ] {
                if given {
                    return Err(format!("{option} cannot be used with --bytecode."));
                }
            }
        }
        if !options.train.is_empty() {
            if options.pgo.is_some() {
                return Err("--train cannot be used with --pgo-generate or --pgo-use.".into());
            }
            if options.emit_rust_only {
                return Err("--train cannot be used with --emit-rust-only.".into());
            }
        } else if options.write_runtime_profile.is_some() {
            return Err("--write-runtime-profile needs --train or --train-script.".into());
        }
        if options.emit_rust_only && options.output.is_some() {
            return Err("--output cannot be used with --emit-rust-only. Use --native-out to set the generated crate directory.".into());
        }
        Ok(options)
    }
}

pub(crate) fn run(options: BuildOptions) -> ExitCode {
    match execute(options) {
        Ok(code) => code,
        Err(message) => {
            eprintln!("phera build: {message}");
            ExitCode::FAILURE
        }
    }
}

fn execute(options: BuildOptions) -> Result<ExitCode, String> {
    let started = Instant::now();
    let canonical_input = options
        .path
        .canonicalize()
        .map_err(|error| format!("cannot open `{}`: {error}", options.path.display()))?;
    let single_file = canonical_input.is_file().then_some(canonical_input.clone());
    let project_root = match &single_file {
        Some(file) => file
            .parent()
            .unwrap_or_else(|| Path::new("."))
            .to_path_buf(),
        None => canonical_input,
    };
    let toml_cfg = read_build_toml(&project_root)?;

    let mode = options.mode.or(toml_cfg.mode).unwrap_or(BuildMode::Hybrid);
    let output_path = options.output.or(toml_cfg.output).unwrap_or_else(|| {
        if options.bytecode {
            PathBuf::from("var/phera/app.phb")
        } else {
            Path::new("var/phera").join(format!("app{}", std::env::consts::EXE_SUFFIX))
        }
    });
    let output_path = project_root.join(output_path);

    let effective_target = if !options.target_explicit && !options.bytecode && single_file.is_some()
    {
        BuildTarget::Cli
    } else {
        options.target
    };

    let mut entries = if options.entries.is_empty() {
        toml_cfg.entries
    } else {
        options.entries
    };
    entries.sort();
    entries.dedup();

    let mut include_globs = toml_cfg.include;
    include_globs.extend(options.include);
    include_globs.sort();
    include_globs.dedup();

    let mut exclude_globs = toml_cfg.exclude;
    exclude_globs.extend(options.exclude);
    exclude_globs.sort();
    exclude_globs.dedup();

    let mut allow = toml_cfg.allow;
    for kind in options.allow {
        if !allow.contains(&kind) {
            allow.push(kind);
        }
    }

    let primary_target = match effective_target {
        BuildTarget::Web | BuildTarget::Both => ImageTarget::Web,
        BuildTarget::Cli => ImageTarget::Cli,
    };
    let inventory = phera_runtime::image::native_inventory(primary_target);

    let build_config = BuildConfig {
        project_root: project_root.clone(),
        mode,
        entries: entries.clone(),
        include_globs: include_globs.clone(),
        exclude_globs: exclude_globs.clone(),
        include_dev: !options.no_dev,
        allow: allow.clone(),
        native_functions: inventory.functions,
        native_classes: inventory.classes,
        native_supertypes: inventory.supertypes,
    };

    let initial = if let Some(entry_file) = &single_file {
        discover_single_file(&project_root, entry_file, &entries)?
    } else {
        discover_initial(&build_config)?
    };
    let analyzed = close_and_analyze(
        &build_config,
        initial.clone(),
        |path, bytes| {
            let file_str = path.to_string_lossy();
            phera_runtime::image::compile_bytes_for_target(bytes, &file_str, primary_target)
                .map_err(|error| format!("{}: {}", path.display(), error.message))
        },
        blake2b_128,
    )?;

    let cli_analyzed = if effective_target == BuildTarget::Both {
        let cli_inventory = phera_runtime::image::native_inventory(ImageTarget::Cli);
        let cli_config = BuildConfig {
            native_functions: cli_inventory.functions,
            native_classes: cli_inventory.classes,
            native_supertypes: cli_inventory.supertypes,
            ..build_config.clone()
        };
        Some(close_and_analyze(
            &cli_config,
            initial,
            |path, bytes| {
                let file_str = path.to_string_lossy();
                phera_runtime::image::compile_bytes_for_target(bytes, &file_str, ImageTarget::Cli)
                    .map_err(|error| format!("{}: {}", path.display(), error.message))
            },
            blake2b_128,
        )?)
    } else {
        None
    };

    if let Some(format) = options.audit {
        match format {
            AuditFormat::Text => print!("{}", audit_report_text(&analyzed)),
            AuditFormat::Json => println!("{}", audit_report_json(&analyzed)),
        }
    }

    let violations = strict_violations(mode, &analyzed.program_facts.audit, &allow);
    if !violations.is_empty() {
        eprintln!(
            "phera build: strict mode rejected {} dynamic feature finding(s):",
            violations.len()
        );
        for finding in &violations {
            let unit_path = analyzed
                .program_facts
                .units
                .get(finding.at.unit.0 as usize)
                .map(Box::as_ref)
                .unwrap_or("<unknown>");
            eprintln!(
                "  - [{}] {}:{}: {} (pass --allow {} to permit)",
                finding.kind.as_str(),
                unit_path,
                finding.line,
                finding.detail,
                finding.kind.as_str()
            );
        }
        return Ok(ExitCode::FAILURE);
    }
    if let Some(cli) = &cli_analyzed {
        let cli_violations = strict_violations(mode, &cli.program_facts.audit, &allow);
        if !cli_violations.is_empty() {
            eprintln!(
                "phera build: strict mode rejected {} CLI-target dynamic feature finding(s):",
                cli_violations.len()
            );
            for finding in &cli_violations {
                let unit_path = cli
                    .program_facts
                    .units
                    .get(finding.at.unit.0 as usize)
                    .map(Box::as_ref)
                    .unwrap_or("<unknown>");
                eprintln!(
                    "  - [{}] {}:{}: {} (pass --allow {} to permit)",
                    finding.kind.as_str(),
                    unit_path,
                    finding.line,
                    finding.detail,
                    finding.kind.as_str()
                );
            }
            return Ok(ExitCode::FAILURE);
        }
    }

    if options.audit_only {
        return Ok(ExitCode::SUCCESS);
    }

    let skipped_compile = analyzed.compile_failures.len();
    let input = assemble_image_input(
        &project_root,
        mode,
        effective_target,
        &allow,
        &include_globs,
        &exclude_globs,
        !options.no_dev,
        analyzed,
        cli_analyzed,
    )?;
    let bytes = encode_image(&input).map_err(|error| error.to_string())?;

    // Verify in-memory BEFORE atomically replacing any existing image on disk.
    if options.verify {
        let reopened = AotImage::from_bytes(bytes.clone().into(), Some(input.runtime_abi_hash))
            .map_err(|error| format!("verification failed: {error}"))?;
        reopened
            .verify_project_root(&project_root)
            .map_err(|error| format!("verification failed: {error}"))?;
        let verified_units = reopened
            .verify_all_units()
            .map_err(|error| format!("verification failed: {error}"))?;
        eprintln!("Verified {verified_units} units in the AOT image");
    }

    if !options.bytecode {
        let native_out = match &options.native_out {
            Some(dir) if dir.is_absolute() => dir.clone(),
            Some(dir) => std::env::current_dir()
                .unwrap_or_else(|_| project_root.clone())
                .join(dir),
            None => project_root.join("var/phera/native"),
        };
        // A script is named from where the build was started.
        let training: Vec<_> = options
            .train
            .iter()
            .map(|item| match item {
                Training::Script(path) => fs::canonicalize(path)
                    .map(Training::Script)
                    .map_err(|error| format!("cannot read `{}`: {error}", path.display())),
                route => Ok(route.clone()),
            })
            .collect::<Result<_, _>>()?;
        let hot = match &options.hot_filter {
            Some(path) => Some(
                fs::read_to_string(path)
                    .map_err(|error| format!("cannot read `{}`: {error}", path.display()))
                    .and_then(|text| hot_entries(&text))?,
            ),
            None if !options.train.is_empty() => {
                // Said before the routes run, not minutes later.
                if !Compiler::find().is_some_and(|compiler| compiler.can_train()) {
                    return Err(NO_TRAINING_TOOL.into());
                }
                eprintln!("Training 1/2: recording the hot functions");
                fs::create_dir_all(&native_out).map_err(|error| {
                    format!("cannot create `{}`: {error}", native_out.display())
                })?;
                Some(record_hot(&training, &project_root, &native_out)?)
            }
            None => None,
        };
        let mut hot_filter = match &hot {
            Some(entries) => HotFilter::Only(entries.iter().map(|entry| entry.at).collect()),
            None => HotFilter::All,
        };
        let workspace_root = find_phera_workspace_root()?;
        let mut emit_cfg = CrateEmitConfig::new(workspace_root.clone());
        emit_cfg.lto = options.native_lto.unwrap_or_default();
        emit_cfg.embedded_target = Some(primary_target);
        emit_cfg.emit_guarded = options.emit_guarded;
        if let Some(bodies) = options.native_bodies {
            emit_cfg.bodies = bodies;
        }
        let unit_arcs: Vec<_> = input
            .files
            .iter()
            .filter_map(|file| match primary_target {
                ImageTarget::Cli => file.unit_cli,
                ImageTarget::Web => file.unit_web,
            })
            .map(|id| &input.units[id as usize])
            .collect();
        let unit_refs: Vec<_> = unit_arcs.iter().map(|unit| unit.as_ref()).collect();
        // Keep the generated sources and their matching image together
        // through compilation when another build uses the same crate directory.
        let _crate_lock = lock_build_directory(&native_out, ".phera-generate.lock")?;
        let budget = options.aot2_budget.unwrap_or(if hot.is_some() {
            phera_native_gen::aot2::budget::PROFILED_BUDGET
        } else {
            phera_native_gen::aot2::budget::DEFAULT_BUDGET
        });
        // Tier 2 recurses on integers faster than compiled code, which would
        // only keep the function from it.
        let kernels: Vec<_> = unit_arcs
            .iter()
            .map(|unit| kernel_functions(unit))
            .collect();
        let recursive: BTreeSet<_> = unit_arcs
            .iter()
            .zip(&kernels)
            .filter_map(|(unit, found)| Some((unit.source_hash?, found)))
            .flat_map(|(hash, found)| {
                let recursive = found.iter().filter(|(_, kind)| *kind == Kernel::Recursion);
                recursive.map(move |(at, _)| (hash, 1 + *at as u32))
            })
            .collect();
        if !recursive.is_empty() {
            hot_filter = HotFilter::Except(Box::new(hot_filter), recursive);
        }
        // The program-wide tables number the units of one target.
        if budget != 0
            && effective_target != BuildTarget::Both
            && let Some(facts) = &input.program_facts
            && let Some(aot2) = emit(&Build {
                units: &unit_refs,
                facts,
                natives: aot2_natives(primary_target),
                builtins: &phera_runtime::image::native_inventory(primary_target).functions,
                hot: hot.as_deref(),
                budget,
                kernels: kernels
                    .iter()
                    .map(|found| found.iter().map(|&(at, _)| at).collect())
                    .collect(),
                everything: options.aot2_all,
            })
        {
            eprintln!(
                "Compiled {} functions into whole-program bodies ({} bytes charged with their helpers, {} functions unsuitable)",
                aot2.module.bodies.len(),
                aot2.module.selection.total(),
                aot2.module.skipped.len()
            );
            for name in &aot2.broken {
                eprintln!(
                    "warning: AOT2 left {name} to the interpreter: its generated code jumped to a label it is not inside (a bug in the generator)"
                );
            }
            if std::env::var_os("PHERA_AOT2_STATISTICS").is_some() {
                for (work, name, reason) in aot2.missing.iter().take(400) {
                    eprintln!("aot2: no body {work:>10} {name}: {reason}");
                }
            }
            hot_filter = HotFilter::Except(Box::new(hot_filter), aot2.compiled);
            emit_cfg.aot2 = Some(aot2.source);
        }
        let generated = emit_crate(
            &native_out,
            &emit_cfg,
            &unit_refs,
            phera_runtime::image::native_abi(),
            &hot_filter,
        )?;
        write_encoded_image(&native_out.join("src/app.phb"), &bytes)
            .map_err(|error| error.to_string())?;
        eprintln!(
            "Generated native Rust crate at {} ({} units, {} bodies: {} functions compiled ({} with a direct form, {} left to the interpreter), {} lowered / {} fallback ops) in {} ms",
            native_out.display(),
            generated.stats.units_emitted,
            generated.stats.bodies.name(),
            generated.stats.functions_compiled,
            generated.stats.direct_functions,
            generated.stats.functions_skipped_bodies,
            generated.stats.lowered_instructions,
            generated.stats.fallback_instructions,
            started.elapsed().as_millis()
        );

        if !options.emit_rust_only {
            let native = NativeCrate {
                directory: &native_out,
                package: &emit_cfg.package_name,
                sources: &workspace_root,
                lto: emit_cfg.lto,
            };
            if let Some(directory) = &options.write_runtime_profile {
                native.write_runtime_profile(&training, &project_root, directory)?;
                return Ok(ExitCode::SUCCESS);
            }
            let pgo = match &options.pgo {
                Some(pgo) => Some(pgo.rustc_flags()?),
                None => native
                    .profile(options.no_profile, &training, &project_root)?
                    .map(|file| Pgo::Use(file).rustc_flags())
                    .transpose()?,
            };
            build_native_crate(
                &native_out,
                &emit_cfg.package_name,
                &output_path,
                pgo.as_deref(),
                // With a profile, thin LTO comes within a few percent of fat
                // LTO, for less than half the memory and time. The crate keeps
                // its settings, which Cargo hashes into the function names.
                options.native_lto.is_none()
                    && pgo
                        .as_deref()
                        .is_some_and(|flag| flag.starts_with("-Cprofile-use=")),
            )?;
            if options.audit.is_none() {
                println!("{}", output_path.display());
            }
            eprintln!(
                "Built native executable {} in {} ms",
                output_path.display(),
                started.elapsed().as_millis()
            );
        }
        return Ok(ExitCode::SUCCESS);
    }

    let bytes_written =
        write_encoded_image(&output_path, &bytes).map_err(|error| error.to_string())?;

    let skipped_note = if skipped_compile > 0 {
        format!(", {skipped_compile} skipped (compile errors)")
    } else {
        String::new()
    };
    eprintln!(
        "Built {} ({} files, {} units, {} classes, {} bytes{skipped_note}) in {} ms",
        output_path.display(),
        input.files.len(),
        input.units.len(),
        input.classmap.len(),
        bytes_written,
        started.elapsed().as_millis()
    );
    Ok(ExitCode::SUCCESS)
}

fn aot2_natives(target: ImageTarget) -> Vec<Native> {
    phera_runtime::image::native_facts(target)
        .into_iter()
        .map(|native| Native {
            name: native.name,
            frameless: native.frameless,
            references: native.references,
            returns: SoundMask(native.returns.0),
            accepts: native.accepts.map(|mask| SoundMask(mask.0)),
        })
        .collect()
}

#[allow(clippy::too_many_arguments)]
fn assemble_image_input(
    project_root: &Path,
    mode: BuildMode,
    target: BuildTarget,
    allow: &[DynamicKind],
    include_globs: &[String],
    exclude_globs: &[String],
    include_dev: bool,
    analyzed: AnalyzedWorld,
    cli_analyzed: Option<AnalyzedWorld>,
) -> Result<ImageInput, String> {
    let has_web = matches!(target, BuildTarget::Web | BuildTarget::Both);
    let has_cli = matches!(target, BuildTarget::Cli | BuildTarget::Both);

    let (mut cli_by_rel, cli_class_names) = match cli_analyzed {
        Some(cli) => {
            let names: Vec<Box<str>> = cli
                .program_facts
                .classes
                .iter()
                .map(|c| c.name.clone())
                .collect();
            let map: BTreeMap<
                String,
                (
                    sound::CompiledWorldUnit,
                    phera_bytecode::facts::UnitBuildFacts,
                ),
            > = cli
                .units
                .into_iter()
                .zip(cli.unit_facts)
                .map(|(cu, uf)| (cu.file.relative_path.clone(), (cu, uf)))
                .collect();
            (map, names)
        }
        None => (BTreeMap::new(), Vec::new()),
    };

    // `close_and_analyze` emits units sorted by `relative_path`, so each unit's
    // `UnitRef` index matches its final `FILES` index without re-indexing.
    if !analyzed
        .units
        .windows(2)
        .all(|pair| pair[0].file.relative_path <= pair[1].file.relative_path)
    {
        return Err("internal error: analyzed units are not sorted by relative path".into());
    }

    let web_class_index: BTreeMap<&str, phera_bytecode::facts::ClassRef> = analyzed
        .program_facts
        .classes
        .iter()
        .enumerate()
        .map(|(idx, layout)| {
            (
                layout.name.as_ref(),
                phera_bytecode::facts::ClassRef(idx as u32),
            )
        })
        .collect();

    let mut units: Vec<Arc<phera_bytecode::CompiledUnit>> = Vec::new();
    let mut files: Vec<ImageFileEntry> = Vec::with_capacity(analyzed.units.len());
    let mut entry_paths: BTreeSet<String> = BTreeSet::new();

    for (file_idx, (compiled, unit_facts)) in analyzed
        .units
        .into_iter()
        .zip(analyzed.unit_facts)
        .enumerate()
    {
        if compiled.file.is_entry {
            entry_paths.insert(compiled.file.relative_path.clone());
        }

        let mut primary = (*compiled.unit).clone();
        primary.source_hash = Some(compiled.source_hash);
        primary.facts = Some(Arc::new(unit_facts));
        let primary_id = units.len() as u32;
        units.push(Arc::new(primary));

        let (unit_web, unit_cli) = match target {
            BuildTarget::Web => (Some(primary_id), None),
            BuildTarget::Cli => (None, Some(primary_id)),
            BuildTarget::Both => {
                let (cli_compiled, mut cli_facts) = cli_by_rel
                    .remove(&compiled.file.relative_path)
                    .ok_or_else(|| {
                        format!(
                            "CLI target build missed file `{}` present in Web target",
                            compiled.file.relative_path
                        )
                    })?;
                if cli_compiled.source_hash != compiled.source_hash {
                    return Err(format!(
                        "`{}` changed on disk during build; retry `phera build`",
                        compiled.file.relative_path
                    ));
                }
                cli_facts.unit = phera_bytecode::facts::UnitRef(file_idx as u32);
                let mut remapped_classes = Vec::with_capacity(cli_facts.classes.len());
                for class_ref in &cli_facts.classes {
                    let Some(name) = cli_class_names.get(class_ref.0 as usize) else {
                        return Err(format!(
                            "CLI target class ref #{} out of bounds in `{}`",
                            class_ref.0, compiled.file.relative_path
                        ));
                    };
                    let Some(&mapped) = web_class_index.get(name.as_ref()) else {
                        return Err(format!(
                            "CLI target declared class `{name}` absent from Web target in `{}`",
                            compiled.file.relative_path
                        ));
                    };
                    remapped_classes.push(mapped);
                }
                cli_facts.classes = remapped_classes.into_boxed_slice();
                let mut cli_unit = (*cli_compiled.unit).clone();
                cli_unit.facts = Some(Arc::new(cli_facts));
                let cli_id = units.len() as u32;
                units.push(Arc::new(cli_unit));
                (Some(primary_id), Some(cli_id))
            }
        };

        let mut flags = FileFlags::NONE;
        if compiled.file.always_loaded {
            flags = flags.union(FileFlags::ALWAYS_LOADED);
        }
        if compiled.file.is_entry {
            flags = flags.union(FileFlags::ENTRY);
        }

        files.push(ImageFileEntry {
            relative_path: compiled.file.relative_path,
            canonical_path: compiled.file.path.to_string_lossy().into_owned(),
            unit_web,
            unit_cli,
            source_len: compiled.source_len,
            source_hash: compiled.source_hash,
            flags,
        });
    }

    if !cli_by_rel.is_empty() {
        let extra: Vec<&str> = cli_by_rel.keys().map(String::as_str).collect();
        return Err(format!(
            "CLI target build discovered extra file(s) absent from Web target: {}",
            extra.join(", ")
        ));
    }

    let classmap: Vec<ImageClassEntry> = analyzed
        .classmap
        .into_iter()
        .map(|(name, file_index, class_id, class_ref)| ImageClassEntry {
            name,
            file_index,
            class_id: class_id.0,
            class_ref: Some(class_ref.0),
        })
        .collect();

    let audit = analyzed.program_facts.audit.clone();
    let manifest = ImageManifest {
        project_root: project_root.to_string_lossy().into_owned(),
        mode,
        has_web,
        has_cli,
        allow: allow.to_vec(),
        framework: analyzed.world.framework.map(str::to_owned),
        entries: entry_paths.into_iter().collect(),
        include_globs: include_globs.to_vec(),
        exclude_globs: exclude_globs.to_vec(),
        include_dev,
    };

    Ok(ImageInput {
        runtime_abi_hash: phera_runtime::image::runtime_abi_hash(),
        manifest,
        files,
        classmap,
        units,
        program_facts: Some(analyzed.program_facts),
        audit,
    })
}

#[derive(Default)]
struct BuildToml {
    output: Option<PathBuf>,
    mode: Option<BuildMode>,
    entries: Vec<PathBuf>,
    include: Vec<String>,
    exclude: Vec<String>,
    allow: Vec<DynamicKind>,
}

fn read_build_toml(project: &Path) -> Result<BuildToml, String> {
    let (table, path) = crate::debug_settings::read_table(project)?;
    let Some(build) = table.get("build") else {
        return Ok(BuildToml::default());
    };
    let label = path
        .as_deref()
        .unwrap_or_else(|| Path::new("phera.toml"))
        .display()
        .to_string();
    let Some(build) = build.as_table() else {
        return Err(format!("{label}: [build] must be a table"));
    };
    const KNOWN_BUILD_KEYS: &[&str] = &[
        "output", "mode", "entry", "entries", "include", "exclude", "allow",
    ];
    for key in build.keys() {
        if !KNOWN_BUILD_KEYS.contains(&key.as_str()) {
            return Err(format!(
                "{label}: unknown [build] key `{key}` (expected one of: {})",
                KNOWN_BUILD_KEYS.join(", ")
            ));
        }
    }
    let mut cfg = BuildToml::default();
    if let Some(value) = build.get("output") {
        let s = value
            .as_str()
            .ok_or_else(|| format!("{label}: build.output must be a string"))?;
        cfg.output = Some(PathBuf::from(s));
    }
    if let Some(value) = build.get("mode") {
        let s = value
            .as_str()
            .ok_or_else(|| format!("{label}: build.mode must be \"hybrid\" or \"strict\""))?;
        cfg.mode = Some(parse_mode(s).map_err(|e| format!("{label}: {e}"))?);
    }
    if let Some(value) = build.get("entry") {
        let s = value
            .as_str()
            .ok_or_else(|| format!("{label}: build.entry must be a string"))?;
        cfg.entries.push(PathBuf::from(s));
    }
    if let Some(value) = build.get("entries") {
        let list = string_array(&label, "build.entries", value)?;
        cfg.entries.extend(list.into_iter().map(PathBuf::from));
    }
    if let Some(value) = build.get("include") {
        cfg.include = string_array(&label, "build.include", value)?;
    }
    if let Some(value) = build.get("exclude") {
        cfg.exclude = string_array(&label, "build.exclude", value)?;
    }
    if let Some(value) = build.get("allow") {
        for item in string_array(&label, "build.allow", value)? {
            let kind = DynamicKind::parse_allow(&item)
                .ok_or_else(|| format!("{label}: unknown build.allow value `{item}`"))?;
            if !cfg.allow.contains(&kind) {
                cfg.allow.push(kind);
            }
        }
    }
    Ok(cfg)
}

fn string_array(label: &str, key: &str, value: &toml::Value) -> Result<Vec<String>, String> {
    let toml::Value::Array(items) = value else {
        return Err(format!("{label}: {key} must be a list of strings"));
    };
    items
        .iter()
        .map(|item| {
            item.as_str()
                .map(str::to_owned)
                .ok_or_else(|| format!("{label}: {key} entries must be strings"))
        })
        .collect()
}

fn parse_mode(value: &str) -> Result<BuildMode, String> {
    match value {
        "hybrid" => Ok(BuildMode::Hybrid),
        "strict" => Ok(BuildMode::Strict),
        _ => Err(format!(
            "Unknown build mode `{value}`. Expected `hybrid` or `strict`."
        )),
    }
}

fn discover_single_file(
    project_root: &Path,
    entry_file: &Path,
    extra_entries: &[PathBuf],
) -> Result<DiscoveredWorld, String> {
    let mut by_path: BTreeMap<PathBuf, String> = BTreeMap::new();
    let add_entry = |map: &mut BTreeMap<PathBuf, String>, path: &Path| -> Result<(), String> {
        let canonical = path
            .canonicalize()
            .map_err(|e| format!("cannot open `{}`: {e}", path.display()))?;
        let rel = canonical
            .strip_prefix(project_root)
            .map(|p| {
                p.components()
                    .map(|c| c.as_os_str().to_string_lossy())
                    .collect::<Vec<_>>()
                    .join("/")
            })
            .unwrap_or_else(|_| canonical.to_string_lossy().into_owned());
        map.insert(canonical, rel);
        Ok(())
    };

    add_entry(&mut by_path, entry_file)?;
    for extra in extra_entries {
        let resolved = if extra.is_absolute() || extra.exists() {
            extra.clone()
        } else {
            project_root.join(extra)
        };
        add_entry(&mut by_path, &resolved)?;
    }

    let mut files: Vec<DiscoveredFile> = by_path
        .into_iter()
        .map(|(path, relative_path)| DiscoveredFile {
            path,
            relative_path,
            always_loaded: false,
            is_entry: true,
        })
        .collect();
    files.sort_by(|a, b| {
        a.relative_path
            .cmp(&b.relative_path)
            .then_with(|| a.path.cmp(&b.path))
    });

    Ok(DiscoveredWorld {
        project_root: project_root.to_path_buf(),
        files,
        autoload_files: Vec::new(),
        classmap: BTreeMap::new(),
        framework: None,
        skipped_missing: 0,
    })
}

fn find_phera_workspace_root() -> Result<PathBuf, String> {
    let is_workspace = |dir: &Path| {
        dir.join("crates/cli/Cargo.toml").is_file()
            && dir.join("crates/vm/Cargo.toml").is_file()
            && dir.join("crates/bytecode/Cargo.toml").is_file()
            && dir.join("crates/value/Cargo.toml").is_file()
    };

    if let Ok(env_root) = std::env::var("PHERA_WORKSPACE_ROOT") {
        let candidate = PathBuf::from(env_root);
        if is_workspace(&candidate) {
            return Ok(candidate.canonicalize().unwrap_or(candidate));
        }
        return Err(format!(
            "PHERA_WORKSPACE_ROOT `{}` is not a Phera workspace root",
            candidate.display()
        ));
    }

    if let Some(compiled_root) = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(Path::parent)
        && is_workspace(compiled_root)
    {
        return Ok(compiled_root
            .canonicalize()
            .unwrap_or_else(|_| compiled_root.to_path_buf()));
    }

    if let Ok(cwd) = std::env::current_dir() {
        for ancestor in cwd.ancestors() {
            if is_workspace(ancestor) {
                return Ok(ancestor
                    .canonicalize()
                    .unwrap_or_else(|_| ancestor.to_path_buf()));
            }
        }
    }

    Err(
        "cannot locate Phera workspace root for native build dependencies; set PHERA_WORKSPACE_ROOT or use --bytecode"
            .to_owned(),
    )
}

fn lock_build_directory(dir: &Path, name: &str) -> Result<std::fs::File, String> {
    let lock_path = dir.join(name);
    let lock = (|| -> std::io::Result<_> {
        std::fs::create_dir_all(dir)?;
        let file = std::fs::File::options()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(&lock_path)?;
        file.lock()?;
        Ok(file)
    })();
    lock.map_err(|error| format!("cannot lock `{}`: {error}", lock_path.display()))
}

/// A profile has nothing for changed functions, which is no news to a user.
const QUIET_PROFILE: &str = "-Cllvm-args=-no-pgo-warn-mismatch";

const NO_TRAINING_TOOL: &str = "--train needs llvm-profdata for the Rust version in use: run `rustup component add llvm-tools` in this directory";

const INSTRUMENT: &str = "-Cprofile-generate";

/// The generated crate, for the choice of its compiler profile.
struct NativeCrate<'a> {
    directory: &'a Path,
    package: &'a str,
    sources: &'a Path,
    lto: NativeLto,
}

impl NativeCrate<'_> {
    /// The profile to compile with: one trained on the application when asked
    /// for, else the stock profile. Without either, says so in one line.
    fn profile(
        &self,
        no_profile: bool,
        training: &[Training],
        project_root: &Path,
    ) -> Result<Option<PathBuf>, String> {
        let trains = !training.is_empty();
        // Cargo names functions after the profile settings of the crate too:
        // the stock profile is for the default ones.
        let stock_fits = !no_profile && self.lto == NativeLto::Fat;
        if !stock_fits && !trains {
            return Ok(None);
        }
        let Some(compiler) = Compiler::find() else {
            eprintln!("note: building without a compiler profile: cannot run rustc");
            return Ok(None);
        };
        let stock = if !stock_fits {
            None
        } else if !self.is_linked() {
            eprintln!(
                "note: building without the runtime profile: `{}` is not a link to the Phera sources",
                self.directory.join(SOURCES_LINK).display()
            );
            None
        } else {
            let directories = profile::stock_directories(self.sources);
            match profile::find_stock(&compiler, self.sources, &directories) {
                Ok(file) => Some(file),
                Err(reason) => {
                    eprintln!("note: building without the runtime profile: {reason}");
                    None
                }
            }
        };
        if !trains {
            return Ok(stock);
        }
        self.train(training, project_root)?
            .finish(&compiler, stock.as_deref(), self.directory)
            .map(Some)
    }

    /// Builds an instrumented executable and records the training with it.
    fn train(&self, training: &[Training], project_root: &Path) -> Result<Recording, String> {
        eprintln!("Training 2/2: building the instrumented executable");
        let recording = Recording::new(self.directory)?;
        let instrumented = recording.path("app");
        build_native_crate(
            self.directory,
            self.package,
            &instrumented,
            Some(INSTRUMENT),
            // Fat LTO of instrumented code takes long and tells nothing more.
            // The settings in the crate must stay: Cargo hashes them into the
            // names of the functions.
            self.lto == NativeLto::Fat,
        )?;
        eprintln!("Training 2/2: running it");
        profile::run(training, project_root, &|process| {
            let mut command = Command::new(&instrumented);
            command.env("LLVM_PROFILE_FILE", recording.pattern(process));
            command
        })?;
        Ok(recording)
    }

    fn write_runtime_profile(
        &self,
        training: &[Training],
        project_root: &Path,
        directory: &Path,
    ) -> Result<(), String> {
        let compiler = Compiler::find()
            .filter(Compiler::can_train)
            .ok_or(NO_TRAINING_TOOL)?;
        if self.lto != NativeLto::Fat || !self.is_linked() {
            return Err("a runtime profile needs fat LTO and linked sources".into());
        }
        let file = self.train(training, project_root)?.write_stock(
            &compiler,
            self.sources,
            self.package,
            directory,
        )?;
        eprintln!("Wrote the runtime profile {}", file.display());
        Ok(())
    }

    fn is_linked(&self) -> bool {
        let link = self.directory.join(SOURCES_LINK);
        link.is_symlink()
            && link
                .canonicalize()
                .is_ok_and(|path| self.sources.canonicalize().is_ok_and(|own| own == path))
    }
}

/// Runs the training in this executable, which records what it calls. Keeps
/// the list next to the trained profile: together they repeat the build.
fn record_hot(
    training: &[Training],
    project_root: &Path,
    native_out: &Path,
) -> Result<Vec<HotEntry>, String> {
    let recording = Recording::new(native_out)?;
    let phera = std::env::current_exe()
        .map_err(|error| format!("cannot find the running executable: {error}"))?;
    let processes = std::cell::Cell::new(0);
    let file = |process: usize| recording.path(&format!("{process}.json"));
    profile::run(training, project_root, &|_: Process| {
        let mut command = Command::new(&phera);
        command.arg("--record-hot").arg(file(processes.get()));
        processes.set(processes.get() + 1);
        command
    })?;
    let mut merged: BTreeMap<([u8; 16], u32), HotEntry> = BTreeMap::new();
    for path in (0..processes.get()).map(file) {
        let text = fs::read_to_string(&path)
            .map_err(|error| format!("cannot read `{}`: {error}", path.display()))?;
        for entry in hot_entries(&text)? {
            let Some(known) = merged.get_mut(&entry.at) else {
                merged.insert(entry.at, entry);
                continue;
            };
            known.calls += entry.calls;
            known.steps += entry.steps;
            for (class, calls) in entry.classes {
                match known.classes.iter_mut().find(|(name, _)| *name == class) {
                    Some((_, all)) => *all += calls,
                    None => known.classes.push((class, calls)),
                }
            }
        }
    }
    let text = hot_document(&merged.into_values().collect::<Vec<_>>());
    let keep = || -> std::io::Result<()> {
        let directory = native_out.join(profile::DIRECTORY);
        fs::create_dir_all(&directory)?;
        fs::write(directory.join("hot.json"), &text)
    };
    keep().map_err(|error| format!("cannot keep the hot functions: {error}"))?;
    hot_entries(&text)
}

fn build_native_crate(
    crate_dir: &Path,
    package_name: &str,
    output: &Path,
    pgo: Option<&str>,
    thin_link: bool,
) -> Result<(), String> {
    let target_dir = std::env::var_os("CARGO_TARGET_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| crate_dir.join("target"));
    // Cargo releases its directory lock before we copy the artifact. Keep
    // other Phera builds using this target directory from replacing it first.
    let _target_lock = lock_build_directory(&target_dir, ".phera-link.lock")?;
    let cargo = std::env::var_os("CARGO").unwrap_or_else(|| std::ffi::OsString::from("cargo"));
    let manifest_path = crate_dir.join("Cargo.toml");
    let mut command = Command::new(&cargo);
    command
        .arg(if thin_link { "rustc" } else { "build" })
        .arg("--release")
        .arg("--manifest-path")
        .arg(&manifest_path)
        .arg("--target-dir")
        .arg(&target_dir);
    if thin_link {
        command.args(["--", "-Clto=thin"]);
    }
    if pgo == Some(INSTRUMENT) {
        // Build scripts and macros are instrumented too. Their profiles would
        // end up in the source directories.
        command.env(
            "LLVM_PROFILE_FILE",
            if cfg!(windows) { "NUL" } else { "/dev/null" },
        );
    }
    // On Linux x86_64 (ELF), every native build gets the Leap 4 code-layout
    // flags on top of the caller's own rustflags, plus any PGO profile flag.
    // An env `CARGO_ENCODED_RUSTFLAGS` overrides `.cargo/config.toml`, so the
    // generated crate is always laid out like a PGO build of `phera` itself.
    let encoded_flags = native_build_rustflags(pgo);
    if !encoded_flags.is_empty() {
        command.env("CARGO_ENCODED_RUSTFLAGS", encoded_flags);
        command.env_remove("RUSTFLAGS");
    }
    let status = command
        .status()
        .map_err(|e| format!("failed to invoke cargo: {e}"))?;
    if !status.success() {
        return Err(format!(
            "`cargo build --release --manifest-path {}` failed with {status}",
            manifest_path.display()
        ));
    }

    let exe_name = format!("{package_name}{}", std::env::consts::EXE_SUFFIX);
    let binary = target_dir.join("release").join(exe_name);
    if !binary.is_file() {
        return Err(format!(
            "cargo succeeded but native binary was not found at `{}`",
            binary.display()
        ));
    }
    install_native_binary(&binary, output).map_err(|error| {
        format!(
            "cannot write native executable `{}`: {error}",
            output.display()
        )
    })
}

/// LLVM code-layout flags for `phera build` native binaries on Linux x86_64
/// (ELF): split the cold basic blocks of hot functions into `.text.unlikely`
/// (`-split-machine-functions`) and align each function to a 64-byte cache
/// line (`-align-all-functions=6`), so hot VM code never shares an L1I line
/// with cold code. Plain `-Cllvm-args`, accepted by stable rustc.
#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
const NATIVE_LAYOUT_FLAGS: &[&str] = &[
    "-Cllvm-args=-split-machine-functions",
    "-Cllvm-args=-align-all-functions=6",
];

#[cfg(not(all(target_os = "linux", target_arch = "x86_64")))]
const NATIVE_LAYOUT_FLAGS: &[&str] = &[];

/// The caller's rustc flags (`CARGO_ENCODED_RUSTFLAGS`, else `RUSTFLAGS`).
fn rustflags_from_env() -> Vec<String> {
    match std::env::var("CARGO_ENCODED_RUSTFLAGS") {
        Ok(encoded) if !encoded.is_empty() => encoded.split('\x1f').map(str::to_owned).collect(),
        _ => std::env::var("RUSTFLAGS")
            .map(|flags| flags.split_whitespace().map(str::to_owned).collect())
            .unwrap_or_default(),
    }
}

/// The rustflags of a `phera build` native build, in cargo's encoded form: the
/// caller's own flags, then the Leap 4 code-layout flags, then the PGO
/// profile flag if any.
///
/// The profile flag goes to every crate of the build, as the release build
/// of `phera` itself gets it; the layout flags are constant across the
/// `--pgo-generate` and `--pgo-use` passes, so a profile from one pass
/// matches the other.
fn native_build_rustflags(pgo: Option<&str>) -> String {
    let mut flags = rustflags_from_env();
    flags.extend(NATIVE_LAYOUT_FLAGS.iter().map(|flag| (*flag).to_owned()));
    if let Some(flag) = pgo {
        flags.push(flag.to_owned());
    }
    flags.join("\x1f")
}

fn install_native_binary(source: &Path, destination: &Path) -> std::io::Result<()> {
    let parent = destination.parent().unwrap_or_else(|| Path::new("."));
    std::fs::create_dir_all(parent)?;
    let temp = tempfile::NamedTempFile::new_in(parent)?;
    std::fs::copy(source, temp.path())?;
    temp.persist(destination)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_native_build_flags() {
        let opts = BuildOptions::parse(
            [
                "--native-out",
                "/tmp/native-out",
                "--emit-rust-only",
                "--hot",
                "/tmp/hot.json",
                "--lto",
                "thin",
                "--emit-guarded",
                "benchmarks/bench-objects.php",
            ]
            .into_iter()
            .map(str::to_owned),
        )
        .expect("parse native options");
        assert!(!opts.bytecode);
        assert!(opts.emit_rust_only);
        assert_eq!(opts.native_out, Some(PathBuf::from("/tmp/native-out")));
        assert_eq!(opts.hot_filter, Some(PathBuf::from("/tmp/hot.json")));
        assert_eq!(opts.native_lto, Some(NativeLto::Thin));
        assert!(opts.emit_guarded);
        assert_eq!(opts.path, PathBuf::from("benchmarks/bench-objects.php"));
        assert_eq!(opts.pgo, None);
        assert_eq!(opts.train, []);
    }

    #[test]
    fn parses_training_flags() {
        let parse = |args: &[&str]| BuildOptions::parse(args.iter().map(|arg| (*arg).to_owned()));
        let opts = parse(&["--train", "/a", "--train-script", "warm.php", "app"]).expect("train");
        let route = Training::route("/a").expect("route");
        assert_eq!(opts.train, [route, Training::Script("warm.php".into())]);
        for conflict in [
            &["--bytecode"][..],
            &["--emit-rust-only"],
            &["--pgo-use", "a"],
            &["--pgo-generate", "a"],
        ] {
            let args = [&["--train", "/a"], conflict].concat();
            assert!(parse(&args).is_err(), "{args:?}");
        }
        assert!(parse(&["--train"]).is_err());
        assert!(parse(&["--train", "a"]).is_err());
        assert!(parse(&["--write-runtime-profile", "a"]).is_err());
        assert!(parse(&["--bytecode", "--no-profile"]).is_err());
    }

    #[test]
    fn parses_native_bodies_flag() {
        let parse = |args: &[&str]| BuildOptions::parse(args.iter().map(|arg| (*arg).to_owned()));
        assert_eq!(parse(&["app.php"]).expect("default").native_bodies, None);
        for (text, bodies) in [
            ("auto", NativeBodies::Auto),
            ("callers", NativeBodies::Callers),
            ("direct", NativeBodies::Direct),
            ("whole", NativeBodies::Whole),
            ("all", NativeBodies::All),
        ] {
            let opts = parse(&["--native-bodies", text, "app.php"]).expect("bodies");
            assert_eq!(opts.native_bodies, Some(bodies));
        }
        assert!(parse(&["--native-bodies", "some"]).is_err());
        assert!(parse(&["--native-bodies"]).is_err());
        assert!(parse(&["--bytecode", "--native-bodies", "all"]).is_err());
    }

    #[test]
    fn parses_pgo_flags() {
        let parse = |args: &[&str]| BuildOptions::parse(args.iter().map(|arg| (*arg).to_owned()));
        let opts = parse(&["--pgo-use", "/tmp/app.profdata", "app.php"]).expect("pgo use");
        assert_eq!(opts.pgo, Some(Pgo::Use(PathBuf::from("/tmp/app.profdata"))));
        let opts = parse(&["--pgo-generate", "/tmp/pgo"]).expect("pgo generate");
        assert_eq!(opts.pgo, Some(Pgo::Generate(PathBuf::from("/tmp/pgo"))));
        assert!(parse(&["--pgo-use", "a", "--pgo-generate", "b"]).is_err());
        assert!(parse(&["--pgo-use"]).is_err());
        assert!(parse(&["--bytecode", "--pgo-use", "a"]).is_err());
        let missing = Pgo::Use(PathBuf::from("/nonexistent/phera.profdata"));
        assert!(missing.rustc_flags().is_err());
        let dir = tempfile::tempdir().expect("temp dir");
        let profile = dir.path().join("app.profdata");
        std::fs::write(&profile, b"").expect("write profile");
        assert_eq!(
            Pgo::Use(profile.clone()).rustc_flags().expect("flag"),
            format!("-Cprofile-use={}\x1f{QUIET_PROFILE}", profile.display())
        );
        let generate = dir.path().join("raw");
        assert_eq!(
            Pgo::Generate(generate.clone()).rustc_flags().expect("flag"),
            format!("-Cprofile-generate={}", generate.display())
        );
        assert!(generate.is_dir());
    }

    #[test]
    fn native_build_rustflags_have_layout_then_pgo_flags() {
        // On targets with layout flags (Linux x86_64), the layout flags must
        // appear in order, with the PGO flag last, no matter which rustflags
        // the test binary itself was built with.
        let layout = NATIVE_LAYOUT_FLAGS.join("\x1f");
        let flags = native_build_rustflags(Some("-Cprofile-use=/p"));
        if layout.is_empty() {
            assert!(flags.ends_with("-Cprofile-use=/p"), "{flags}");
        } else {
            assert!(flags.contains(&layout), "{flags}");
            assert!(flags.ends_with("\x1f-Cprofile-use=/p"), "{flags}");
            let flags = native_build_rustflags(None);
            assert!(flags.ends_with(&layout), "{flags}");
        }
    }
}
