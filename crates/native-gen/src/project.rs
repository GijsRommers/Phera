//! Emits a self-contained, 100%-safe-Rust (`#![forbid(unsafe_code)]`) Cargo
//! binary crate linking the generated [`NativeAotRegistry`] into `phera-cli`.

use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};

use phera_aot::ImageTarget;
use phera_vm::native_aot::NativeAbi;

use crate::lower::LoweredUnit;

/// Release-profile LTO setting for the generated Cargo project.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum NativeLto {
    /// Thin LTO: cross-crate inlining of `NativeAotCtx` with faster link times.
    Thin,
    /// Full whole-program LTO with one codegen unit, as Phera's own release
    /// build: the generated bodies, `NativeAotCtx` and the VM optimize as
    /// one program. The default, since speed is what a native build is for.
    #[default]
    Fat,
    /// Disable LTO for fastest development builds.
    Off,
}

impl NativeLto {
    fn as_toml_value(self) -> &'static str {
        match self {
            Self::Thin => "\"thin\"",
            Self::Fat => "\"fat\"",
            Self::Off => "false",
        }
    }
}

/// Configuration for emitting a standalone Cargo project.
#[derive(Debug, Clone)]
pub struct CrateEmitConfig {
    /// Binary crate package & binary name (default: `"phera-app"`).
    pub package_name: String,
    /// Path to the Phera workspace root containing `crates/{cli,vm,bytecode,value}`.
    pub phera_workspace_root: PathBuf,
    /// Release profile LTO setting.
    pub lto: NativeLto,
    /// Whether to register a guarded body (`G == true`) for every function
    /// besides the unguarded one. Off by default: the guarded loop is rare
    /// and interprets exactly, and a second instantiation of every body
    /// doubles the generated machine code.
    pub emit_guarded: bool,
    /// Target of the lowered units when the caller provides `src/app.phb`.
    pub embedded_target: Option<ImageTarget>,
    /// Which functions get a generated body.
    pub bodies: crate::NativeBodies,
    /// The AOT 2.0 module (see [`crate::aot2::emit`]), if it has any body.
    pub aot2: Option<String>,
}

impl CrateEmitConfig {
    pub fn new(phera_workspace_root: PathBuf) -> Self {
        Self {
            package_name: "phera-app".to_owned(),
            phera_workspace_root,
            lto: NativeLto::default(),
            emit_guarded: false,
            embedded_target: None,
            bodies: crate::NativeBodies::default(),
            aot2: None,
        }
    }
}

/// Renders `src/generated/mod.rs` combining all lowered unit submodules into a
/// single `pub fn registry() -> Arc<NativeAotRegistry>`, registering the
/// unguarded body of every function, and with `emit_guarded` its guarded
/// body too.
pub fn render_generated_mod(
    abi: NativeAbi,
    units: &[LoweredUnit],
    emit_guarded: bool,
    aot2: bool,
) -> String {
    let with_aot2 = if aot2 { ".with_aot2(aot2::TABLES)" } else { "" };
    let total_functions: usize = units.iter().map(|u| u.functions.len()).sum();
    let mut out = String::new();
    let _ = writeln!(
        out,
        "//! Generated native AOT registry for {} compiled PHP function(s) across {} unit(s).",
        total_functions,
        units.len()
    );
    let _ = writeln!(out, "//! Do not edit by hand.\n");

    for unit in units {
        let _ = writeln!(out, "mod {};", unit.module_name);
    }
    if aot2 {
        out.push_str("mod aot2;\n");
    }
    if aot2 || !units.is_empty() {
        out.push('\n');
    }

    let _ = writeln!(out, "use std::sync::Arc;\n");
    if total_functions > 0 {
        let _ = writeln!(
            out,
            "use phera_vm::native_aot::{{CompiledBodyPair, NativeAbi, NativeAotRegistry}};\n"
        );
    } else {
        let _ = writeln!(
            out,
            "use phera_vm::native_aot::{{NativeAbi, NativeAotRegistry}};\n"
        );
    }

    let _ = writeln!(
        out,
        "const ABI: NativeAbi = NativeAbi {{\n    cli: {},\n    web: {},\n}};\n",
        fmt_byte_array(abi.cli),
        fmt_byte_array(abi.web)
    );

    if total_functions > 0 {
        let _ = writeln!(
            out,
            "static ENTRIES: &[([u8; 16], u32, CompiledBodyPair)] = &["
        );
        for unit in units {
            let hash_lit = fmt_byte_array(unit.source_hash);
            for func in &unit.functions {
                let path = format!("{}::{}", unit.module_name, func.rust_name);
                let body = match (&func.restarts, emit_guarded) {
                    (Some(restarts), true) => format!(
                        "CompiledBodyPair::compact_with_guarded({path}::<false>, {path}::<true>, &{}::{restarts})",
                        unit.module_name
                    ),
                    (Some(restarts), false) => format!(
                        "CompiledBodyPair::compact({path}::<false>, &{}::{restarts})",
                        unit.module_name
                    ),
                    (None, true) => format!(
                        "CompiledBodyPair::lowered_with_guarded({path}::<false>, {path}::<true>)"
                    ),
                    (None, false) => format!("CompiledBodyPair::lowered({path}::<false>)"),
                };
                let body = if func.leaf {
                    format!("{body}.leaf()")
                } else {
                    body
                };
                let _ = writeln!(out, "    ({hash_lit}, {}, {body}),", func.ordinal);
            }
        }
        let _ = writeln!(out, "];\n");
        let _ = writeln!(out, "pub fn registry() -> Arc<NativeAotRegistry> {{");
        let _ = writeln!(
            out,
            "    Arc::new(NativeAotRegistry::from_entries(ABI, ENTRIES){with_aot2})"
        );
        let _ = writeln!(out, "}}");
    } else {
        let _ = writeln!(out, "pub fn registry() -> Arc<NativeAotRegistry> {{");
        let _ = writeln!(out, "    Arc::new(NativeAotRegistry::new(ABI){with_aot2})");
        let _ = writeln!(out, "}}");
    }

    out
}

