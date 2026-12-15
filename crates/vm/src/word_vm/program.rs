//! Linking a compiled file for the word VM.
//!
//! [`phera_compiler::lower_word_unit`] fuses the instructions into 8-byte
//! words whose jump targets are still source positions. Linking turns those
//! into word positions once, so that a taken jump is an assignment, and lays
//! out the facts a call needs (parameter masks, register counts) next to each
//! other.
//!
//! What this engine does not implement is refused here, before the program
//! has any effect: [`Unsupported`] names the feature, and the caller runs the
//! file in the general VM.

use phera_bytecode::{
    ArgumentLayout, CallResult, ClassKind, CompiledUnit, Function, Instruction, PathBase, Reg,
    SymbolId, Target, TypeId, TypeMask, WordFunction, WordOp, WordOpcode as W,
};

use super::frameless::{FramelessFn, HostFunction, WordHost};
use super::val::WordVal;

/// A feature of the file that this engine does not implement.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Unsupported(pub String);

impl std::fmt::Display for Unsupported {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "the word VM does not support {}", self.0)
    }
}

impl std::error::Error for Unsupported {}

type Admission = Result<(), Unsupported>;

fn refuse(feature: impl Into<String>) -> Admission {
    Err(Unsupported(feature.into()))
}

/// A `try` block, in word positions.
#[derive(Debug, Clone)]
pub struct LinkedHandler {
    pub start: u32,
    pub end: u32,
    pub catch: Option<u32>,
    pub finally: Option<u32>,
    /// The last word of the `finally` block.
    pub finally_end: u32,
    /// The register with the exception, or with where `finally` returns to.
    pub exception: u16,
    pub cleanup: Box<[u16]>,
}

/// What a function that takes no arguments does, as far as a caller can do
/// the same without a frame.
#[derive(Clone, Copy)]
pub enum Body {
    /// Anything else: it has to run.
    Code,
    /// `return 5;`, `return true;` and an empty body.
    Word(WordVal),
    /// `return 'text';`, by the number of the literal.
    Constant(u32),
    /// `return $this->name;`. Its first word knows the slot.
    Property,
}

impl Body {
    fn of(ops: &[WordOp]) -> Self {
        let is = |op: &WordOp, opcode: W| op.op == opcode as u8;
        match ops {
            [first, ..] if is(first, W::ReturnInt) => Self::Word(WordVal::small(first.imm)),
            [first, ..] if is(first, W::ReturnBool) => Self::Word(WordVal::bool(first.a != 0)),
            [first, ..] if is(first, W::ReturnNull) => Self::Word(WordVal::NULL),
            [first, ..] if is(first, W::ReturnConst) => Self::Constant(first.imm as u32),
            [first, second, ..]
                if is(first, W::FetchPropThis) && is(second, W::Return) && first.a == second.a =>
            {
                Self::Property
            }
            _ => Self::Code,
        }
    }
}

/// A function as the interpreter enters it.
pub struct LinkedFunction<'p> {
    pub source: &'p Function,
    pub word: WordFunction<'p>,
    pub handlers: Box<[LinkedHandler]>,
    /// Where this function's inline caches start: word `i` has the cache
    /// `first_cache + i`.
    pub first_cache: u32,
    /// Where its `static` variables start.
    pub first_static: u32,
    pub registers: u32,
    pub locals: u32,
    pub parameters: u32,
    pub required: u32,
    /// The types each parameter takes without a conversion or class lookup;
    /// `ANY` when it has none declared.
    pub masks: Box<[TypeMask]>,
    /// The same for the return value.
    pub returns: TypeMask,
    pub body: Body,
    /// Whether arguments are only checked against `masks`: no variadic, no
    /// reference, no captures, at most 64 registers.
    pub simple: bool,
}

/// Accepts every value, also those without a type bit of their own.
pub const ANY: TypeMask = TypeMask(u16::MAX);

