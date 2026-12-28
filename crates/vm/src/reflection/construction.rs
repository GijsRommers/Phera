//! Allocate reflectors and complete constructors that only store arguments.
use std::rc::Rc;

use phera_bytecode::{ClassKind, CompiledUnit, Parameter};
use phera_extension_api::reflection::ConstructionArguments;
use phera_value::{Properties, Value};

use crate::Vm;
use crate::classes::{
    Class, ClassTable,
    class::{ClassOrigin, PromotedField},
};
use crate::code_table::CodeTable;

impl Vm {
    #[inline(never)]
    pub(crate) fn construct_plain_reflected(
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
            &self.code,
            &mut self.classes,
            class,
            arguments.into(),
            false,
        )
    }
}

/// A materialized call or a single element borrowed from an array literal.
pub(crate) enum Inputs<'a> {
    Bound(ConstructionArguments<'a>),
    Single(Option<&'a [u8]>, &'a Value),
}

impl<'a> From<ConstructionArguments<'a>> for Inputs<'a> {
    fn from(arguments: ConstructionArguments<'a>) -> Self {
        Self::Bound(arguments)
    }
}

/// The existing promoted-constructor descriptor proves that the body only
/// writes plain declared slots. Bind every parameter before allocating so
/// all coercion, errors and PHP callbacks stay on the normal call path.
pub(crate) fn construct_plain(
    code: &CodeTable,
    classes: &mut ClassTable,
    class: u32,
    arguments: Inputs<'_>,
    quiet: bool,
) -> Option<Value> {
    let class = classes.by_number(class)?;
    if class.origin != ClassOrigin::User
        || !matches!(class.kind, ClassKind::Class | ClassKind::Anonymous)
        || class.is_abstract
        || class.is_throwable
        || class.hooks.is_some()
        // The first object with a destructor must be made outside the loop
        // so the next batch checks for due destructors.
        || (quiet && class.magic.as_ref().is_some_and(|magic| magic.destruct.is_some()))
    {
        return None;
    }
    let template = class.property_template.as_ref()?;
    let Some(constructor) = &class.constructor else {
        let empty = match arguments {
            Inputs::Bound(ConstructionArguments::Array(args)) => args.is_empty(),
            Inputs::Bound(ConstructionArguments::Attribute(_, args)) => args.is_empty(),
            Inputs::Single(..) => false,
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
    let promoted = class.promoted_ctor(code, classes)?;
    let body = code.function(promoted.function);
    let unit = code.unit(promoted.function);
    let values = bind_arguments(arguments, &body.parameters, unit)?;

    // The descriptor covers every typed parameter, even when a value
    // feeds several fields. It also proves that class-typed fields have
    // exactly their parameter's type and declaring scope.
    let field_value = |field: &PromotedField| {
        let value = values[field.param as usize]?;
        let own = crate::types::own_type(value);
        if field.param_mask.intersects(own) && field.prop_mask.intersects(own) {
            return Some(value.duplicate());
        }
        if field.flags & PromotedField::CLASS_TYPED != 0
            && let Value::Object(object) = value
            && class.property_table().allows_object_class(
                field.slot as usize,
                object.class.as_any().downcast_ref::<Class>()?,
                classes,
            )
        {
            return Some(value.duplicate());
        }
        None
    };
    let properties = if promoted.covers_inline != 0 {
        let mut slots = [const { None }; 4];
        for field in &promoted.fields {
            slots[field.slot as usize] = Some(field_value(field)?);
        }
        Properties::from_inline_slots(class.layout.clone(), promoted.covers_inline, slots)
    } else {
        let mut properties = template.clone();
        for field in &promoted.fields {
            properties.set_slot(field.slot as usize, field_value(field)?)?;
        }
        properties
    };
    let class = Rc::clone(class);
    Some(Value::Object(
        classes.allocate_with_properties(class, properties),
    ))
}

fn bind_arguments<'a>(
    arguments: Inputs<'a>,
    parameters: &[Parameter],
    unit: &CompiledUnit,
) -> Option<[Option<&'a Value>; 4]> {
    let arguments = match arguments {
        Inputs::Single(name, value) => {
            let [param] = parameters else { return None };
            if name.is_some_and(|name| unit.names[param.name.index()].as_bytes() != name)
                || matches!(value, Value::Reference(_) | Value::Resource(_))
            {
                return None;
            }
            return Some([Some(value), None, None, None]);
        }
        Inputs::Bound(arguments) => arguments,
    };
    let count = match &arguments {
        ConstructionArguments::Array(args) => args.len(),
        ConstructionArguments::Attribute(_, args) => args.len(),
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
        if slot.is_some() || matches!(value, Value::Reference(_) | Value::Resource(_)) {
            return None;
        }
        *slot = Some(value);
        Some(())
    };
    match arguments {
        ConstructionArguments::Array(args) => {
            let mut start = 0;
            for position in 0..count {
                let (slot, value) = args.live_value(start)?;
                bind(position, args.key_bytes_at(slot), value)?;
                start = slot + 1;
            }
        }
        ConstructionArguments::Attribute(attribute, args) => {
            for (position, ((name, _), value)) in attribute.arguments.iter().zip(args).enumerate() {
                bind(position, name.as_ref().map(String::as_bytes), value)?;
            }
        }
    }
    Some(values)
}
