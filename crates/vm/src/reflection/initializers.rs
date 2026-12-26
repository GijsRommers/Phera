//! `$attribute->getArguments()` loads code only for the arguments it reads.

use std::{collections::HashMap, sync::Arc};

use foldhash::fast::FixedState;
use phera_bytecode::{
    ClassKind, CompiledInitializer, CompiledUnit, InitializerValue, Visibility,
    reflection::Initializer as SourceValue,
};
use phera_extension_api::{
    NativeError,
    reflection::{AttributeValue, Initializer},
};
use phera_value::{PhpArray, Value};

use crate::{
    Vm,
    classes::class::{ConstantInitializer, literal_initializer},
    code_table::FunctionIndex,
};

#[derive(Default)]
pub(crate) struct InitializerCode(HashMap<(u32, usize), LoadedInitializer, FixedState>);
phera_extension_api::state_slot!(InitializerCode);

#[derive(Clone)]
pub(super) enum LoadedInitializer {
    Function(FunctionIndex),
    Literal(Value),
}

pub(super) fn reflected_value(
    source: &SourceValue,
    unit: FunctionIndex,
    scope: Option<&str>,
) -> AttributeValue {
    let value = match source {
        SourceValue::Null => Value::Null,
        SourceValue::Bool(value) => Value::Bool(*value),
        SourceValue::Int(value) => Value::Int(*value),
        SourceValue::Float(value) => Value::Float(f64::from_bits(*value)),
        SourceValue::String(value) => Value::interned(value),
        SourceValue::EmptyArray => Value::empty_array(),
        SourceValue::Expression(id) => {
            return AttributeValue::Expression(Initializer {
                unit: unit.0,
                index: id.0,
                scope: scope.map(str::to_owned),
            });
        }
    };
    AttributeValue::Literal(value)
}

/// The value of an initializer that was compiled before, to a literal.
pub(crate) fn cached_literal<'a>(
    state: &'a phera_extension_api::RequestState,
    initializer: &Initializer,
) -> Option<&'a Value> {
    let compiled = state
        .slot::<InitializerCode>()?
        .0
        .get(&(initializer.unit, initializer.index))?;
    match compiled {
        LoadedInitializer::Literal(value) => Some(value),
        LoadedInitializer::Function(_) => None,
    }
}

impl Vm {
    /// The value of `initializer` when that needs neither the compiler nor
    /// any PHP code, kept for the request as evaluating it would.
    pub(crate) fn ready_reflection_literal(&mut self, initializer: &Initializer) -> Option<Value> {
        let key = (initializer.unit, initializer.index);
        let loaded = self.state.slot_or_default::<InitializerCode>().0.get(&key);
        if let Some(loaded) = loaded {
            return match loaded {
                LoadedInitializer::Literal(value) => Some(value.clone()),
                LoadedInitializer::Function(_) => None,
            };
        }
        let (_, _, kept) = self.initializer_source(initializer)?;
        let value = self.literal_value(kept?.value.as_ref()?)?;
        self.state
            .slot_or_default::<InitializerCode>()
            .0
            .insert(key, LoadedInitializer::Literal(value.clone()));
        Some(value)
    }

    /// The file that has `initializer`, whether that is in a trait, and its
    /// code when an earlier request compiled it.
    fn initializer_source(
        &self,
        initializer: &Initializer,
    ) -> Option<(Arc<CompiledUnit>, bool, Option<Arc<CompiledInitializer>>)> {
        let unit = self.code.known_unit(FunctionIndex(initializer.unit))?;
        let index = initializer.index;
        let in_trait = unit
            .reflection_initializers
            .get(index)
            .and_then(|source| source.scope.as_deref())
            .and_then(|scope| self.classes.get_ref(scope))
            .is_some_and(|class| class.kind == ClassKind::Trait);
        let kept = unit
            .metadata
            .as_ref()
            .and_then(|metadata| metadata.initializers.get(index, in_trait))
            .cloned();
        Some((unit.clone(), in_trait, kept))
    }

