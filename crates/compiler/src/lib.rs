//! Compile PHP source into immutable register bytecode on a dedicated stack.

mod compile_error;
mod constant_callables;
mod context;
mod eval_diagnostics;
mod expressions;
mod helpers;
mod ir;
mod parameter_defaults;
mod passes;
mod pipeline;
mod policies;
mod reflection_initializer;
mod register_set;
mod statements;
mod temporaries;

#[cfg(test)]
mod tests;

pub use compile_error::CompileError;
pub use passes::{register_operands, return_type_proven, string_scratch_dead};
pub use reflection_initializer::compile_reflection_initializer;

use context::{Compiler, Loop};
use helpers::{binary, constant, type_name, writable};

/// Compile PHP source on a bounded dedicated stack, keeping tiny callers safe.
pub fn compile(source: &str, file: &str) -> Result<phera_bytecode::CompiledUnit, CompileError> {
    compile_bytes(source.as_bytes(), file)
}

/// Compile a file without transcoding its source bytes.
pub fn compile_bytes(
    source: &[u8],
    file: &str,
) -> Result<phera_bytecode::CompiledUnit, CompileError> {
    compile_source(source, file, pipeline::SourceKind::File, None)
}

/// Optimize calls to standard native functions enabled for this runtime.
pub fn compile_bytes_with_natives(
    source: &[u8],
    file: &str,
    native_functions: &NativeFunctions<'_>,
) -> Result<phera_bytecode::CompiledUnit, CompileError> {
    compile_source(
        source,
        file,
        pipeline::SourceKind::File,
        Some(native_functions),
    )
}

/// Compiles on a caller-provided stack of at least the parser's stack size.
/// A preload worker can reuse that stack for all the files it compiles.
pub fn compile_bytes_with_natives_on_stack(
    source: &[u8],
    file: &str,
    native_functions: &NativeFunctions<'_>,
) -> Result<phera_bytecode::CompiledUnit, CompileError> {
    pipeline::compile_on_stack(
        source,
        file,
        pipeline::SourceKind::File,
        Some(native_functions),
    )
}

/// Registry facts shared with the compiler thread for calls such as
/// `strlen($text)` and `extension_loaded('Core')`.
pub struct NativeFunctions<'a> {
    pub lookup: &'a (dyn Fn(&str) -> Option<NativeFunction> + Sync),
    /// The parameters of a function that arguments can be named after, for
    /// `in_array($id, $ids, strict: true)`: all up to a variadic one.
    pub parameters: &'a (dyn Fn(&str) -> Vec<NativeParameter> + Sync),
    pub fold_string_call: &'a StringCallEvaluator<'a>,
    /// The value of a constant of a built-in class, for `PDO::FETCH_ASSOC`.
    /// `None` when reading it can do more than give a value (it is
    /// deprecated, it is an enum case) or when there is none.
    pub class_constant: &'a ClassConstantLookup<'a>,
}

type ClassConstantLookup<'a> = dyn Fn(&str, &str) -> Option<phera_bytecode::Constant> + Sync + 'a;

type StringCallEvaluator<'a> = dyn Fn(&str, &[u8]) -> Option<phera_bytecode::Constant> + Sync + 'a;

/// A parameter of a built-in function.
pub struct NativeParameter {
    pub name: &'static str,
    /// What the function gets when a named argument skips the parameter.
    /// `None` when PHP requires an argument.
    pub default: Option<phera_bytecode::Constant>,
}

/// Which call shape can bypass argument routing for an enabled function.
#[derive(Clone, Copy)]
pub enum NativeFunction {
    General,
    /// Up to `positional` arguments can be passed by position. Bit `n` of
    /// `by_reference` marks a parameter that takes a reference: a call
    /// passes a variable there (`preg_match($pattern, $subject, $matches)`)
    /// as a reference made just before it.
    Direct {
        positional: usize,
        by_reference: u64,
    },
}

/// Compile a script under PHP's CLI scanner rules, including its first-line shebang.
pub fn compile_cli_bytes(
    source: &[u8],
    file: &str,
) -> Result<phera_bytecode::CompiledUnit, CompileError> {
    compile_cli_source(source, file, None)
}

/// Compile a CLI script with the native registry used for that request.
pub fn compile_cli_bytes_with_natives(
    source: &[u8],
    file: &str,
    native_functions: &NativeFunctions<'_>,
) -> Result<phera_bytecode::CompiledUnit, CompileError> {
    compile_cli_source(source, file, Some(native_functions))
}

