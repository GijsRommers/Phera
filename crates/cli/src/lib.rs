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

pub fn main() -> ExitCode {
    let command = arguments::parse(std::env::args().skip(1));
    match &command {
        Ok(Command::Run(_)) => on_php_stack(|| run_command(command)),
        _ => run_command(command),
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

fn run_command(command: Result<Command, String>) -> ExitCode {
    match command {
        Ok(Command::Run(options)) => run::script(options),
        Ok(Command::Build(options)) => build::run(*options),
        Ok(Command::Dump { script }) => run::dump(&script),
        Ok(Command::Serve(options)) => serve::serve(*options),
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

fn load_image(path: Option<&Path>, target: ImageTarget) -> Result<Option<Arc<AotImage>>, String> {
    let Some(path) = path else {
        return Ok(None);
    };
    let label = path.display();
    let image = phera_runtime::image::open_image(path)
        .map_err(|error| format!("Cannot open image {label}: {error}"))?;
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
