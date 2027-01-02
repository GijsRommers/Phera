//! `function f(int $n, &$result): bool {}` has the same call facts in
//! every request, even though each request gives the function its own index.

use std::sync::Arc;

use crate::{ArgumentLayout, CompiledUnit, Function, Parameter, Type, TypeMask};

/// Unit-local lookup facts with no request-dependent indexes or PHP values.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnitMetadata {
    /// The file revision's number in the process, from 1: a request finds
    /// a file it loaded already at this position of a flat table.
    pub id: u32,
    /// The number of the file's path in the process, the same for every
    /// revision: a request notes by it which files it included.
    pub path: u32,
    /// Whether the file starts with no diagnostic of its own and declares no
    /// function before it runs: most files that autoloaders load.
    pub is_plain: bool,
    pub functions: Box<[FunctionSignature]>,
    pub names: Box<[String]>,
    pub symbols: Box<[String]>,
    /// The process's key of each name and of each symbol (see
    /// [`crate::name_keys`]), given when the file was compiled.
    pub name_keys: Arc<[crate::NameKey]>,
    pub prop_keys: Arc<[crate::PropKey]>,
    pub symbol_keys: Arc<[crate::NameKey]>,
    /// The key of each class the file declares, by its lowercased name: a
    /// declaration looks itself up by it.
    pub class_keys: Arc<[crate::NameKey]>,
    pub type_scopes: Arc<[DeclarationScope]>,
    pub initializers: crate::CompiledInitializers,
}

impl UnitMetadata {
    pub fn new(unit: &CompiledUnit) -> Self {
        let names: Box<[String]> = unit
            .names
            .iter()
            .map(|name| name.to_ascii_lowercase())
            .collect();
        let symbols: Box<[String]> = unit
            .symbols
            .iter()
            .map(|symbol| symbol.name.to_ascii_lowercase())
            .collect();
        // Four billion compiled file revisions would not fit in memory first.
        static NEXT: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(1);
        Self {
            id: NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed),
            path: crate::name_keys::path_number(&unit.file),
            is_plain: unit.scanner_diagnostics.is_empty()
                && unit.declaration_warnings.is_empty()
                && unit.hoisted.is_empty(),
            name_keys: crate::name_keys::keys(names.iter().map(String::as_str)),
            prop_keys: crate::name_keys::prop_keys(unit.names.iter().map(String::as_str)),
            symbol_keys: crate::name_keys::keys(symbols.iter().map(String::as_str)),
            class_keys: class_keys(unit),
            functions: std::iter::once(&unit.main)
                .chain(&unit.functions)
                .map(|body| FunctionSignature::new(body, &unit.types))
                .collect(),
            names,
            symbols,
            type_scopes: unit.types.iter().map(DeclarationScope::of).collect(),
            initializers: crate::CompiledInitializers::new(unit.reflection_initializers.len()),
        }
    }
}

/// The key of each class `unit` declares, by its lowercased name.
pub fn class_keys(unit: &CompiledUnit) -> Arc<[crate::NameKey]> {
    let names: Vec<String> = unit
        .classes
        .iter()
        .map(|class| class.name.to_ascii_lowercase())
        .collect();
    crate::name_keys::keys(names.iter().map(String::as_str))
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FunctionSignature {
    /// The registers of the function's code, and for a variadic function one
    /// more, which no instruction names: it keeps the arguments that the
    /// variadic parameter collected, as they came.
    pub registers: u16,
    pub parameters: u16,
    pub required: u16,
    pub typed: u64,
    pub special: u64,
    pub by_reference: u64,
    pub parameter_masks: Arc<[TypeMask]>,
    pub return_mask: Option<TypeMask>,
    pub shape: FunctionShape,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FunctionShape {
    /// At most 64 parameters, none variadic.
    Plain,
    /// The binder handles parameters outside the bit masks and variadics.
    General,
}

impl FunctionSignature {
    pub fn new(body: &Function, types: &[Type]) -> Self {
        let mask_of = |ty: crate::TypeId| types[ty.index()].mask;
        let mut typed = 0;
        let mut special = 0;
        let mut by_reference = 0;
        for (index, parameter) in body.parameters.iter().take(64).enumerate() {
            let bit = 1u64 << index;
            typed |= u64::from(parameter.ty.is_some()) * bit;
            special |= u64::from(parameter.by_reference || parameter.variadic) * bit;
            by_reference |= u64::from(parameter.by_reference && !parameter.variadic) * bit;
        }
        let variadic = body.argument_layout == ArgumentLayout::Variadic;
        let general = body.parameters.len() > 64 || variadic;
        Self {
            registers: body.registers + u16::from(variadic),
            parameters: body.parameters.len() as u16,
            required: body
                .parameters
                .iter()
                .rposition(required)
                .map_or(0, |i| i as u16 + 1),
            typed,
            special,
            by_reference,
            parameter_masks: body
                .parameters
                .iter()
                .map(|parameter| parameter.ty.map_or(TypeMask::MIXED, mask_of))
                .collect(),
            return_mask: body.return_type.map(mask_of),
            shape: if general {
                FunctionShape::General
            } else {
                FunctionShape::Plain
            },
        }
    }
}

fn required(parameter: &Parameter) -> bool {
    !parameter.has_default && !parameter.variadic
}

/// A type mentioning a relative class keyword is bound in the callee's scope.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeclarationScope {
    Absolute,
    Relative,
}

impl DeclarationScope {
    pub fn of(declaration: &Type) -> Self {
        if declaration
            .display
            .split(['|', '&', '?', '(', ')'])
            .any(|name| matches!(name, "self" | "parent" | "static"))
        {
            Self::Relative
        } else {
            Self::Absolute
        }
    }
}
