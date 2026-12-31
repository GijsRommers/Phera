//! Pure default-value functions reuse scalar bytecode semantics without invoking PHP callbacks.

use crate::{
    Vm,
    classes::shared_values::{Sources, read_into},
    code_table::FunctionIndex,
};
use phera_bytecode::{CastKind, Instruction, Reg};
use phera_extension_api::{Context, NativeError, NativeResult, PropertyPurpose};
use phera_value::Shared;
use phera_value::{ArrayKey, Value};
use std::rc::Rc;

/// Trait property defaults may consult constants from the class still being linked.
pub(crate) struct InitializerClass {
    pub(crate) name: String,
    pub(crate) constants: foldhash::HashMap<String, Rc<crate::classes::LinkedConstant>>,
}

pub(crate) struct InitializerFrame {
    reference: FunctionIndex,
    pub(crate) scope: String,
    slots: crate::calls::registers::Registers,
    position: usize,
    prepared: Option<crate::calls::call_state::Callee>,
    diagnostics: phera_value::CollectDiagnostics,
    relative_names: std::collections::HashMap<Reg, phera_bytecode::SymbolId>,
    /// What the expression read so far, or `None` once that included
    /// something of this request alone.
    pub(crate) sources: Option<Sources>,
}

pub(crate) enum InitializerStep {
    Done(Value),
    Read(crate::initializer_tasks::ConstantLookup, Reg),
}

impl InitializerFrame {
    pub(crate) fn new(
        code: &crate::code_table::CodeTable,
        reference: FunctionIndex,
        scope: String,
    ) -> Self {
        let registers = code.function(reference).registers;
        Self {
            reference,
            scope,
            slots: {
                let mut slots = crate::calls::registers::Registers::new();
                slots.grow_to(usize::from(registers));
                slots
            },
            position: 0,
            prepared: None,
            diagnostics: phera_value::CollectDiagnostics::default(),
            relative_names: std::collections::HashMap::new(),
            sources: Some(Sources::default()),
        }
    }

    pub(crate) fn store(&mut self, destination: Reg, value: Value) {
        if let Some(slot) = self.slots.slot_mut_at(destination.index()) {
            *slot = Some(value);
        }
    }
}

fn unpack_error() -> NativeError {
    NativeError::error("Only arrays can be unpacked in constant expression")
}

impl Vm {
    /// Omitted parameter defaults execute in the callee's register window.
    /// Only their ReceiveDefault range has constant-expression unpack rules.
    /// Static locals and the rest of the body allow Traversable as usual.
    #[cold]
    pub(crate) fn check_default_unpack(&self) -> Result<(), NativeError> {
        if let Some(frame) = self.current() {
            // The slow dispatcher has already advanced past ArraySpread.
            let ip = frame.ip();
            let code = &frame.function().instructions;
            let mut start = usize::from(matches!(
                code.first(),
                Some(Instruction::AttributeDiagnostics)
            ));
            while let Some(Instruction::ReceiveDefault { passed, .. }) = code.get(start)
                && passed.index() > start
            {
                if ip <= passed.index() {
                    return Err(unpack_error());
                }
                start = passed.index();
            }
        }
        Ok(())
    }

    /// Initializers have private registers and cannot mutate the caller's locals.
    pub(crate) fn evaluate_initializer(
        &mut self,
        reference: &FunctionIndex,
        scope: &str,
    ) -> NativeResult {
        let evaluated = self.run_initializer(
            crate::initializer_tasks::InitializerTask::Expression(*reference, scope.to_owned()),
        )?;
        Ok(evaluated.value)
    }

