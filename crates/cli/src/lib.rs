//! Entry point for the Phera command line.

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
use phera_aot::{AotImage, ImageTarget};
use phera_value::stack;

/// Runtime inputs to the packaged registry fingerprint. The real-time
/// signal range depends on libc. PCRE can also be linked dynamically.
/// PHP_BINARY is explicitly excluded from the registry fingerprint.
#[cfg(all(
    target_os = "linux",
    target_pointer_width = "64",
    any(target_arch = "x86_64", target_arch = "aarch64")
))]
fn package_platform() -> u64 {
    u64::from(nix::libc::SIGRTMIN() as u16)
        | (u64::from(nix::libc::SIGRTMAX() as u16) << 16)
        | (u64::from(pcre2::is_jit_available()) << 32)
}

pub fn main() -> ExitCode {
    #[cfg(all(
        target_os = "linux",
        target_pointer_width = "64",
        any(target_arch = "x86_64", target_arch = "aarch64")
    ))]
    match phera_jit::aot::open_current(|| {
        phera_aot::package::embedded_abi(package_platform())
            .unwrap_or_else(phera_runtime::image::runtime_abi_hash)
    }) {
        Ok(Some(app)) => return dispatch(Some(&app.image)),
        Ok(None) => {}
        Err(error) => {
            eprintln!("Cannot load native application: {error}");
            return ExitCode::FAILURE;
        }
    }
    dispatch(None)
}

type Embedded<'a> = Option<&'a Arc<AotImage>>;

fn dispatch(embedded: Embedded<'_>) -> ExitCode {
    let command = arguments::parse(std::env::args().skip(1), embedded.is_some());
    match &command {
        Ok(Command::Run(_)) => on_php_stack(|| run_command(command, embedded)),
        _ => run_command(command, embedded),
    }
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

fn run_command(command: Result<Command, String>, embedded: Embedded<'_>) -> ExitCode {
    match command {
        Ok(Command::Run(options)) => run::script(options, embedded),
        Ok(Command::Build(options)) => build::run(*options),
        Ok(Command::Dump { script }) => run::dump(&script),
        Ok(Command::Serve(options)) => serve::serve(*options, embedded),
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

fn load_image(
    path: Option<&Path>,
    embedded: Embedded<'_>,
    target: ImageTarget,
) -> Result<Option<Arc<AotImage>>, String> {
    let (image, label) = if let Some(path) = path {
        let label = path.display().to_string();
        let image = phera_runtime::image::open_image(path)
            .map_err(|error| format!("Cannot open image {label}: {error}"))?;
        (image, label)
    } else if let Some(image) = embedded {
        (image.clone(), "embedded in this executable".to_owned())
    } else {
        return Ok(None);
    };
    let (has_target, name) = match target {
        ImageTarget::Cli => (image.manifest().has_cli, "cli"),
        ImageTarget::Web => (image.manifest().has_web, "web"),
    };
    if !has_target && image.mode() == phera_bytecode::facts::BuildMode::Strict {
        return Err(format!(
            "Image {label} has no {} units. Rebuild with `phera build --target {name}` or `--target both`.",
            if target == ImageTarget::Cli {
                "CLI"
            } else {
                "web"
            }
        ));
    }
    Ok(Some(image))
}