fn compile_cli_source(
    source: &[u8],
    file: &str,
    native_functions: Option<&NativeFunctions<'_>>,
) -> Result<phera_bytecode::CompiledUnit, CompileError> {
    // The CLI scanner counts through the first LF as one line, even if a
    // carriage return occurs inside the shebang. Keep the byte offsets.
    let line_end = source
        .starts_with(b"#!")
        .then(|| source.iter().position(|&byte| byte == b'\n'))
        .flatten();
    if let Some(end) = line_end {
        let line = &source[..end];
        let prefix = line.strip_suffix(b"\r").unwrap_or(line);
        if prefix.contains(&b'\r') {
            let mut normalized = source.to_vec();
            for byte in &mut normalized[..prefix.len()] {
                if *byte == b'\r' {
                    *byte = b' ';
                }
            }
            let mut unit = compile_source(
                &normalized,
                file,
                pipeline::SourceKind::CliFile,
                native_functions,
            )?;
            unit.source_hash = Some(pipeline::source_hash_128(source));
            return Ok(unit);
        }
    }
    compile_source(
        source,
        file,
        pipeline::SourceKind::CliFile,
        native_functions,
    )
}

/// Compile the code passed to `eval()` without requiring an opening tag.
pub fn compile_eval(
    source: &[u8],
    file: &str,
) -> Result<phera_bytecode::CompiledUnit, CompileError> {
    compile_eval_with_seed(source, file, 0, None)
}

/// Repeated evals at the same source location declare distinct anonymous classes.
pub fn compile_eval_with_seed(
    source: &[u8],
    file: &str,
    anonymous_seed: u64,
    native_functions: Option<&NativeFunctions<'_>>,
) -> Result<phera_bytecode::CompiledUnit, CompileError> {
    let code = [b"<?php ".as_slice(), source].concat();
    compile_source(
        &code,
        file,
        pipeline::SourceKind::Eval { anonymous_seed },
        native_functions,
    )
}

/// The same on the stack of the caller, which has to have room for
/// [`stack_for`] these bytes. Starting a thread takes longer than compiling
/// the few lines that `eval()` usually gets.
pub fn compile_eval_on_stack(
    source: &[u8],
    file: &str,
    anonymous_seed: u64,
    native_functions: Option<&NativeFunctions<'_>>,
) -> Result<phera_bytecode::CompiledUnit, CompileError> {
    let code = [b"<?php ".as_slice(), source].concat();
    let kind = pipeline::SourceKind::Eval { anonymous_seed };
    pipeline::compile_on_stack(&code, file, kind, native_functions)
}

/// The most stack that compiling `bytes` of source can take. Only nesting
/// takes stack, and each level is at least one byte. The worst are `[` and
/// `$` with 2.7 KB a level (45 KB in a debug build); this is three times
/// that. `tests/stack_use.rs` compiles such code on no more.
pub const fn stack_for(bytes: usize) -> usize {
    let level = if cfg!(debug_assertions) { 128 } else { 8 };
    (bytes.saturating_add(64)).saturating_mul(level * 1024)
}

fn compile_source(
    source: &[u8],
    file: &str,
    kind: pipeline::SourceKind,
    native_functions: Option<&NativeFunctions<'_>>,
) -> Result<phera_bytecode::CompiledUnit, CompileError> {
    on_compile_stack(file, || {
        pipeline::compile_on_stack(source, file, kind, native_functions)
    })
}

fn on_compile_stack<T: Send>(
    file: &str,
    compile: impl FnOnce() -> Result<T, CompileError> + Send,
) -> Result<T, CompileError> {
    std::thread::scope(|scope| {
        std::thread::Builder::new()
            .name("phera-compiler".into())
            .stack_size(phera_parser::PARSER_STACK_BYTES)
            .spawn_scoped(scope, compile)
            .map_err(|error| CompileError {
                message: error.to_string(),
                file: file.into(),
                line: 1,
                parse: false,
                scanner_diagnostics: Vec::new(),
            })?
            .join()
            .unwrap_or_else(|_| {
                Err(CompileError {
                    message: "Phera internal error: compiler thread failed".into(),
                    file: file.into(),
                    line: 1,
                    parse: false,
                    scanner_diagnostics: Vec::new(),
                })
            })
    })
}
pub use passes::word_lower::{lower_to_word_ops, lower_word_unit};