/// A compiled file with everything resolved that does not depend on what the
/// program does.
pub struct Program<'p> {
    pub unit: &'p CompiledUnit,
    pub functions: Box<[LinkedFunction<'p>]>,
    /// The kernels behind `CallFramelessNative`, by the index in the word.
    pub kernels: Box<[(SymbolId, FramelessFn)]>,
    /// The host's function for each symbol that can only mean one.
    pub natives: Box<[Option<HostFunction>]>,
    /// Counts definitions of namespaced functions. The fused calls above are
    /// valid for one value of it; a program whose own functions could shadow
    /// a built-in keeps the guard at those calls instead.
    pub namespace_epoch: u64,
    pub caches: usize,
    pub statics: usize,
    pub host: &'p dyn WordHost,
}

impl<'p> Program<'p> {
    pub fn link(unit: &'p CompiledUnit, host: &'p dyn WordHost) -> Result<Self, Unsupported> {
        admit(unit)?;
        let mut kernels = Vec::new();
        let mut builtins = Vec::new();
        let natives: Box<[Option<HostFunction>]> = (0..)
            .zip(&unit.symbols)
            .map(|(id, symbol)| {
                let global = symbol.fallback.as_ref().unwrap_or(&symbol.name);
                // Includes and `eval` are refused, so the file's own
                // functions are the only ones that can take the name.
                let shadowed = unit
                    .functions
                    .iter()
                    .any(|function| function.name.eq_ignore_ascii_case(&symbol.name));
                if shadowed {
                    return None;
                }
                let function = host.function(&global.to_ascii_lowercase())?;
                let id = SymbolId(id);
                builtins.push(id);
                if let Some(kernel) = function.kernel {
                    kernels.push((id, kernel));
                }
                Some(function)
            })
            .collect();
        let symbols: Vec<SymbolId> = kernels.iter().map(|&(symbol, _)| symbol).collect();
        let mut lowered = phera_compiler::lower_word_unit(unit, 0, &symbols, &builtins);
        for function in &mut lowered.functions {
            refuse_surplus_arguments(function, &symbols, &natives);
        }
        let sources = std::iter::once(&unit.main).chain(&unit.functions);
        let mut caches = 0;
        let mut statics = 0;
        let mut functions = Vec::with_capacity(lowered.functions.len());
        for (source, word) in sources.zip(lowered.functions) {
            let function = link_function(unit, source, word, caches, statics)?;
            caches += function.word.ops.len() as u32;
            statics += source.statics.len() as u32;
            functions.push(function);
        }
        Ok(Self {
            unit,
            functions: functions.into(),
            kernels: kernels.into(),
            natives,
            namespace_epoch: 0,
            caches: caches as usize,
            statics: statics as usize,
            host,
        })
    }

    pub fn name(&self, name: phera_bytecode::NameId) -> &'p str {
        &self.unit.names[name.index()]
    }
}

