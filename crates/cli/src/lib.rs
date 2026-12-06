//! Library entry point for the `phera` command, allowing AOT-generated Rust
//! binaries to link compiled [`NativeAotRegistry`] tables directly into the
//! standard `phera` CLI (`run`, `serve`, etc.).

mod arguments;
mod build;
mod check;
mod debug_settings;
mod lint;
mod new;
mod packages;
mod run;
mod serve;
mod upgrade;

use std::process::ExitCode;
use std::sync::Arc;

use arguments::Command;
use phera_aot::ImageTarget;
use phera_vm::native_aot::NativeAotRegistry;

/// Runs the `phera` CLI with an optional process-linked [`NativeAotRegistry`].
///
/// Generated native binaries simply call
/// `phera_cli::main_with_native(Some(generated::registry()))`.
pub fn main_with_native(registry: Option<Arc<NativeAotRegistry>>) -> ExitCode {
    let command = arguments::parse(std::env::args().skip(1));
    // Only the commands that run PHP check the registry, and each against the
    // one built-in inventory it runs with: loading and fingerprinting an
    // inventory costs about a millisecond and a half at startup.
    let target = match &command {
        Ok(Command::Run { .. }) => Some(ImageTarget::Cli),
        Ok(Command::Serve(_)) => Some(ImageTarget::Web),
        _ => None,
    };
    if let (Some(reg), Some(target)) = (&registry, target)
        && !phera_runtime::image::native_abi_matches(reg, target)
    {
        eprintln!(
            "Native AOT registry ABI mismatch: binary was compiled for a different Phera runtime ABI; rebuild with `phera build --native`."
        );
        return ExitCode::FAILURE;
    }

    match command {
        Ok(Command::Run {
            debug,
            image,
            script,
            arguments,
            files,
            ini,
        }) => run::script(
            &script,
            &arguments,
            files,
            ini,
            debug,
            image.as_deref(),
            registry,
        ),
        Ok(Command::Build(options)) => build::run(*options),
        Ok(Command::Dump { script }) => run::dump(&script),
        Ok(Command::Serve(options)) => serve::serve(*options, registry),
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
