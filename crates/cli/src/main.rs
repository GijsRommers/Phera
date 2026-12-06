//! The `phera` command binary entry point.

use std::process::ExitCode;

use mimalloc::MiMalloc;

/// Every allocation in the process goes through mimalloc. Measured on
/// call-heavy and string-heavy PHP code it is 10 to 18 percent faster than
/// the system allocator.
#[global_allocator]
static ALLOCATOR: MiMalloc = MiMalloc;

fn main() -> ExitCode {
    phera_cli::main_with_native(None)
}