    /// Evaluate until the expression returns or needs another class constant.
    pub(crate) fn advance_initializer(
        &mut self,
        frame: &mut InitializerFrame,
    ) -> Result<InitializerStep, NativeError> {
        let InitializerFrame {
            reference,
            scope,
            slots,
            position,
            prepared,
            diagnostics,
            relative_names,
            sources,
        } = frame;
        let unit = self.code.unit(*reference).clone();
        let function = crate::code_table::body(&unit, self.code.local(*reference));
        while let Some(instruction) = function.instructions.get(*position).copied() {
            // Publish conversions before a subsequent lookup or spread can fail.
            // A warning must never disappear into the shared initializer cache.
            if !diagnostics.entries.is_empty() {
                *sources = None;
                self.diagnostics_flush_reuse(diagnostics);
            }
            *position += 1;
            if crate::fast::scalar_step::<false, _>(&instruction, &mut slots.tail_mut(0), position)
                == crate::fast::ScalarStep::Complete
            {
                continue;
            }
            match self.initializer_callable(instruction, reference, scope, prepared, slots)? {
                crate::closure_initializers::InitializerCallable::Prepared => {
                    *sources = None;
                    continue;
                }
                crate::closure_initializers::InitializerCallable::Value(destination, value) => {
                    *sources = None;
                    if let Some(slot) = slots.slot_mut_at(destination.index()) {
                        *slot = Some(value);
                    }
                    continue;
                }
                crate::closure_initializers::InitializerCallable::Unrelated => {}
            }
            let (destination, value) = match instruction {
                Instruction::LoadConst { dst, constant } => (
                    dst,
                    crate::unit_caches::value(&unit.constants[constant.index()]),
                ),
                Instruction::FetchClassName { dst, class } => {
                    let symbol = class;
                    let name = &unit.symbols[symbol.index()].written;
                    relative_names.remove(&dst);
                    if matches!(name.as_str(), "self" | "parent" | "static") {
                        relative_names.insert(dst, symbol);
                    }
                    let name = match name.as_str() {
                        "self" | "static" | phera_bytecode::TRAIT_CLASS_NAME => scope.clone(),
                        "parent" => self
                            .classes
                            .get(scope)
                            .and_then(|class| class.parent.clone())
                            .map(|parent| parent.name.clone())
                            .ok_or_else(|| NativeError::error("Cannot access parent"))?,
                        _ => name.clone(),
                    };
                    (dst, Value::from(name))
                }
                Instruction::FetchNamedClassConstant { dst, class, name } => {
                    let linked = self
                        .code
                        .unit_symbol_class(*reference, class, &self.classes);
                    let key = self.code.unit_prop_key(*reference, name);
                    if let Some(linked) = linked
                        && let Some(value) = self.ready_linked_constant(linked, key)
                    {
                        let written = &unit.symbols[class.index()].written;
                        let read = self.ready_sources(linked, written, key);
                        read_into(sources, read.as_ref(), scope);
                        slots.put(dst.index(), value);
                        continue;
                    }
                    let lookup = crate::initializer_tasks::ConstantLookup {
                        class: unit.symbols[class.index()].written.clone(),
                        name: unit.names[name.index()].clone(),
                        spelling: None,
                        access: crate::class_constants::ConstantAccess::Read,
                    };
                    return Ok(InitializerStep::Read(lookup, dst));
                }
                Instruction::FetchClassConstant { dst, class, name } => {
                    let key = self.code.unit_prop_key(*reference, name);
                    let name = &unit.names[name.index()];
                    if name.eq_ignore_ascii_case("class")
                        && let Value::Object(object) = slot(slots, class)
                    {
                        (dst, Value::from(object.class.name()))
                    } else if let Some((value, read)) =
                        self.ready_constant_of(&slot(slots, class), key)
                    {
                        read_into(sources, read.as_ref(), scope);
                        relative_names.remove(&class);
                        (dst, value)
                    } else {
                        let lookup = make_lookup(
                            &unit,
                            relative_names,
                            class,
                            slot(slots, class),
                            name.clone(),
                        )?;
                        return Ok(InitializerStep::Read(lookup, dst));
                    }
                }
                Instruction::FetchDynamicClassConstant { dst, class, name } => {
                    let name = crate::class_constants::constant_name(slot(slots, name))?;
                    let lookup =
                        make_lookup(&unit, relative_names, class, slot(slots, class), name)?;
                    return Ok(InitializerStep::Read(lookup, dst));
                }
                Instruction::FetchConstant { dst, constant } => {
                    if let Some(read) = sources
                        && !self
                            .constants
                            .read_native(&unit.symbols[constant.index()], read)
                    {
                        *sources = None;
                    }
                    (dst, self.fetch_global_constant(unit.clone(), constant)?)
                }
                Instruction::Fetch { dst, path, .. }
                | Instruction::FetchIndex { dst, path, .. }
                | Instruction::FetchProp { dst, path, .. } => {
                    // It may report a missing offset or property.
                    *sources = None;
                    let path = &function.paths[path.index()];
                    (dst, self.initializer_path(&unit, path, slots)?)
                }
                Instruction::Binary {
                    dst,
                    op: operator,
                    lhs: left,
                    rhs: right,
                } => (
                    dst,
                    crate::ops::binary(
                        operator,
                        &slot(slots, left),
                        &slot(slots, right),
                        diagnostics,
                    )?,
                ),
                // `'a' . self::B . 'c'` appends to its own left operand.
                Instruction::AssignOp {
                    op: operator,
                    local,
                    src,
                }
                | Instruction::AssignOpTake {
                    op: operator,
                    local,
                    src,
                } => (
                    local,
                    crate::ops::binary(
                        operator,
                        &slot(slots, local),
                        &slot(slots, src),
                        diagnostics,
                    )?,
                ),
                Instruction::BinaryInt {
                    dst,
                    op: operator,
                    lhs: left,
                    rhs: right,
                } => (
                    dst,
                    crate::ops::binary(
                        operator,
                        &slot(slots, left),
                        &Value::Int(right.into()),
                        diagnostics,
                    )?,
                ),
                // A ternary spread source can branch on values outside
                // the integer and identity cases handled by scalar_step.
                Instruction::BinaryBranch {
                    op,
                    lhs,
                    rhs,
                    target,
                }
                | Instruction::BinaryBranchIf {
                    op,
                    lhs,
                    rhs,
                    target,
                } => {
                    let result =
                        crate::ops::binary(op, &slot(slots, lhs), &slot(slots, rhs), diagnostics)?;
                    if phera_value::to_bool(&result)
                        == matches!(instruction, Instruction::BinaryBranchIf { .. })
                    {
                        *position = target.index();
                    }
                    continue;
                }
                Instruction::BinaryIntBranch {
                    op,
                    lhs,
                    rhs,
                    target,
                }
                | Instruction::BinaryIntBranchIf {
                    op,
                    lhs,
                    rhs,
                    target,
                } => {
                    let result = crate::ops::binary(
                        op,
                        &slot(slots, lhs),
                        &Value::Int(rhs.into()),
                        diagnostics,
                    )?;
                    if phera_value::to_bool(&result)
                        == matches!(instruction, Instruction::BinaryIntBranchIf { .. })
                    {
                        *position = target.index();
                    }
                    continue;
                }
                Instruction::Cast { to, dst, src } => {
                    let value = slot(slots, src);
                    let result = match to {
                        CastKind::Bool => {
                            Value::Bool(phera_value::cast_to_bool(&value, diagnostics))
                        }
                        CastKind::Int => Value::Int(phera_value::to_int(&value, diagnostics)?),
                        CastKind::Float => {
                            Value::Float(phera_value::to_float(&value, diagnostics)?)
                        }
                        CastKind::String => phera_value::to_string_value(&value, diagnostics)?,
                        CastKind::Array if value.is_array() => value,
                        CastKind::Array if matches!(&value, Value::Object(o) if o.class.name() == "Closure") => {
                            Value::from(phera_value::PhpArray::from_values([value], 1))
                        }
                        CastKind::Array => Value::from(match &value {
                            Value::Object(object) => {
                                *sources = None;
                                self.object_properties(object, PropertyPurpose::ArrayCast)?
                            }
                            _ => phera_value::to_array(&value, diagnostics),
                        }),
                        CastKind::Void => Value::Null,
                        CastKind::Object => {
                            *sources = None;
                            self.cast_to_object(value)?
                        }
                    };
                    (dst, result)
                }
                Instruction::Unary {
                    dst,
                    op: operator,
                    src,
                } => (
                    dst,
                    crate::ops::unary(operator, &slot(slots, src), diagnostics)?,
                ),
                Instruction::NewArray { dst, capacity } => {
                    (dst, crate::arrays::new_array(capacity))
                }
                Instruction::ArraySpread { array, src } => {
                    let source = slot(slots, src);
                    let Value::Array(source) = &*source.deref() else {
                        return Err(unpack_error());
                    };
                    let Some(Some(Value::Array(target))) = slots.slot_mut_at(array.index()) else {
                        return Err(internal_error!("initializer array"));
                    };
                    Shared::make_mut(target).unpack(source)?;
                    continue;
                }
                Instruction::ArrayPush { array, src: value }
                | Instruction::ArrayPushReference { array, src: value } => {
                    let value = slot(slots, value);
                    let Some(Some(Value::Array(array))) = slots.slot_mut_at(array.index()) else {
                        return Err(internal_error!("initializer array"));
                    };
                    Shared::make_mut(array).push(value)?;
                    continue;
                }
                Instruction::ArrayFill {
                    array,
                    src: value,
                    position,
                } => {
                    let value = slot(slots, value);
                    let Some(Some(Value::Array(array))) = slots.slot_mut_at(array.index()) else {
                        return Err(internal_error!("initializer array"));
                    };
                    phera_value::PhpArray::for_filling(array).fill(position.into(), value);
                    continue;
                }
                Instruction::ArraySet {
                    array,
                    key,
                    src: value,
                }
                | Instruction::ArraySetReference {
                    array,
                    key,
                    src: value,
                } => {
                    let key = ArrayKey::from_value_diag(&slot(slots, key), diagnostics)?;
                    let value = slot(slots, value);
                    let Some(Some(Value::Array(array))) = slots.slot_mut_at(array.index()) else {
                        return Err(internal_error!("initializer array"));
                    };
                    Shared::make_mut(array).insert(key, value);
                    continue;
                }
                Instruction::Clear { reg } => {
                    slots.clear_arguments(reg.index(), 1);
                    continue;
                }
                Instruction::ClearSet { registers } => {
                    for register in registers.iter() {
                        slots.clear_arguments(register.index(), 1);
                    }
                    continue;
                }
                Instruction::Return { src } => return Ok(InitializerStep::Done(slot(slots, src))),
                Instruction::ReturnNull => return Ok(InitializerStep::Done(Value::Null)),
                _ => {
                    return Err(NativeError::error(
                        "Unsupported constant initializer operation",
                    ));
                }
            };
            slots.put(destination.index(), value);
        }
        Err(internal_error!("initializer return"))
    }

