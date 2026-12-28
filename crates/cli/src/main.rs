//! The `phera` command binary entry point.

use std::process::ExitCode;

use mimalloc::MiMalloc;

/// Every allocation in the process goes through mimalloc. Measured on
/// call-heavy and string-heavy PHP code it is 10 to 18 percent faster than
/// the system allocator.
#[global_allocator]
static ALLOCATOR: MiMalloc = MiMalloc;

fn main() -> ExitCode {
    #[cfg(all(
        target_os = "linux",
        target_pointer_width = "64",
        any(target_arch = "x86_64", target_arch = "aarch64")
    ))]
    if let Err(error) = phera_aot::package::check_current() {
        eprintln!("Cannot load native application: corrupt or truncated package ({error})");
        return ExitCode::FAILURE;
    }
    phera_cli::main()
}