/// Renders `src/main.rs` for the standalone binary crate.
pub fn render_main_rs() -> String {
    render_main_with_entry("phera_cli::main_with_native(Some(generated::registry()))")
}

fn render_main_with_entry(entry: &str) -> String {
    format!(
        "\
#![forbid(unsafe_code)]

mod generated;

use std::process::ExitCode;

use mimalloc::MiMalloc;

#[global_allocator]
static ALLOCATOR: MiMalloc = MiMalloc;

fn main() -> ExitCode {{
    {entry}
}}
"
    )
}

/// Renders `Cargo.toml` for the standalone binary crate.
pub fn render_cargo_toml(config: &CrateEmitConfig) -> String {
    let root = &config.phera_workspace_root;
    let cli_path = toml_escape_path(&root.join("crates/cli"));
    let vm_path = toml_escape_path(&root.join("crates/vm"));
    let bc_path = toml_escape_path(&root.join("crates/bytecode"));
    let val_path = toml_escape_path(&root.join("crates/value"));

    let mut out = String::new();
    let _ = writeln!(out, "[workspace]");
    if root == Path::new(SOURCES_LINK) {
        // Cargo would take the sources behind the link for members of this
        // workspace. They have their own, which their manifests inherit from.
        let _ = writeln!(out, "exclude = [\"{SOURCES_LINK}\"]");
    }
    out.push('\n');
    let _ = writeln!(out, "[package]");
    let _ = writeln!(out, "name = \"{}\"", config.package_name);
    let _ = writeln!(out, "version = \"0.1.0\"");
    let _ = writeln!(out, "edition = \"2024\"\n");
    let _ = writeln!(out, "[lints.rust]");
    let _ = writeln!(out, "unsafe_code = \"forbid\"\n");
    let _ = writeln!(out, "[dependencies]");
    // A native app has a separate Cargo workspace. Preserve the builder's
    // choice for the VM steps that run between compiled bodies.
    let mut features = Vec::new();
    if cfg!(feature = "borrowed-string-calls") {
        features.push("borrowed-string-calls");
    }
    if cfg!(feature = "borrowed-output-calls") {
        features.push("borrowed-output-calls");
    }
    if cfg!(feature = "aot2-class-queries") {
        features.push("aot2-class-queries");
    }
    if cfg!(feature = "compact-direct-entries") {
        features.push("compact-direct-entries");
    }
    if cfg!(feature = "compiled-sequences") {
        features.push("compiled-sequences");
    }
    if phera_bytecode::SPLIT_BUILTIN_FALLBACKS {
        features.push("split-builtin-fallbacks");
    }
    let cli_features = if features.is_empty() {
        String::new()
    } else {
        format!(", features = {features:?}")
    };
    let _ = writeln!(out, "phera-cli = {{ path = \"{cli_path}\"{cli_features} }}");
    let _ = writeln!(out, "phera-vm = {{ path = \"{vm_path}\" }}");
    let _ = writeln!(out, "phera-bytecode = {{ path = \"{bc_path}\" }}");
    let _ = writeln!(out, "phera-value = {{ path = \"{val_path}\" }}");
    let _ = writeln!(
        out,
        "mimalloc = {{ version = \"0.1\", default-features = false, features = [\"v2\"] }}\n"
    );
    let _ = writeln!(out, "[profile.release]");
    let _ = writeln!(out, "opt-level = 3");
    let _ = writeln!(out, "lto = {}", config.lto.as_toml_value());
    if config.lto == NativeLto::Fat {
        let _ = writeln!(out, "codegen-units = 1");
    }
    // A native AOT binary is a self-contained app, so a Rust panic aborts
    // instead of unwinding: that keeps the ~4 MiB of `.eh_frame` and every
    // unwind landing pad of `panic = "unwind"` out of the hot VM code.
    // `phera serve` (the workspace release profile) keeps unwinding, so one
    // panicking request cannot take its worker threads down; see
    // `crates/server/tests/panic_recovery.rs`.
    let _ = writeln!(out, "panic = \"abort\"");
    out
}