    /// `self::LIMIT` in a constant expression, with the class already a
    /// value, when the constant needs no evaluation.
    fn ready_constant_of(
        &self,
        class: &Value,
        key: phera_bytecode::PropKey,
    ) -> Option<(Value, Option<Sources>)> {
        let name = std::str::from_utf8(class.as_str_bytes()?).ok()?;
        let class = self.classes.get_ref(name)?;
        let value = self.ready_linked_constant(class, key)?;
        Some((value, self.ready_sources(class, name, key)))
    }

    fn initializer_path(
        &mut self,
        unit: &phera_bytecode::CompiledUnit,
        path: &phera_bytecode::Path,
        slots: &crate::calls::registers::Registers,
    ) -> NativeResult {
        use phera_bytecode::{PathBase, Step};
        let PathBase::Register(root) = path.base else {
            return Err(internal_error!("constant expression path root"));
        };
        let mut value = slot(slots, root);
        for step in &path.steps {
            value = match *step {
                Step::Property(name) => {
                    self.initializer_property(value, &unit.names[name.index()])?
                }
                Step::DynamicProperty(name) => {
                    let name = phera_value::to_php_string(
                        &slot(slots, name),
                        &mut phera_value::NoDiagnostics,
                    )?;
                    self.initializer_property(value, &name.to_string_lossy())?
                }
                Step::Index(index) => {
                    if value.is_object() {
                        return Err(NativeError::error(
                            "Cannot use [] on objects in constant expression",
                        ));
                    }
                    let key = ArrayKey::from_value(&slot(slots, index))?;
                    match value {
                        Value::Array(array) => array.get(&key).cloned().unwrap_or_default(),
                        Value::InternedStr(string) => self.read_string_offset(
                            string.as_bytes(),
                            key,
                            crate::access_mode::Missing::Warn,
                        )?,
                        Value::String(string) => self.read_string_offset(
                            string.as_bytes(),
                            key,
                            crate::access_mode::Missing::Warn,
                        )?,
                        _ => {
                            return Err(NativeError::error(
                                "Cannot use [] on objects in constant expression",
                            ));
                        }
                    }
                }
                Step::Append => return Err(internal_error!("constant expression append")),
            };
        }
        Ok(value)
    }

