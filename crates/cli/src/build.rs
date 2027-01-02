//! Closed-world discovery, whole-program audit, and native or PHB builds.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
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
use phera_bytecode::facts::{BuildMode, DynamicKind};

pub(crate) const HELP: &str = "\
Usage:
  phera build [OPTIONS] [PATH]            compile a project into a .phb image or native executable

Defaults:
  Linux x86-64 and AArch64                native executable at var/phera/app
  Other platforms                         bytecode image at var/phera/app.phb

Options:
  -o, --output FILE                       output path relative to the project root
  --phb, --no-native, --bytecode          write only a .phb bytecode image
  --cranelift                             explicitly request a native executable
  --explain                               explain native regions and VM fallback (implies --cranelift)
  --aot-order FILE                        order regions by --record-hot counts (implies --cranelift)
  --mode hybrid|strict                    build mode (default: hybrid)
  --entry PATH                            entrypoint PHP script (repeatable)
  --include GLOB                          extra PHP files/globs to include (repeatable)
  --exclude GLOB                          paths/globs to exclude (repeatable)
  --target web|cli|both                   runtime inventory (default: cli for a file, web for a directory)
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
    pub cranelift: bool,
    pub explain: bool,
    pub aot_order: Option<PathBuf>,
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
            cranelift: false,
            explain: false,
            aot_order: None,
        };
        let mut path_given = false;
        let mut bytecode = None;
        while let Some(arg) = arguments.next() {
            match arg.as_str() {
                "-o" | "--output" => {
                    let value = arguments.next().ok_or("--output needs a file path.")?;
                    options.output = Some(PathBuf::from(value));
                }
                "--phb" | "--no-native" | "--bytecode" => bytecode = Some(arg),
                "--cranelift" => options.cranelift = true,
                "--explain" => options.explain = true,
                "--aot-order" => {
                    let path = arguments
                        .next()
                        .filter(|s| !s.starts_with('-') && !s.is_empty())
                        .ok_or("--aot-order needs a profile path.")?;
                    options.aot_order = Some(path.into());
                }
                "--native"
                | "--native-out"
                | "--native-bodies"
                | "--native-lto"
                | "--lto"
                | "--aot2"
                | "--aot2-budget"
                | "--aot2-all"
                | "--emit-rust-only"
                | "--emit-guarded"
                | "--hot"
                | "--train"
                | "--train-script"
                | "--no-profile"
                | "--write-runtime-profile"
                | "--pgo-use"
                | "--pgo-generate" => {
                    return Err(format!(
                        "{arg} was removed with the Rust code generator. Use `phera build --phb` to write a .phb image."
                    ));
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
        options.cranelift |= options.explain || options.aot_order.is_some();
        if let Some(flag) = bytecode {
            if options.cranelift {
                return Err(format!(
                    "{flag} cannot be combined with --cranelift, --explain or --aot-order."
                ));
            }
        } else {
            options.cranelift |= cfg!(all(
                target_os = "linux",
                target_pointer_width = "64",
                any(target_arch = "x86_64", target_arch = "aarch64")
            ));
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
        PathBuf::from(if options.cranelift {
            "var/phera/app"
        } else {
            "var/phera/app.phb"
        })
    });
    let output_path = project_root.join(output_path);

    let effective_target = if !options.target_explicit && single_file.is_some() {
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
    let mut analyzed = close_and_analyze(
        &build_config,
        initial.clone(),
        |path, bytes| {
            let file_str = path.to_string_lossy();
            phera_runtime::image::compile_bytes_for_target(bytes, &file_str, primary_target)
                .map_err(|error| format!("{}: {}", path.display(), error.message))
        },
        blake2b_128,
    )?;

    let mut cli_analyzed = if effective_target == BuildTarget::Both {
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

    if options.cranelift {
        let mut refined = sound::native::refine_returns(&mut analyzed);
        if let Some(cli) = &mut cli_analyzed {
            refined += sound::native::refine_returns(cli);
        }
        if options.explain {
            eprintln!("Cranelift inferred {refined} additional return summaries");
        }
    }
    #[cfg(all(
        target_os = "linux",
        target_pointer_width = "64",
        any(target_arch = "x86_64", target_arch = "aarch64")
    ))]
    let native = options
        .cranelift
        .then(|| phera_jit::aot::Projection::capture(&analyzed, cli_analyzed.as_ref()));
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

    if options.cranelift {
        #[cfg(not(all(
            target_os = "linux",
            target_pointer_width = "64",
            any(target_arch = "x86_64", target_arch = "aarch64")
        )))]
        return Err("--cranelift requires 64-bit Linux on x86-64 or AArch64.".into());
        #[cfg(all(
            target_os = "linux",
            target_pointer_width = "64",
            any(target_arch = "x86_64", target_arch = "aarch64")
        ))]
        {
            use std::fs;
            use std::os::unix::fs::PermissionsExt;
            let counts = options
                .aot_order
                .as_deref()
                .map(crate::hot_profile::read_order)
                .transpose()?
                .unwrap_or_default();
            let parent = output_path.parent().unwrap_or(&project_root);
            fs::create_dir_all(parent).map_err(|e| e.to_string())?;
            let mut out = tempfile::NamedTempFile::new_in(parent).map_err(|e| e.to_string())?;
            let stats = phera_jit::aot::write(
                out.as_file_mut(),
                &input,
                native.as_ref().expect("Cranelift build"),
                &bytes,
                |h, i| counts.get(&(h, i)).copied().unwrap_or_default(),
                options.explain,
            )?;
            phera_aot::package::stamp(
                out.as_file(),
                input.runtime_abi_hash,
                crate::package_platform(),
            )
            .map_err(|e| format!("cannot mark native package: {e}"))?;
            out.as_file()
                .set_permissions(fs::Permissions::from_mode(0o755))
                .map_err(|e| e.to_string())?;
            out.persist(&output_path)
                .map_err(|e| format!("cannot install {}: {e}", output_path.display()))?;
            if options.audit.is_none() {
                println!("{}", output_path.display());
            }
            let total = stats.compiled + stats.fallback;
            let coverage = 100.0 * stats.compiled as f64 / total.max(1) as f64;
            eprintln!(
                "Cranelift: {} functions compiled, {} left to VM ({coverage:.1}% compiled), {} regions ({} bytes), {} direct calls ({} methods), {} guarded property reads ({} fixed slots) in {} ms",
                stats.compiled,
                stats.fallback,
                stats.regions,
                stats.bytes,
                stats.direct_calls,
                stats.methods,
                stats.property_reads,
                stats.fixed_slots,
                started.elapsed().as_millis()
            );
            return Ok(ExitCode::SUCCESS);
        }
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
                cli_unit.source_hash = Some(cli_compiled.source_hash);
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