    pub(super) async fn reflection_initializer_code(
        &mut self,
        initializer: &Initializer,
    ) -> Result<LoadedInitializer, NativeError> {
        let key = (initializer.unit, initializer.index);
        if let Some(compiled) = self.state.slot_or_default::<InitializerCode>().0.get(&key) {
            return Ok(compiled.clone());
        }
        let (unit, in_trait, kept) = self
            .initializer_source(initializer)
            .ok_or_else(|| NativeError::error("Reflection initializer's file was not loaded"))?;
        let compiled = match kept {
            Some(compiled) => compiled,
            None => compile_and_keep(unit, initializer.index, in_trait).await?,
        };
        let literal = compiled
            .value
            .as_ref()
            .and_then(|value| self.literal_value(value));
        let compiled = match literal {
            Some(value) => LoadedInitializer::Literal(value),
            None => LoadedInitializer::Function(self.code.load(&compiled.unit)),
        };
        self.state
            .slot_or_default::<InitializerCode>()
            .0
            .insert(key, compiled.clone());
        Ok(compiled)
    }

    /// The value of an expression whose class constants are all known, public
    /// and not deprecated. Its code would load or evaluate a class, warn or
    /// throw in every other case, so that code has to run then.
    fn literal_value(&self, source: &InitializerValue) -> Option<Value> {
        match source {
            InitializerValue::Literal(constant) => Some(crate::unit_caches::value(constant)),
            InitializerValue::ClassConstant { class, name } => {
                self.literal_class_constant(class, name)
            }
            InitializerValue::BitwiseOr(sides) => {
                let [left, right] = &**sides;
                match (self.literal_value(left)?, self.literal_value(right)?) {
                    (Value::Int(left), Value::Int(right)) => Some(Value::Int(left | right)),
                    _ => None,
                }
            }
            InitializerValue::Array(entries) => {
                let mut array = PhpArray::with_capacity(entries.len());
                for (key, value) in entries {
                    crate::unit_caches::insert_literal(&mut array, key, self.literal_value(value)?);
                }
                Some(array.into())
            }
        }
    }

    fn literal_class_constant(&self, class: &str, name: &str) -> Option<Value> {
        let class = self.classes.get_ref(class)?;
        let constant = class.constants.get(name)?;
        // The first read of an enum's constant checks its cases.
        if !matches!(class.kind, ClassKind::Class | ClassKind::Interface)
            || constant.deprecated.is_some()
            || constant.visibility != Visibility::Public
        {
            return None;
        }
        let value = match (
            self.ready_constant_value(&constant.initializer),
            &constant.initializer,
        ) {
            (Some(value), _) => value,
            (None, ConstantInitializer::Compiled { function, .. }) => {
                literal_initializer(&self.code, function).filter(|value| {
                    let declared = constant.ty.as_ref();
                    declared.is_none_or(|ty| crate::types::accepts_as_is(value, ty))
                })?
            }
            (None, _) => return None,
        };
        matches!(
            value,
            Value::Null
                | Value::Boolean(_)
                | Value::Int(_)
                | Value::Double(_)
                | Value::InternedStr(_)
                | Value::String(_)
        )
        .then_some(value)
    }
}

/// Compiles on another thread, since the source may be long, and keeps the
/// code with the file for the next request.
async fn compile_and_keep(
    unit: Arc<CompiledUnit>,
    index: usize,
    in_trait: bool,
) -> Result<Arc<CompiledInitializer>, NativeError> {
    let compile = move || {
        let (Some(source), Some(initializer)) = (
            unit.reflection_source.as_deref(),
            unit.reflection_initializers.get(index),
        ) else {
            return Err("Reflection initializer has no source".to_owned());
        };
        let compiled = phera_compiler::compile_reflection_initializer(
            source,
            &unit.file,
            initializer,
            in_trait,
        )
        .map_err(|error| error.message)?;
        let compiled = Arc::new(compiled);
        Ok(match &unit.metadata {
            Some(metadata) => metadata.initializers.keep(index, in_trait, compiled),
            None => compiled,
        })
    };
    match tokio::runtime::Handle::try_current() {
        Ok(runtime) => runtime
            .spawn_blocking(compile)
            .await
            .map_err(|error| NativeError::error(error.to_string()))?,
        Err(_) => compile(),
    }
    .map_err(NativeError::error)
}
