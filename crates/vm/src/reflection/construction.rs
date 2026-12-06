//! Allocate reflectors and complete constructors that only store arguments.
use std::rc::Rc;

use phera_bytecode::{ClassKind, CompiledUnit, Parameter};
use phera_extension_api::reflection::{AttributeValue, ConstructionArguments, ReflectorKind};
use phera_value::{Object, Properties, Value};

use crate::Vm;
use crate::calls::call_stack::MAX_CALLBACK_DEPTH;
use crate::classes::{MethodBody, class::ClassOrigin};

impl Vm {
    #[inline(never)]
    pub(super) fn allocate_reflector(
        &mut self,
        kind: ReflectorKind,
        names: &[Value],
    ) -> Option<Rc<Object>> {
        let (class_name, keys): (&str, &[&[u8]]) = match kind {
            ReflectorKind::Property => ("reflectionproperty", &[b"name", b"class"]),
            ReflectorKind::Attribute => ("reflectionattribute", &[b"name"]),
        };
        let class = self.classes.get_lowercase(class_name)?;
        let layout = class.layout.as_ref()?;
        if class.origin != ClassOrigin::Native
            || names.len() != keys.len()
            || layout.keys().len() != keys.len()
            || !layout
                .keys()
                .iter()
                .zip(keys)
                .all(|(key, name)| key.as_str_bytes() == Some(*name))
        {
            return None;
        }
        let mut slots = [const { None }; 4];
        for (slot, name) in slots.iter_mut().zip(names) {
            *slot = Some(name.clone());
        }
        let properties =
            Properties::from_inline_slots(Some(Rc::clone(layout)), names.len() as u8, slots);
        Some(
            self.classes
                .allocate_with_properties(Rc::clone(class), properties),
        )
    }

    /// The existing promoted-constructor descriptor proves that the body only
    /// writes plain declared slots. Bind every parameter before allocating so
    /// all coercion, errors and PHP callbacks stay on the normal call path.
    #[inline(never)]
    pub(super) fn construct_plain_reflected(
        &mut self,
        class: u32,
        arguments: ConstructionArguments<'_>,
    ) -> Option<Value> {
        let class = self.classes.by_number(class)?;
        if class.origin != ClassOrigin::User
            || !matches!(class.kind, ClassKind::Class | ClassKind::Anonymous)
            || class.is_abstract
            || class.is_throwable
            || class.hooks.is_some()
            || self.debugger.is_some()
            || self.destructors_due()
            || !self.error_handlers.pending.is_empty()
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
                self.classes.allocate_with_properties(class, properties),
            ));
        };
        if self.call_stack.callback_depth() >= MAX_CALLBACK_DEPTH
            || self.check_frame_limit().is_err()
            || constructor.is_static
        {
            return None;
        }
        let MethodBody::User(function) = constructor.body else {
            return None;
        };
        let promoted = class.promoted_ctor(&self.code, &self.classes)?;
        let body = self.code.function(function);
        let unit = self.code.unit(function);
        let values = bind_arguments(arguments, &body.parameters, unit, self)?;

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
        Some(Value::Object(
            self.classes
                .allocate_with_properties(Rc::clone(class), properties),
        ))
    }
}

fn bind_arguments<'a>(
    arguments: ConstructionArguments<'a>,
    parameters: &[Parameter],
    unit: &CompiledUnit,
    vm: &'a Vm,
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
                        vm.cached_reflection_literal(initializer)?
                    }
                };
                bind(position, name.as_ref().map(String::as_bytes), value)?;
            }
        }
    }
    Some(values)
}
