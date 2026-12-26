//! `#[Column(new Options)]` compiles its validated argument on the first read.

use std::cell::RefCell;
use std::sync::Arc;

use phera_ast::{BinaryOperator, Expression, ExpressionKind, MemberName, StatementKind};
use phera_bytecode::{
    CompiledInitializer, InitializerValue, UnitMetadata, reflection::InitializerSource,
};
use phera_source::LineTable;

use crate::{CompileError, Compiler, expressions::arrays::literal_keys, ir::Instruction};

/// Compile a fragment using the file and imports from its PHP declaration.
pub fn compile_reflection_initializer(
    source: &[u8],
    file: &str,
    initializer: &InitializerSource,
    in_trait: bool,
) -> Result<CompiledInitializer, CompileError> {
    crate::on_compile_stack(file, || {
        compile_on_stack(source, file, initializer, in_trait)
    })
}

fn compile_on_stack(
    source: &[u8],
    file: &str,
    initializer: &InitializerSource,
    in_trait: bool,
) -> Result<CompiledInitializer, CompileError> {
    let error = || CompileError {
        message: "Invalid source for reflection initializer".into(),
        file: file.into(),
        line: initializer.first_line,
        parse: false,
        scanner_diagnostics: Vec::new(),
    };
    let expression = source
        .get(initializer.span.start..initializer.span.end)
        .ok_or_else(error)?;
    let fragment = [b"<?php return ", expression, b"\n;"].concat();
    let lines = LineTable::fragment(&fragment, initializer.first_line);
    let parsed =
        phera_parser::parse_bytes_on_current_stack(&fragment).map_err(|error| CompileError {
            message: error.message,
            file: file.into(),
            line: lines.line(error.span.start),
            parse: true,
            scanner_diagnostics: Vec::new(),
        })?;
    let [statement] = parsed.statements.as_slice() else {
        return Err(error());
    };
    let StatementKind::Return(Some(expression)) = &statement.kind else {
        return Err(error());
    };
    let diagnostics = RefCell::new(Vec::new());
    let reflection = crate::context::ReflectionInputs::default();
    let mut compiler = Compiler::new(
        file,
        &fragment,
        &lines,
        &initializer.function,
        &initializer.namespace,
        &diagnostics,
        &reflection,
    );
    compiler.class_scope.clone_from(&initializer.scope);
    if in_trait {
        compiler.trait_scope.clone_from(&initializer.scope);
    }
    compiler.imports.clone_from(&initializer.imports);
    compiler.function.strict_types = initializer.strict_types;
    let value = value_without_code(&compiler, expression, 0);
    let result = compiler.compile_expression(expression)?;
    compiler.function.name = "{reflection initializer}".into();
    compiler.emit(Instruction::Return(result), initializer.first_line);
    let mut unit = crate::pipeline::finish(compiler, &fragment)?;
    unit.reflection_lines = Some(lines);
    // Kept with its file, so a request finds it as it finds any other file.
    unit.metadata = Some(Arc::new(UnitMetadata::new(&unit)));
    Ok(CompiledInitializer {
        unit: Arc::new(unit),
        value,
    })
}

/// How deep the arrays and operators of an [`InitializerValue`] may nest: a
/// request reads it with a recursive function.
const DEEPEST_VALUE: usize = 64;

/// The expression as a value to look up, unless PHP code could notice that
/// its code did not run. Whether the class constants allow it is known only
/// in a request.
fn value_without_code(
    compiler: &Compiler<'_>,
    expression: &Expression,
    depth: usize,
) -> Option<InitializerValue> {
    if depth == DEEPEST_VALUE {
        return None;
    }
    let part = |part: &Expression| value_without_code(compiler, part, depth + 1);
    Some(match &expression.kind {
        ExpressionKind::ClassConstant {
            class,
            name: MemberName::Identifier(name),
        } if !name.name.eq_ignore_ascii_case("class") => {
            let class = compiler.object_class_name(class, 0).ok()?;
            if matches!(class.as_str(), "self" | "parent" | "static") {
                return None;
            }
            InitializerValue::ClassConstant {
                class,
                name: name.name.clone(),
            }
        }
        ExpressionKind::Binary {
            operator: BinaryOperator::BitwiseOr,
            left,
            right,
        } => InitializerValue::BitwiseOr(Box::new([part(left)?, part(right)?])),
        ExpressionKind::Array(items) if !items.is_empty() => {
            InitializerValue::Array(literal_keys(items, part)?)
        }
        _ => InitializerValue::Literal(crate::passes::lower::bytecode_constant(&crate::constant(
            expression,
        )?)),
    })
}