/// Writes the complete generated Cargo crate to `output_dir`.
///
/// Stale `src/generated/u*.rs` files from prior builds are cleaned before
/// writing so removed PHP files never linger in the crate.
pub fn write_crate_dir(
    output_dir: &Path,
    config: &CrateEmitConfig,
    abi: NativeAbi,
    units: &[LoweredUnit],
) -> Result<(), String> {
    let src_dir = output_dir.join("src");
    let gen_dir = src_dir.join("generated");
    fs::create_dir_all(&gen_dir)
        .map_err(|e| format!("cannot create `{}`: {e}", gen_dir.display()))?;

    // Remove stale `u*.rs` files from previous runs.
    if let Ok(entries) = fs::read_dir(&gen_dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_file()
                && path.extension().and_then(|e| e.to_str()) == Some("rs")
                && path
                    .file_name()
                    .and_then(|n| n.to_str())
                    .is_some_and(|n| n.starts_with('u'))
            {
                let _ = fs::remove_file(&path);
            }
        }
    }

    let linked = CrateEmitConfig {
        phera_workspace_root: link_sources(output_dir, &config.phera_workspace_root),
        ..config.clone()
    };
    write_if_changed(&output_dir.join("Cargo.toml"), &render_cargo_toml(&linked))?;
    let main = match config.embedded_target {
        Some(target) => {
            let target = match target {
                ImageTarget::Cli => "Cli",
                ImageTarget::Web => "Web",
            };
            render_main_with_entry(&format!(
                "phera_cli::main_with_embedded_image(\n        generated::registry(),\n        include_bytes!(\"app.phb\"),\n        phera_cli::ImageTarget::{target},\n    )"
            ))
        }
        None => render_main_rs(),
    };
    write_if_changed(&src_dir.join("main.rs"), &main)?;
    write_if_changed(
        &gen_dir.join("mod.rs"),
        &render_generated_mod(abi, units, config.emit_guarded, config.aot2.is_some()),
    )?;
    let aot2 = gen_dir.join("aot2.rs");
    match &config.aot2 {
        Some(source) => write_if_changed(&aot2, source)?,
        None => {
            let _ = fs::remove_file(&aot2);
        }
    }

    for unit in units {
        let path = gen_dir.join(format!("{}.rs", unit.module_name));
        write_if_changed(&path, &unit.rust_source)?;
    }

    // Seed `Cargo.lock` from the Phera workspace root when missing so offline
    // builds reuse pinned crate versions deterministically.
    let dst_lock = output_dir.join("Cargo.lock");
    let src_lock = config.phera_workspace_root.join("Cargo.lock");
    if !dst_lock.exists() && src_lock.is_file() {
        let _ = fs::copy(&src_lock, &dst_lock);
    }

    Ok(())
}

/// Name of the link to the Phera sources in a generated crate.
pub const SOURCES_LINK: &str = "phera";

/// The path by which the generated crate reaches the Phera sources: a link in
/// its own directory. Cargo hashes the paths of packages, as seen from the
/// workspace, into the names of their functions. Through the link they are the
/// same wherever the sources are, so a compiler profile made on another machine
/// matches. Where the link cannot be made, the path of the sources itself.
fn link_sources(output_dir: &Path, sources: &Path) -> PathBuf {
    let link = output_dir.join(SOURCES_LINK);
    #[cfg(unix)]
    {
        if fs::read_link(&link).is_ok_and(|old| old == sources) {
            return PathBuf::from(SOURCES_LINK);
        }
        if link.is_symlink() {
            let _ = fs::remove_file(&link);
        }
        if std::os::unix::fs::symlink(sources, &link).is_ok() {
            return PathBuf::from(SOURCES_LINK);
        }
    }
    sources.to_path_buf()
}

/// Only rewrites `path` when contents changed, preserving cargo incremental
/// rebuild timestamps when regenerating unchanged units.
fn write_if_changed(path: &Path, content: &str) -> Result<(), String> {
    if let Ok(existing) = fs::read_to_string(path)
        && existing == content
    {
        return Ok(());
    }
    fs::write(path, content).map_err(|e| format!("cannot write `{}`: {e}", path.display()))
}

fn fmt_byte_array(bytes: [u8; 16]) -> String {
    let mut s = String::with_capacity(16 * 6 + 2);
    s.push('[');
    for (i, b) in bytes.iter().enumerate() {
        if i > 0 {
            s.push_str(", ");
        }
        let _ = write!(s, "0x{b:02x}");
    }
    s.push(']');
    s
}

fn toml_escape_path(path: &Path) -> String {
    path.to_string_lossy()
        .replace('\\', "\\\\")
        .replace('"', "\\\"")
}