fn link_function<'p>(
    unit: &CompiledUnit,
    source: &'p Function,
    mut word: WordFunction<'p>,
    first_cache: u32,
    first_static: u32,
) -> Result<LinkedFunction<'p>, Unsupported> {
    let broken = || Unsupported(format!("the jumps of {}", source.name));
    let at = |target: Target| word.word_pc(target).map(|position| position as u32);
    let end_of_finally = |from: u32, state: Reg| {
        let returns =
            |op: &WordOp| op.decode(&word.aux) == Some(Instruction::FinallyReturn { state });
        let length = word.ops[from as usize..].iter().position(returns);
        length.map_or(u32::MAX, |length| from + length as u32)
    };
    let handlers = source
        .handlers
        .iter()
        .map(|handler| {
            let finally = handler
                .finally
                .map(at)
                .map_or(Some(None), |at| at.map(Some))?;
            Some(LinkedHandler {
                start: at(handler.start)?,
                end: at(handler.end)?,
                catch: handler
                    .catch
                    .map(at)
                    .map_or(Some(None), |at| at.map(Some))?,
                finally,
                finally_end: finally.map_or(0, |from| end_of_finally(from, handler.exception)),
                exception: handler.exception.0,
                cleanup: handler.cleanup.iter().map(|register| register.0).collect(),
            })
        })
        .collect::<Option<_>>()
        .ok_or_else(broken)?;
    let (ops, aux) = resolve_jumps(&word).ok_or_else(broken)?;
    word.ops = ops;
    word.aux = aux;
    let mask_of = |ty: Option<TypeId>| match ty {
        None => ANY,
        Some(ty) if unit.types[ty.index()].mask == TypeMask::MIXED => ANY,
        Some(ty) => {
            let mask = unit.types[ty.index()].mask;
            if mask.intersects(TypeMask::VOID) {
                mask.union(TypeMask::NULL)
            } else {
                mask
            }
        }
    };
    let masks: Box<[TypeMask]> = source.parameters.iter().map(|p| mask_of(p.ty)).collect();
    let required = source
        .parameters
        .iter()
        .rposition(|parameter| !parameter.has_default && !parameter.variadic)
        .map_or(0, |last| last as u32 + 1);
    let simple = source.argument_layout == ArgumentLayout::Fixed
        && source.registers <= 64
        && source.captures == 0
        && source.parameters.iter().all(|p| !p.by_reference);
    Ok(LinkedFunction {
        handlers,
        first_cache,
        first_static,
        registers: source.registers.into(),
        locals: source.locals.len() as u32,
        parameters: masks.len() as u32,
        required,
        masks,
        returns: mask_of(source.return_type),
        body: if simple && required == 0 {
            Body::of(&word.ops)
        } else {
            Body::Code
        },
        simple,
        source,
        word,
    })
}

/// Takes a call with more arguments than the built-in has parameters away
/// from its kernel, which would not notice them. The general call throws.
fn refuse_surplus_arguments(
    word: &mut WordFunction<'_>,
    kernels: &[SymbolId],
    natives: &[Option<HostFunction>],
) {
    let mut aux = Vec::new();
    for op in &mut word.ops {
        let Some(count) = op
            .op
            .checked_sub(W::CallFramelessNative0 as u8)
            .filter(|count| *count <= 3)
        else {
            continue;
        };
        let function = kernels[op.imm as usize];
        let takes = natives[function.index()].map_or(0, |native| native.parameters);
        if u32::from(count) > takes {
            if aux.is_empty() {
                aux = word.aux.to_vec();
            }
            *op = WordOp::encode(
                Instruction::CallNativeDirect {
                    function,
                    args: Reg(op.b.into()),
                    count: count.into(),
                    dst: Reg(op.a.into()),
                    result: if op.c == CallResult::Used as u8 {
                        CallResult::Used
                    } else {
                        CallResult::Discarded
                    },
                },
                &mut aux,
            );
        }
    }
    if !aux.is_empty() {
        word.aux = aux.into();
    }
}

type Code = (Box<[WordOp]>, Box<[Instruction]>);

/// The words with every target rewritten to a word position. Several source
/// instructions make one word, so a target never grows and always still fits
/// the field it came from.
fn resolve_jumps(word: &WordFunction<'_>) -> Option<Code> {
    let at = |target: u32| word.word_pc(Target(target)).map(|at| at as u32);
    let mut aux = Vec::new();
    let mut ops = Vec::with_capacity(word.ops.len());
    for &op in &word.ops {
        if let Some(instruction) = op.decode(&word.aux) {
            let mut missing = false;
            let instruction = map_targets(instruction, |target| {
                Target(at(target.0).unwrap_or_else(|| {
                    missing = true;
                    0
                }))
            });
            if missing {
                return None;
            }
            ops.push(WordOp::encode(instruction, &mut aux));
            continue;
        }
        let mut op = op;
        let imm = op.imm as u32;
        if op.op == W::FetchBranchNull as u8 || op.op == W::FetchBranchNotNull as u8 {
            op.imm = (imm & 0xFFFF | at(imm >> 16)? << 16) as i32;
        } else if [W::IdentConstBranch, W::NotIdentConstBranch, W::CmpIntBranch]
            .iter()
            .any(|&compare| op.op == compare as u8)
        {
            op.imm = if op.c & 128 != 0 {
                // The form with a third operation: an 8-bit target, and the
                // register of the condition above it.
                (imm & 0xFF00_FFFF | at(imm >> 16 & 0xFF)? << 16) as i32
            } else {
                (imm & 0xFFFF | at(imm >> 16)? << 16) as i32
            };
        }
        ops.push(op);
    }
    Some((ops.into(), aux.into()))
}

