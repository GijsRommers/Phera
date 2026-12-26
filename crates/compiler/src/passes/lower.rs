//! Converts compiler paths and source names into compact bytecode tables.
//!
//! Input IR has final register numbers and IR-position jump targets. Output
//! bytecode owns interned tables and has targets remapped after expansion.
//! For example, Read(local) becomes Move, while Read(indexed) becomes Fetch
//! with a newly appended path-table entry.

use phera_bytecode::{
    CompiledUnit, ConstId, Constant, ConstantKey, Function, FunctionId, Instruction, NameId,
    Parameter, Reg, Symbol, SymbolId, Type, TypeId, TypeMask,
};

use std::collections::{HashMap, HashSet};

use crate::ir;

/// Final table builder. No compiler-only paths escape in instructions.
#[derive(Default)]
pub(crate) struct Tables<'a> {
    unit: CompiledUnit,
    /// The file's top-level functions, which calls reach with `CallDirect`.
    callees: crate::passes::direct_calls::DirectCallees,
    native_functions: Option<&'a crate::NativeFunctions<'a>>,
    /// Where each name, constant and symbol already sits in its table. A
    /// generated file has tens of thousands of each; searching the tables
    /// would make lowering quadratic.
    name_ids: HashMap<String, u32>,
    constant_ids: HashMap<ConstantValue, u32>,
    symbol_ids: HashMap<Symbol, u32>,
    /// The registers of the function being lowered that append in place.
    pub(crate) appending: HashSet<Reg>,
}

/// A literal as a hashable key: floats by their bits, so `-0.0` and `0.0`
/// stay two constants and a NaN is found again.
#[derive(PartialEq, Eq, Hash)]
enum ConstantValue {
    Array(Vec<(ConstantKey, ConstantValue)>),
    Null,
    Bool(bool),
    Int(i64),
    Float(u64),
    Bytes(Vec<u8>),
}

impl ConstantValue {
    fn from_ir(constant: &ir::Constant) -> Self {
        match constant {
            ir::Constant::EmptyArray => Self::Array(vec![]),
            ir::Constant::Array(entries) => Self::Array(
                entries
                    .iter()
                    .map(|(key, value)| (key.clone(), Self::from_ir(value)))
                    .collect(),
            ),
            ir::Constant::Null => Self::Null,
            ir::Constant::Bool(value) => Self::Bool(*value),
            ir::Constant::Int(value) => Self::Int(*value),
            ir::Constant::Float(value) => Self::Float(value.to_bits()),
            ir::Constant::Bytes(value) => Self::Bytes(value.clone()),
        }
    }

    fn to_bytecode(&self) -> Constant {
        match self {
            Self::Array(entries) => Constant::Array(
                entries
                    .iter()
                    .map(|(key, value)| (key.clone(), value.to_bytecode()))
                    .collect(),
            ),
            Self::Null => Constant::Null,
            Self::Bool(value) => Constant::Bool(*value),
            Self::Int(value) => Constant::Int(*value),
            Self::Float(value) => Constant::Float(f64::from_bits(*value)),
            Self::Bytes(value) => Constant::String(value.clone()),
        }
    }
}

pub(crate) fn bytecode_constant(constant: &ir::Constant) -> Constant {
    ConstantValue::from_ir(constant).to_bytecode()
}

