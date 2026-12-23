//! Source-code identity and positions.

pub mod attributes;
pub mod deprecations;
mod diagnostic;
mod source_file;
mod span;

pub use diagnostic::{CompileDiagnostic, CompileDiagnosticKind, CompileDiagnosticSite};
pub use source_file::LineTable;
pub use span::Span;

/// Ends the name of a global function in compiled code when PHP compiles a
/// call of it with two arguments into another function: `min($a, $b)`. No
/// name in PHP source holds a NUL byte.
pub const TWO_ARGUMENTS: &str = "\0two";
