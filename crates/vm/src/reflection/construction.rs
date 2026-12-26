//! Allocate reflectors and complete constructors that only store arguments.
use std::rc::Rc;

use phera_bytecode::{ClassKind, CompiledUnit, Parameter};
use phera_extension_api::RequestState;
use phera_extension_api::reflection::{AttributeValue, ConstructionArguments};
use phera_value::Value;

use crate::Vm;
use crate::classes::{ClassTable, MethodBody, class::ClassOrigin};
use crate::code_table::CodeTable;

impl Vm {
    #[inline(never)]
    pub(super) fn construct_plain_reflected(
        &mut self,
        class: u32,
        arguments: ConstructionArguments<'_>,
    ) -> Option<Value> {
        if self.debugger.is_some()
            || self.destructors_due()
            || !self.error_handlers.pending.is_empty()
            || phera_value::stack::exhausted()
            || self.check_frame_limit().is_err()
        {
            return None;
        }
        construct_plain(
            (&self.code, &mut self.classes, &self.state),
            class,
            arguments,
        )
    }
}

/// The existing promoted-constructor descriptor proves that the body only
/// writes plain declared slots. Bind every parameter before allocating so
/// all coercion, errors and PHP callbacks stay on the normal call path.
pub(crate) fn construct_plain(
    (code, classes, state): (&CodeTable, &mut ClassTable, &RequestState),
    class: u32,
    arguments: ConstructionArguments<'_>,
) -> Option<Value> {
    let class = classes.by_number(class)?;
    if class.origin != ClassOrigin::User
        || !matches!(class.kind, ClassKind::Class | ClassKind::Anonymous)
        || class.is_abstract
        || class.is_throwable
        || class.hooks.is_some()
    {
        return None;
    }
    let template = class.property_template.as_ref()?;
    let Some(constructor) = &class.constructor else {
        let empty = match arguments {
            ConstructionArguments::Array(args) => args.is_empty(),
            ConstructionArguments::Attribute(args) => args.is_empty(),
        };
        if !empty {
            return None;
        }
        let (class, properties) = (Rc::clone(class), template.clone());
        return Some(Value::Object(
            classes.allocate_with_properties(class, properties),
        ));
    };
    if constructor.is_static {
        return None;
    }
    let MethodBody::User(function) = constructor.body else {
        return None;
    };
    let promoted = class.promoted_ctor(code, classes)?;
    let body = code.function(function);
    let unit = code.unit(function);
    let values = bind_arguments(arguments, &body.parameters, unit, state)?;

    // Prepare the slots locally. The class template has literal defaults,
    // and the binder leaves references and coercing writes to the VM.
    let mut properties = template.clone();
    for field in &promoted.fields[..promoted.field_count as usize] {
        let value = values[field.param as usize]?;
        if !field.prop_mask.intersects(crate::types::own_type(value)) {
            return None;
        }
        properties.set_slot(field.slot as usize, value.clone())?;
    }
    let class = Rc::clone(class);
    Some(Value::Object(
        classes.allocate_with_properties(class, properties),
    ))
}

fn bind_arguments<'a>(
    arguments: ConstructionArguments<'a>,
    parameters: &[Parameter],
    unit: &CompiledUnit,
    state: &'a RequestState,
) -> Option<[Option<&'a Value>; 4]> {
    let count = match &arguments {
        ConstructionArguments::Array(args) => args.len(),
        ConstructionArguments::Attribute(args) => args.len(),
    };
    if count != parameters.len() || count > 4 {
        return None;
    }
    let mut values = [None; 4];
    let mut named = false;
    let mut bind = |position, name: Option<&[u8]>, value: &'a Value| {
        let index = match name {
            Some(name) => {
                named = true;
                parameters
                    .iter()
                    .position(|param| unit.names[param.name.index()].as_bytes() == name)?
            }
            None if named => return None,
            None => position,
        };
        let slot = values.get_mut(index)?;
        let parameter = parameters.get(index)?;
        if slot.is_some()
            || matches!(value, Value::Reference(_) | Value::Resource(_))
            || parameter
                .ty
                .is_some_and(|ty| !crate::types::accepts_as_is(value, &unit.types[ty.index()]))
        {
            return None;
        }
        *slot = Some(value);
        Some(())
    };
    match arguments {
        ConstructionArguments::Array(args) => {
            for (position, (key, value)) in args.iter().enumerate() {
                bind(position, key.as_str_bytes(), value)?;
            }
        }
        ConstructionArguments::Attribute(args) => {
            for (position, (name, value)) in args.iter().enumerate() {
                let value = match value {
                    AttributeValue::Literal(value) => value,
                    AttributeValue::Expression(initializer) => {
                        super::cached_literal(state, initializer)?
                    }
                };
                bind(position, name.as_ref().map(String::as_bytes), value)?;
            }
        }
    }
    Some(values)
}