impl Tables<'_> {
    pub(crate) fn literal_array(&mut self, values: Vec<Constant>) -> ConstId {
        let index = ConstId(self.unit.constants.len() as u32);
        self.unit.constants.push(Constant::Array(
            values
                .into_iter()
                .map(|value| (phera_bytecode::ConstantKey::Next, value))
                .collect(),
        ));
        index
    }

    /// Intern names in first-use order to keep table indices deterministic.
    pub(crate) fn name(&mut self, name: &str) -> NameId {
        if let Some(&index) = self.name_ids.get(name) {
            return NameId(index);
        }
        let index = self.unit.names.len() as u32;
        self.unit.names.push(name.to_owned());
        self.name_ids.insert(name.to_owned(), index);
        NameId(index)
    }

    /// Recognize literal values without evaluating arbitrary PHP expressions.
    pub(crate) fn constant(&mut self, constant: &ir::Constant) -> ConstId {
        let key = ConstantValue::from_ir(constant);
        if let Some(&index) = self.constant_ids.get(&key) {
            return ConstId(index);
        }
        let index = self.unit.constants.len() as u32;
        self.unit.constants.push(key.to_bytecode());
        self.constant_ids.insert(key, index);
        ConstId(index)
    }

    /// Intern a resolved symbol, folding function names but preserving constant spelling.
    pub(crate) fn symbol(
        &mut self,
        name: &str,
        fallback: Option<String>,
        kind: crate::policies::NameKind,
    ) -> SymbolId {
        let symbol = Symbol {
            name: if kind == crate::policies::NameKind::Function {
                name.to_ascii_lowercase()
            } else {
                name.to_owned()
            },
            fallback: fallback.map(|name| {
                if kind == crate::policies::NameKind::Function {
                    name.to_ascii_lowercase()
                } else {
                    name
                }
            }),
            written: name.to_owned(),
        };
        if let Some(&index) = self.symbol_ids.get(&symbol) {
            return SymbolId(index);
        }
        let index = self.unit.symbols.len() as u32;
        self.symbol_ids.insert(symbol.clone(), index);
        self.unit.symbols.push(symbol);
        SymbolId(index)
    }

    /// Translate a written type to its mask and class-name table entries.
    pub(crate) fn ty(&mut self, display: &str) -> TypeId {
        let mut mask = TypeMask::default();
        let mut classes = Vec::new();
        if display.starts_with('?') {
            mask = TypeMask::NULL;
        }
        for name in display.trim_start_matches('?').split(['|', '&']) {
            let builtin = match name {
                "null" => TypeMask::NULL,
                "false" => TypeMask::FALSE,
                "true" => TypeMask::TRUE,
                "bool" => TypeMask::BOOL,
                "int" => TypeMask::INT,
                "float" => TypeMask::FLOAT,
                "string" => TypeMask::STRING,
                "array" => TypeMask::ARRAY,
                "object" => TypeMask::OBJECT,
                "callable" => TypeMask::CALLABLE,
                "iterable" => TypeMask::ITERABLE,
                "void" => TypeMask::VOID,
                "never" => TypeMask::NEVER,
                "mixed" => TypeMask::MIXED,
                _ => {
                    classes.push(self.name(&name.to_ascii_lowercase()));
                    TypeMask::default()
                }
            };
            mask = mask.union(builtin);
        }
        let index = self.unit.types.len();
        self.unit.types.push(Type {
            mask,
            classes,
            intersection: display.contains('&'),
            display: phera_bytecode::union_in_php_order(display),
        });
        TypeId(index as u32)
    }

    /// Emit a function, translate its jump offsets, then apply operand optimizations.
    fn function(&mut self, source: ir::Function) -> Function {
        let mut function = Function {
            name: source.name,
            definition_line: source.definition_line as u32,
            registers: source.registers as u16 + 1,
            locals: source.locals.iter().map(|name| self.name(name)).collect(),
            parameters: source
                .parameters
                .iter()
                .map(|parameter| Parameter {
                    default_display: parameter.default_display.clone(),
                    name: self.name(&parameter.name),
                    ty: parameter.declaration_type.as_deref().map(|ty| self.ty(ty)),
                    by_reference: parameter.by_reference,
                    variadic: parameter.variadic,
                    has_default: parameter.has_default,
                    line: parameter.line as u32,
                })
                .collect(),
            captures: source.captures as u16,
            argument_layout: if source
                .parameters
                .last()
                .is_some_and(|parameter| parameter.variadic)
            {
                phera_bytecode::ArgumentLayout::Variadic
            } else {
                phera_bytecode::ArgumentLayout::Fixed
            },
            returns_reference: source.returns_reference,
            is_generator: source.is_generator,
            return_type: source.return_type.as_deref().map(|ty| self.ty(ty)),
            dynamic_scope: source.dynamic_scope,
            strict_types: source.strict_types,
            ..Function::default()
        };
        let scratch = Reg(source.registers as u16);
        self.appending = crate::passes::lowering::appending_registers(&source.instructions);
        let mut offsets = Vec::new();
        for (index, instruction) in source.instructions.into_iter().enumerate() {
            offsets.push(function.instructions.len() as u32);
            self.instruction(&mut function, instruction, &source.constants, scratch);
            let line = source.lines.get(index).copied().unwrap_or(1) as u32;
            function.lines.resize(function.instructions.len(), line);
        }
        offsets.push(function.instructions.len() as u32);
        // Prologue targets are already final. Source jumps still name IR positions.
        for instruction in &mut function.instructions {
            let target = match instruction {
                Instruction::FinallyCall { target, .. }
                | Instruction::ReceiveDefault { passed: target, .. }
                | Instruction::BindStatic {
                    initialized: target,
                    ..
                }
                | Instruction::Jump { target }
                | Instruction::JumpIf { target, .. }
                | Instruction::JumpIfNot { target, .. }
                | Instruction::JumpIfNull { target, .. }
                | Instruction::JumpIfNotNull { target, .. }
                | Instruction::GuardBuiltin { call: target, .. }
                | Instruction::BinaryIntBranch { target, .. }
                | Instruction::BinaryIntBranchIf { target, .. }
                | Instruction::BinaryBranch { target, .. }
                | Instruction::BinaryBranchIf { target, .. }
                | Instruction::InstanceOfBranch { target, .. }
                | Instruction::InstanceOfBranchIf { target, .. }
                | Instruction::DynamicInstanceOfBranch { target, .. }
                | Instruction::DynamicInstanceOfBranchIf { target, .. }
                | Instruction::IterNext { end: target, .. }
                | Instruction::IterNextKeyed { end: target, .. } => Some(target),
                _ => None,
            };
            if let Some(target) = target {
                target.0 = offsets.get(target.index()).copied().unwrap_or(target.0);
            }
        }
        function.handlers = source
            .handlers
            .into_iter()
            .map(|mut handler| {
                handler.start.0 = offsets[handler.start.index()];
                handler.end.0 = offsets[handler.end.index()];
                handler.catch = handler
                    .catch
                    .map(|target| phera_bytecode::Target(offsets[target.index()]));
                handler.finally = handler
                    .finally
                    .map(|target| phera_bytecode::Target(offsets[target.index()]));
                // `$typed = &$other` that throws leaves the reference here.
                let binds = |instruction: &Instruction| matches!(instruction, Instruction::BindReference { src, .. } if *src == scratch);
                if (handler.start.index()..handler.end.index()).any(|index| {
                    function.instructions.get(index).is_some_and(binds)
                }) {
                    handler.cleanup.push(scratch);
                }
                handler
            })
            .collect();
        function.observes_arguments =
            function
                .instructions
                .iter()
                .any(|instruction| match instruction {
                    Instruction::InitDynamicCall { .. } | Instruction::InitUserCallback { .. } => {
                        true
                    }
                    Instruction::BuiltinFrame {
                        op:
                            phera_bytecode::BuiltinFrame::ArgumentCount
                            | phera_bytecode::BuiltinFrame::ArgumentsFrom(_),
                        ..
                    } => true,
                    Instruction::InitCall { function } => self
                        .unit
                        .symbols
                        .get(function.index())
                        .is_some_and(|symbol| {
                            [Some(symbol.name.as_str()), symbol.fallback.as_deref()]
                                .into_iter()
                                .flatten()
                                .any(|name| {
                                    matches!(
                                        name.rsplit('\\').next(),
                                        Some(
                                            "func_get_args"
                                                | "func_get_arg"
                                                | "func_num_args"
                                                | "call_user_func"
                                                | "call_user_func_array"
                                        )
                                    )
                                })
                        }),
                    _ => false,
                });
        let areas = crate::passes::direct_calls::rewrite(
            &mut function,
            &crate::passes::direct_calls::Names {
                symbols: &self.unit.symbols,
                names: &self.unit.names,
                callees: &self.callees,
                native_functions: self.native_functions,
            },
            &mut self.unit.constants,
        );
        crate::passes::optimize::optimize(&mut function);
        if let Some(areas) = areas
            && crate::passes::direct_calls::write_arguments_in_place(&mut function, areas)
        {
            // Removes the moves that became `Nop`.
            crate::passes::optimize::optimize(&mut function);
        }
        crate::passes::callee_operands::rewrite(&mut function, &source.reference_captures);
        crate::passes::clear_flow::elide(
            &mut function,
            &self.unit.constants,
            &self.unit.types,
            &self.unit.symbols,
        );
        // Last: the passes above never see `CallMethod`, whose site table
        // reads the argument registers.
        crate::passes::method_calls::rewrite(&mut function);
        // Then the temporaries read once and cleared are taken.
        crate::passes::takes::rewrite(&mut function);
        // Then the values only assigned to a variable are computed into it.
        crate::passes::direct_destinations::rewrite(&mut function);
        use_immediate_literals(&mut function, &self.unit.constants);
        // A binding uses the scratch register explicitly. A comparison branch
        // uses the last register implicitly on its VM fallback. Direct calls
        // can also name the end of the window, even for zero arguments.
        if areas.is_none()
            && !function.instructions.iter().any(|op| {
                matches!(
                    op,
                    Instruction::BindReference { .. }
                        | Instruction::BinaryBranch { .. }
                        | Instruction::BinaryBranchIf { .. }
                )
            })
        {
            let mut needed = function.locals.len().max(function.parameters.len());
            for instruction in function.instructions.iter() {
                let (mut r_max, mut w_max) = (0usize, 0usize);
                crate::passes::operand_regs::visit(
                    &function,
                    *instruction,
                    |reg| r_max = r_max.max(reg.index() + 1),
                    |reg| w_max = w_max.max(reg.index() + 1),
                );
                needed = needed.max(r_max).max(w_max);
            }
            for handler in &function.handlers {
                for reg in &handler.cleanup {
                    needed = needed.max(reg.index() + 1);
                }
            }
            // The methods of an `Iterator` return to the `foreach` that calls
            // them, into the last register, which no other instruction may
            // use then (`phera_vm::iterator_objects`).
            if function
                .instructions
                .iter()
                .any(|op| matches!(op, Instruction::IterStart { .. }))
            {
                needed += 1;
            }
            if let Ok(needed) = u16::try_from(needed)
                && needed < function.registers
            {
                function.registers = needed;
            }
        }
        // Finish operand rewrites before laying out guarded calls.
        crate::passes::clear_sets::merge(&mut function);
        if phera_bytecode::SPLIT_BUILTIN_FALLBACKS {
            crate::passes::guard_layout::split(&mut function);
        }
        function
    }
}

