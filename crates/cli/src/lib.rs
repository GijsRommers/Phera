//! Library entry point for the `phera` command, allowing AOT-generated Rust
//! binaries to link compiled [`NativeAotRegistry`] tables directly into the
//! standard `phera` CLI (`run`, `serve`, etc.).

mod arguments;
mod build;
mod check;
mod debug_settings;
mod hot_profile;
mod lint;
mod new;
mod packages;
mod run;
mod serve;
mod upgrade;

use std::path::Path;
use std::process::ExitCode;
use std::sync::Arc;

use arguments::Command;
use nix::sys::signal::{SigSet, SigmaskHow};
use phera_aot::AotImage;
pub use phera_aot::ImageTarget;
use phera_value::stack;
use phera_vm::native_aot::NativeAotRegistry;

/// Runs the `phera` CLI with an optional process-linked [`NativeAotRegistry`].
///
/// Use this entry point for registries linked without a bytecode image.
pub fn main_with_native(registry: Option<Arc<NativeAotRegistry>>) -> ExitCode {
    dispatch(registry, None, None)
}

/// Runs a native AOT executable with its embedded bytecode and target-specific registry.
pub fn main_with_embedded_image(
    registry: Arc<NativeAotRegistry>,
    image: &'static [u8],
    compiled_for: ImageTarget,
) -> ExitCode {
    dispatch(Some(registry), Some(image), Some(compiled_for))
}

fn dispatch(
    registry: Option<Arc<NativeAotRegistry>>,
    embedded: Option<&'static [u8]>,
    compiled_for: Option<ImageTarget>,
) -> ExitCode {
    let registry = LinkedRegistry {
        registry,
        compiled_for,
    };
    let command = arguments::parse(std::env::args().skip(1), embedded.is_some());
    // Only the commands that run PHP check the registry, and each against the
    // one built-in inventory it runs with: loading and fingerprinting an
    // inventory costs about a millisecond and a half at startup.
    let target = match &command {
        Ok(Command::Run(_)) => Some(ImageTarget::Cli),
        Ok(Command::Serve(_)) => Some(ImageTarget::Web),
        _ => None,
    };
    if let Some(target) = target
        && let Some(reg) = registry.for_target(target)
        && !phera_runtime::image::native_abi_matches(reg, target)
    {
        eprintln!(
            "Native AOT registry ABI mismatch: binary was compiled for a different Phera runtime ABI; rebuild with `phera build`."
        );
        return ExitCode::FAILURE;
    }

    let bodies = std::env::var_os("PHERA_AOT2_STATISTICS")
        .and(registry.registry.as_ref())
        .and_then(|registry| registry.aot2().cloned());
    if let Some(bodies) = &bodies {
        bodies.record_leaves();
    }
    let code = match &command {
        Ok(Command::Run(_)) => on_php_stack(|| run_command(command, registry, embedded)),
        _ => run_command(command, registry, embedded),
    };
    if let Some(bodies) = bodies {
        eprint!("{}", bodies.report());
    }
    code
}

/// Runs a script on a thread whose stack has room for PHP code that calls
/// itself through built-in functions. The size of the first thread's stack
/// is the user's choice (`ulimit -s`).
///
/// A signal for the process goes to any thread that does not block it. The
/// first thread blocks them all while it waits, so that
/// `pcntl_sigprocmask()`, which works on the script's thread, decides for
/// the process.
fn on_php_stack(run: impl FnOnce() -> ExitCode + Send) -> ExitCode {
    let mask = SigSet::all().thread_swap_mask(SigmaskHow::SIG_SETMASK).ok();
    let restore_mask = || {
        if let Some(mask) = &mask {
            // The system refuses only an unknown `how`.
            let _ = mask.thread_set_mask();
        }
    };
    let run_prepared = || {
        restore_mask();
        stack::prepare(stack::PHP_STACK_BYTES);
        run()
    };
    let code = std::thread::scope(|scope| {
        std::thread::Builder::new()
            .name("phera".into())
            .stack_size(stack::PHP_STACK_BYTES)
            .spawn_scoped(scope, run_prepared)
            .map(|thread| thread.join())
    });
    restore_mask();
    code.map_or_else(
        |error| {
            eprintln!("Cannot start the thread for the script: {error}");
            ExitCode::FAILURE
        },
        |code| code.unwrap_or(ExitCode::from(101)),
    )
}

