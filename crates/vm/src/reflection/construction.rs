//! Allocate reflectors and complete constructors that only store arguments.
use std::rc::Rc;

use phera_bytecode::{
    ClassKind, CompiledUnit, Instruction as I, Parameter, PathBase, Step, Visibility,
};
use phera_extension_api::reflection::ConstructionArguments;
use phera_value::{Properties, Value};

use crate::Vm;
use crate::classes::{
    Class, ClassTable, MethodBody,
    class::{ClassOrigin, PromotedField},
};
use crate::code_table::{CodeTable, FunctionIndex};

impl Vm {
    #[inline(never)]
    pub(crate) fn construct_plain_reflected(
        &mut self,
        class: u32,
        arguments: ConstructionArguments<'_>,
    ) -> Option<Value> {
        if self.debugger.is_some()
            || self.refuse_next_call
            || self.tracking_prefix()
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
        if arguments.len() != 0 {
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
    let promoted = class.promoted_ctor(code, classes);
    let Some(promoted) = promoted.filter(|p| usize::from(p.param_count) == arguments.len()) else {
        let properties = literal_constructor(code, classes, class, arguments, template)?;
        return Some(Value::Object(
            classes.allocate_with_properties(class.clone(), properties),
        ));
    };
    // A single property can take its argument directly from the caller.
    // Only named arguments need the parameter metadata.
    let values: &[_] = if promoted.param_count == 1 {
        let (name, value) = arguments.single()?;
        if let Some(name) = name {
            let param = &code.function(promoted.function).parameters[0];
            if code.unit(promoted.function).names[param.name.index()].as_bytes() != name {
                return None;
            }
        }
        &[Some(value)]
    } else {
        let body = code.function(promoted.function);
        &bind_arguments(arguments, &body.parameters, code.unit(promoted.function))?
    };

    // The descriptor covers every typed parameter, even when a value
    // feeds several fields. It also proves that class-typed fields have
    // exactly their parameter's type and declaring scope.
    let field_value = |field: &PromotedField| {
        let value = values[field.param as usize]?;
        let own = crate::types::own_type(value);
        if field.direct_mask().intersects(own) {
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

impl<'a> Inputs<'a> {
    fn len(&self) -> usize {
        match self {
            Self::Bound(ConstructionArguments::Array(args)) => args.len(),
            Self::Bound(ConstructionArguments::Attribute(_, args)) => args.len(),
            Self::Single(..) => 1,
        }
    }

    fn single(self) -> Option<(Option<&'a [u8]>, &'a Value)> {
        let (name, value) = match self {
            Self::Single(name, value) => (name, value),
            Self::Bound(ConstructionArguments::Array(args)) => {
                let (slot, value) = args.live_value(0)?;
                (args.key_bytes_at(slot), value)
            }
            Self::Bound(ConstructionArguments::Attribute(attr, [value])) => (
                attr.arguments.first()?.0.as_ref().map(String::as_bytes),
                value,
            ),
            _ => return None,
        };
        (!matches!(value, Value::Reference(_) | Value::Resource(_))).then_some((name, value))
    }
}

// Keep short reflected calls on the stack, including optional dependencies.
pub(super) const INLINE: usize = 8;

fn bind_arguments<'a>(
    arguments: Inputs<'a>,
    parameters: &[Parameter],
    unit: &CompiledUnit,
) -> Option<[Option<&'a Value>; INLINE]> {
    let count = arguments.len();
    if count > parameters.len() || parameters.len() > INLINE {
        return None;
    }
    let mut values = [None; INLINE];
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
        Inputs::Single(name, value) => bind(0, name, value)?,
        Inputs::Bound(ConstructionArguments::Array(args)) => {
            let mut start = 0;
            for position in 0..count {
                let (slot, value) = args.live_value(start)?;
                bind(position, args.key_bytes_at(slot), value)?;
                start = slot + 1;
            }
        }
        Inputs::Bound(ConstructionArguments::Attribute(attribute, args)) => {
            if attribute.arguments.len() != count {
                return None;
            }
            for (position, ((name, _), value)) in attribute.arguments.iter().zip(args).enumerate() {
                bind(position, name.as_ref().map(String::as_bytes), value)?;
            }
        }
    }
    Some(values)
}

/// Bind without a frame only when every omitted default is a literal and
/// every argument passes unchanged, including ones the body never reads.
/// A trailing variadic may be empty, but its register is never a source.
pub(super) fn literal_arguments<'a, 'code>(
    code: &'code CodeTable,
    classes: &ClassTable,
    function: FunctionIndex,
    arguments: Inputs<'a>,
    defaults: &'a mut [Value; INLINE],
) -> Option<([Option<&'a Value>; INLINE], &'code [I])> {
    let body = code.function(function);
    if body.is_generator || body.returns_reference || !body.handlers.is_empty() {
        return None;
    }
    let mut params = body.parameters.as_slice();
    if let [fixed @ .., last] = params
        && last.variadic
    {
        params = fixed;
    }
    let unit = code.unit(function);
    let mut values = bind_arguments(arguments, params, unit)?;
    let instructions = code.instructions(function);
    let mut ip = 0;
    for (index, (parameter, default)) in params.iter().zip(defaults).enumerate() {
        if parameter.by_reference || parameter.variadic {
            return None;
        }
        if values[index].is_none() && index < usize::from(code.facts(function).required) {
            return None;
        }
        if let Some(I::ReceiveDefault { param, passed }) = instructions.get(ip)
            && param.index() == index
        {
            let end = passed.index();
            if values[index].is_none() {
                let block = instructions.get(ip + 1..end)?;
                let block = match block {
                    // The initializer can have a separate type ID for the
                    // same declaration. The check below covers both.
                    [rest @ .., I::CheckType { local, ty }]
                        if local == param
                            && parameter.ty.is_some_and(|declared| {
                                unit.types[declared.index()] == unit.types[ty.index()]
                            }) =>
                    {
                        rest
                    }
                    block => block,
                };
                let (load, target) = match block {
                    [load] => (load, param),
                    [load, I::Assign { local, src }]
                        if local == param && src.index() >= body.parameters.len() =>
                    {
                        (load, src)
                    }
                    _ => return None,
                };
                *default = literal(code, function, load, *target)?;
                values[index] = Some(default);
            }
            ip = end;
        }
        let value = values[index]?;
        if let Some(ty) = parameter.ty
            && !crate::types::accepts_as_is(value, &unit.types[ty.index()])
            && !crate::class_types::fast_class_type_matches(code, classes, function, ty, value)
        {
            return None;
        }
    }
    Some((values, instructions.get(ip..)?))
}

pub(super) fn literal(
    code: &CodeTable,
    function: FunctionIndex,
    load: &I,
    target: phera_bytecode::Reg,
) -> Option<Value> {
    match *load {
        I::LoadNull { dst } if dst == target => Some(Value::Null),
        I::LoadBool { dst, value } if dst == target => Some(Value::Bool(value)),
        I::LoadInt { dst, value } if dst == target => Some(Value::Int(value.into())),
        I::LoadConst { dst, constant } if dst == target => code
            .cache(function)
            .constants
            .get(constant.index())
            .cloned(),
        _ => None,
    }
}

/// The promoted descriptor need not cover all constructors, e.g. one
/// taking a typed option it does not store or an array default. Apply only
/// direct stores to a private copy of the template. A miss drops the copy
/// without taking an object ID or touching the caller's arguments.
#[inline(never)]
fn literal_constructor(
    code: &CodeTable,
    classes: &ClassTable,
    class: &Class,
    arguments: Inputs<'_>,
    template: &Properties,
) -> Option<Properties> {
    let ctor = class.constructor.as_ref()?;
    let MethodBody::User(function) = ctor.body else {
        return None;
    };
    if ctor.visibility != Visibility::Public || ctor.is_abstract || class.has_native_layout {
        return None;
    }
    if !matches!(
        code.instructions(function),
        [I::ReturnNull]
            | [
                I::ReceiveDefault { .. } | I::AssignProp { is_this: true, .. },
                ..,
                I::ReturnNull
            ]
    ) {
        return None;
    }
    let table = class.property_table();
    if table.has_native_props() || !table.fills_missing_directly() {
        return None;
    }
    let mut defaults = [const { Value::Null }; INLINE];
    let (values, instructions) =
        literal_arguments(code, classes, function, arguments, &mut defaults)?;
    let [stores @ .., I::ReturnNull] = instructions else {
        return None;
    };
    let body = code.function(function);
    let scope = code.facts(function).class();
    let mut properties = template.clone();
    for &instruction in stores {
        if matches!(instruction, I::Clear { reg } if reg.index() >= body.parameters.len()) {
            continue;
        }
        let I::AssignProp {
            src,
            path,
            is_this: true,
            ..
        } = instruction
        else {
            return None;
        };
        let path = body.paths.get(path.index())?;
        let (PathBase::This { .. }, [Step::Property(name)]) = (path.base, path.steps.as_slice())
        else {
            return None;
        };
        let prop = table.resolve(code.unit_prop_key(function, *name), scope)?;
        let value = values.get(src.index()).copied()??;
        if !prop.is_direct_assignable()
            || !prop.visible_to(scope, classes)
            || !prop.set_visible_to(scope, classes)
            || (prop.is_readonly() && properties.slot(prop.slot()).is_some())
        {
            return None;
        }
        if !prop.allows_type(crate::types::own_type(value)) {
            let Value::Object(object) = value else {
                return None;
            };
            if !prop.has_class_type()
                || !table.allows_object_class(
                    prop.slot(),
                    object.class.as_any().downcast_ref::<Class>()?,
                    classes,
                )
            {
                return None;
            }
        }
        properties.set_slot(prop.slot(), value.duplicate())?;
    }
    Some(properties)
}