/// Embed scalars such as the `null` in `return null;` in their load instructions.
/// Run after the takes pass so that readers can still absorb table-backed operands.
fn use_immediate_literals(function: &mut Function, constants: &[Constant]) {
    for instruction in function.instructions.iter_mut() {
        let Instruction::LoadConst { dst, constant } = *instruction else {
            continue;
        };
        *instruction = match constants[constant.index()] {
            Constant::Null => Instruction::LoadNull { dst },
            Constant::Bool(value) => Instruction::LoadBool { dst, value },
            Constant::Int(value) if let Ok(value) = i32::try_from(value) => {
                Instruction::LoadInt { dst, value }
            }
            _ => continue,
        };
    }
}

/// The functions a file declares at its top level, which exist before any of
/// its code runs, with what a direct call to them needs to know.
fn direct_callees(source: &ir::CompiledUnit) -> crate::passes::direct_calls::DirectCallees {
    source
        .hoisted
        .iter()
        .filter_map(|&index| {
            let function = source.functions.get(index)?;
            let callee = crate::passes::direct_calls::DirectCallee {
                function: FunctionId(index as u32),
                parameters: function
                    .parameters
                    .iter()
                    .map(|parameter| parameter.name.clone())
                    .collect(),
                needs_general_call: function
                    .parameters
                    .iter()
                    .any(|parameter| parameter.variadic || parameter.by_reference),
            };
            Some((function.name.to_ascii_lowercase(), callee))
        })
        .collect()
}