    fn initializer_property(&mut self, value: Value, name: &str) -> NativeResult {
        if let Value::Object(object) = value {
            if !object.class.is_enum() {
                return Err(NativeError::error(
                    "Fetching properties on non-enums in constant expressions is not allowed",
                ));
            }
            if let Some(value) = object.get(&ArrayKey::str(name)) {
                return Ok(value);
            }
            self.diagnostic(
                "Warning",
                format!(
                    "Undefined property: {}::${name}",
                    object.class.display_name()
                ),
            );
        } else {
            self.diagnostic(
                "Warning",
                format!(
                    "Attempt to read property \"{name}\" on {}",
                    value.value_name()
                ),
            );
        }
        Ok(Value::Null)
    }
}

fn make_lookup(
    unit: &phera_bytecode::CompiledUnit,
    relative_names: &mut std::collections::HashMap<Reg, phera_bytecode::SymbolId>,
    register: Reg,
    value: Value,
    name: String,
) -> Result<crate::initializer_tasks::ConstantLookup, NativeError> {
    let class = match value {
        Value::InternedStr(name) => name.to_string_lossy(),
        Value::String(name) => name.to_string_lossy(),
        Value::Object(object) => object.class.name().to_owned(),
        _ => {
            return Err(NativeError::error(
                "Class name must be a valid object or a string",
            ));
        }
    };
    let spelling = relative_names
        .remove(&register)
        .map(|symbol| unit.symbols[symbol.index()].written.clone());
    Ok(crate::initializer_tasks::ConstantLookup {
        class,
        name,
        spelling,
        access: crate::class_constants::ConstantAccess::Read,
    })
}

/// Pure initializer temporaries always contain values before their first use.
fn slot(slots: &crate::calls::registers::Registers, register: Reg) -> Value {
    slots
        .slot_at(register.index())
        .and_then(crate::calls::registers::Operand::into_owned)
        .unwrap_or_default()
}
