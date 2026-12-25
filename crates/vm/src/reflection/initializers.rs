//! `$attribute->getArguments()` loads code only for the arguments it reads.

use std::{collections::HashMap, sync::Arc};

use phera_bytecode::{CompiledInitializer, CompiledUnit, reflection::Initializer as SourceValue};
use phera_extension_api::{
    NativeError,
    reflection::{AttributeValue, Initializer},
};
use phera_value::Value;

use crate::{Vm, code_table::FunctionIndex};

#[derive(Default)]
pub(crate) struct InitializerCode(HashMap<(u32, usize), LoadedInitializer>);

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
        .get::<InitializerCode>()?
        .0
        .get(&(initializer.unit, initializer.index))?;
    match compiled {
        LoadedInitializer::Literal(value) => Some(value),
        LoadedInitializer::Function(_) => None,
    }
}

impl Vm {
    pub(super) fn cached_reflection_literal(&self, initializer: &Initializer) -> Option<&Value> {
        cached_literal(&self.state, initializer)
    }

    pub(super) async fn reflection_initializer_code(
        &mut self,
        initializer: &Initializer,
    ) -> Result<LoadedInitializer, NativeError> {
        let key = (initializer.unit, initializer.index);
        if let Some(compiled) = self.state.get_or_default::<InitializerCode>().0.get(&key) {
            return Ok(compiled.clone());
        }
        let unit = self
            .code
            .known_unit(FunctionIndex(initializer.unit))
            .cloned()
            .ok_or_else(|| NativeError::error("Reflection initializer's file was not loaded"))?;
        let index = initializer.index;
        let in_trait = unit
            .reflection_initializers
            .get(index)
            .and_then(|source| source.scope.as_deref())
            .and_then(|scope| self.classes.get(scope))
            .is_some_and(|class| class.kind == phera_bytecode::ClassKind::Trait);
        let kept = unit
            .metadata
            .as_ref()
            .and_then(|metadata| metadata.initializers.get(index, in_trait))
            .cloned();
        let compiled = match kept {
            Some(compiled) => compiled,
            None => compile_and_keep(unit, index, in_trait).await?,
        };
        let literal = compiled.class_constant.as_ref().and_then(|(class, name)| {
            let class = self.classes.get(class)?;
            let constant = class.constants.get(name)?;
            if constant.deprecated.is_none()
                && constant.visibility == phera_bytecode::Visibility::Public
                && let crate::classes::class::ConstantInitializer::Value(value) =
                    &constant.initializer
                && matches!(
                    value,
                    Value::Null
                        | Value::Boolean(_)
                        | Value::Int(_)
                        | Value::Double(_)
                        | Value::InternedStr(_)
                        | Value::String(_)
                )
            {
                Some(value.clone())
            } else {
                None
            }
        });
        let compiled = match literal {
            Some(value) => LoadedInitializer::Literal(value),
            None => LoadedInitializer::Function(self.code.load(&compiled.unit)),
        };
        self.state
            .get_or_default::<InitializerCode>()
            .0
            .insert(key, compiled.clone());
        Ok(compiled)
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