fn run_command(
    command: Result<Command, String>,
    registry: LinkedRegistry,
    embedded: Option<&'static [u8]>,
) -> ExitCode {
    match command {
        Ok(Command::Run(options)) => run::script(options, registry, embedded),
        Ok(Command::Build(options)) => build::run(*options),
        Ok(Command::Dump { script }) => run::dump(&script),
        Ok(Command::Serve(options)) => serve::serve(*options, registry, embedded),
        Ok(Command::Help(help)) => {
            print!("{help}");
            ExitCode::SUCCESS
        }
        Ok(Command::Check(options)) => check::check(options),
        Ok(Command::Lint(command)) => lint::command(command),
        Ok(Command::New(options)) => new::project(&options),
        Ok(Command::Packages(arguments)) => packages::run(arguments),
        Ok(Command::Upgrade(options)) => upgrade::command(options),
        Ok(Command::Version) => {
            println!("Phera {}", env!("CARGO_PKG_VERSION"));
            ExitCode::SUCCESS
        }
        Err(message) => {
            eprintln!("{message}\n\n{}", arguments::USAGE);
            ExitCode::from(2)
        }
    }
}

struct LinkedRegistry {
    registry: Option<Arc<NativeAotRegistry>>,
    compiled_for: Option<ImageTarget>,
}

impl LinkedRegistry {
    fn for_target(&self, target: ImageTarget) -> Option<&Arc<NativeAotRegistry>> {
        // An image can carry both inventories. Native bodies can only run
        // with the inventory they were lowered against.
        if self.compiled_for.is_none() || self.compiled_for == Some(target) {
            self.registry.as_ref()
        } else {
            None
        }
    }
}

#[derive(Clone, Copy)]
enum ImageSource<'a> {
    File(&'a Path),
    Embedded(&'static [u8]),
    None,
}

impl<'a> ImageSource<'a> {
    fn new(path: Option<&'a Path>, embedded: Option<&'static [u8]>) -> Self {
        match (path, embedded) {
            (Some(path), _) => Self::File(path),
            (None, Some(bytes)) => Self::Embedded(bytes),
            (None, None) => Self::None,
        }
    }

    fn load(self, target: ImageTarget) -> Result<Option<Arc<AotImage>>, String> {
        let (image, label) = match self {
            Self::File(path) => (
                phera_runtime::image::open_image(path),
                path.display().to_string(),
            ),
            Self::Embedded(bytes) => (
                AotImage::from_static_bytes(bytes, Some(phera_runtime::image::runtime_abi_hash())),
                "embedded in this executable".to_owned(),
            ),
            Self::None => return Ok(None),
        };
        let rebuild = match self {
            Self::File(_) => "phera build --bytecode",
            _ => "phera build",
        };
        let image = image.map_err(|error| format!("Cannot open image {label}: {error}"))?;
        let (has_target, name) = match target {
            ImageTarget::Cli => (image.manifest().has_cli, "cli"),
            ImageTarget::Web => (image.manifest().has_web, "web"),
        };
        if !has_target && image.mode() == phera_bytecode::facts::BuildMode::Strict {
            return Err(format!(
                "Image {label} has no {} units. Rebuild with `{rebuild} --target {name}` or `--target both`.",
                if target == ImageTarget::Cli {
                    "CLI"
                } else {
                    "web"
                }
            ));
        }
        Ok(Some(image))
    }
}