/// Intern all file tables once compilation has completed.
pub(crate) fn lower(
    source: ir::CompiledUnit,
    native_functions: Option<&crate::NativeFunctions<'_>>,
) -> CompiledUnit {
    let mut tables = Tables {
        callees: direct_callees(&source),
        native_functions,
        ..Tables::default()
    };
    tables.unit.file = source.file;
    tables.unit.reflection_initializers = source.reflection_initializers;
    tables.unit.reflection_source = source.reflection_source;
    tables.unit.constant_metadata = source.constant_metadata;
    tables.unit.has_link_attributes = source.has_link_attributes;
    tables.unit.declaration_warnings = source.declaration_warnings;
    tables.unit.main = tables.function(source.main);
    tables.unit.functions = source
        .functions
        .into_iter()
        .map(|mut function| {
            tables
                .unit
                .function_metadata
                .push(std::mem::take(&mut function.metadata));
            tables.function(function)
        })
        .collect();
    tables.unit.hoisted = source
        .hoisted
        .into_iter()
        .map(|index| FunctionId(index as u32))
        .collect();
    tables.unit.classes = source
        .classes
        .into_iter()
        .map(|declaration| phera_bytecode::ClassDeclaration {
            metadata: declaration.metadata,
            line: declaration.line,
            name: declaration.name,
            parent: declaration
                .parent
                .map(|name| tables.symbol(&name, None, crate::policies::NameKind::Class)),
            interfaces: declaration
                .interfaces
                .into_iter()
                .map(|name| tables.symbol(&name, None, crate::policies::NameKind::Class))
                .collect(),
            kind: declaration.kind,
            is_abstract: declaration.is_abstract,
            is_final: declaration.is_final,
            is_readonly: declaration.is_readonly,
            allows_dynamic_properties: declaration.allows_dynamic_properties,
            traits: declaration.traits,
            enum_backing: declaration.enum_backing,
            enum_cases: declaration
                .enum_cases
                .into_iter()
                .map(|(name, backing, metadata)| phera_bytecode::EnumCase {
                    metadata,
                    name: tables.name(&name),
                    backing: backing.map(|index| FunctionId(index as u32)),
                })
                .collect(),
            constants: declaration
                .constants
                .into_iter()
                .map(|constant| phera_bytecode::ClassConstant {
                    metadata: constant.metadata,
                    name: tables.name(&constant.name),
                    visibility: constant.visibility,
                    is_final: constant.is_final,
                    initializer: FunctionId(constant.initializer as u32),
                    ty: constant.ty.map(|name| tables.ty(&name)),
                })
                .collect(),
            properties: declaration
                .properties
                .into_iter()
                .map(|property| phera_bytecode::PropertyDeclaration {
                    metadata: property.metadata,
                    promoted: property.promoted,
                    set_visibility: property.set_visibility,
                    is_final: property.is_final,
                    name: tables.name(&property.name),
                    visibility: property.visibility,
                    is_static: property.is_static,
                    is_readonly: property.is_readonly,
                    ty: property.ty.map(|name| tables.ty(&name)),
                    hooks: property.hooks.map(|hooks| {
                        let lower_hook = |hook: phera_bytecode::PropertyHook<usize>| {
                            phera_bytecode::PropertyHook {
                                function: FunctionId(hook.function as u32),
                                is_abstract: hook.is_abstract,
                                is_final: hook.is_final,
                            }
                        };
                        Box::new(phera_bytecode::PropertyHooks {
                            get: hooks.get.map(lower_hook),
                            set: hooks.set.map(lower_hook),
                            is_virtual: hooks.is_virtual,
                        })
                    }),
                    default: property.default.map(|index| {
                        phera_bytecode::Initializer::Function(FunctionId(index as u32))
                    }),
                })
                .collect(),
            methods: declaration
                .methods
                .into_iter()
                .map(|method| phera_bytecode::MethodDeclaration {
                    name: tables.name(&method.name),
                    function: FunctionId(method.function as u32),
                    visibility: method.visibility,
                    is_static: method.is_static,
                    is_abstract: method.is_abstract,
                    is_final: method.is_final,
                })
                .collect(),
        })
        .collect();
    tables.unit.hoisted_classes = source
        .hoisted_classes
        .into_iter()
        .map(|index| phera_bytecode::ClassId(index as u32))
        .collect();
    tables.unit
}