/// The instruction with every jump target replaced.
fn map_targets(mut instruction: Instruction, mut map: impl FnMut(Target) -> Target) -> Instruction {
    use Instruction as I;
    match &mut instruction {
        I::BinaryBranch { target, .. }
        | I::BinaryBranchIf { target, .. }
        | I::BinaryIntBranch { target, .. }
        | I::BinaryIntBranchIf { target, .. }
        | I::IncLocalJump { target, .. }
        | I::Jump { target }
        | I::JumpIf { target, .. }
        | I::JumpIfNot { target, .. }
        | I::JumpIfNull { target, .. }
        | I::JumpIfNotNull { target, .. }
        | I::InstanceOfBranch { target, .. }
        | I::InstanceOfBranchIf { target, .. }
        | I::DynamicInstanceOfBranch { target, .. }
        | I::DynamicInstanceOfBranchIf { target, .. }
        | I::FinallyCall { target, .. }
        | I::GuardBuiltin { call: target, .. }
        | I::ReceiveDefault { passed: target, .. }
        | I::BindStatic {
            initialized: target,
            ..
        }
        | I::IterNext { end: target, .. }
        | I::IterNextKeyed { end: target, .. }
        | I::IterStart { end: target, .. }
        | I::IterStartReference { end: target, .. } => *target = map(*target),
        _ => {}
    }
    instruction
}

/// Refuses a file that uses something this engine does not implement.
fn admit(unit: &CompiledUnit) -> Admission {
    for class in &unit.classes {
        if matches!(class.kind, ClassKind::Trait | ClassKind::Enum) || !class.traits.is_empty() {
            return refuse("traits and enums");
        }
        if class
            .properties
            .iter()
            .any(|property| property.hooks.is_some())
        {
            return refuse("property hooks");
        }
    }
    if unit.symbols.len() > 1 << 23 {
        return refuse("more than eight million symbols");
    }
    let parameters = unit
        .function_metadata
        .iter()
        .flat_map(|function| &function.parameters);
    for attribute in parameters.flat_map(|parameter| &parameter.attributes) {
        if attribute.name.eq_ignore_ascii_case("SensitiveParameter") {
            return refuse("#[SensitiveParameter]");
        }
    }
    for function in std::iter::once(&unit.main).chain(&unit.functions) {
        if function.is_generator {
            return refuse("generators");
        }
        if function
            .paths
            .iter()
            .any(|path| matches!(path.base, PathBase::Globals))
        {
            return refuse("$GLOBALS");
        }
        for instruction in function.instructions.iter() {
            admit_instruction(instruction)?;
        }
    }
    Ok(())
}

fn admit_instruction(instruction: &Instruction) -> Admission {
    use Instruction as I;
    match instruction {
        I::GeneratorStart | I::Yield { .. } | I::YieldFrom { .. } | I::GeneratorReturn { .. } => {
            refuse("generators")
        }
        I::Include { .. } => refuse("include and require"),
        I::Eval { .. } => refuse("eval"),
        I::AttributeDiagnostics => refuse("attributes with diagnostics"),
        _ => Ok(()),
    }
}
