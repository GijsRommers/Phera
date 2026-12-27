//! `getAttributes()` reveals declaration names before any argument or attribute class runs.

use std::rc::Rc;

use phera_extension_api::reflection::{
    AttributeInfo, AttributeTarget, AttributeValue, ClassInfo, Initializer, builtin_flags,
    target_names,
};
use phera_extension_api::reflection::{ConstructionArguments, ReflectorKind};
use phera_extension_api::{
    ArrayKey, ClassEntry, ConstantValue, Context, LocalFuture, MethodEntry, MethodEnv, NativeError,
    NativeResult, Object, Param, ParamType, PhpArray, Registry, Value, Visibility, args,
};

use crate::{UNCLONEABLE, allocate_reflector, engine, load};

pub(crate) const FILTER: &[Param] = const {
    &[
        Param::new("name", ParamType::String)
            .nullable()
            .with_default(ConstantValue::Null),
        Param::new("flags", ParamType::Int).with_default(ConstantValue::Int(0)),
    ]
};
pub(crate) const INSTANCEOF: i64 = 2;
const REPEATABLE: i64 = 128;

#[derive(Clone)]
pub(crate) struct ReflectedAttribute {
    info: Rc<AttributeInfo>,
    repeated: bool,
}

pub(crate) fn register(registry: &mut Registry) {
    registry.class(ClassEntry {
        interfaces: &["Reflector"],
        properties: &[crate::class::NAME_PROPERTY],
        constants: const { &[("IS_INSTANCEOF", ConstantValue::Int(INSTANCEOF))] },
        methods: const {
            &[
                MethodEntry::public("__construct", &[], |_, _, _| Ok(Value::Null))
                    .with_visibility(Visibility::Private),
                getter!("getName", |a: &ReflectedAttribute| a
                    .info
                    .name_value
                    .clone())
                .returning("string"),
                getter!("getTarget", |a: &ReflectedAttribute| Value::Int(
                    a.info.target as i64
                ))
                .returning("int"),
                getter!("isRepeated", |a: &ReflectedAttribute| Value::Bool(
                    a.repeated
                ))
                .returning("bool"),
                MethodEntry::public_async("getArguments", &[], |c, o, _| {
                    Box::pin(async move {
                        let info = attribute(o.as_ref())?;
                        Ok(Value::from(arguments(c, &info.info).await?))
                    })
                })
                .with_reading_direct(literal_arguments)
                .with_quiet(quiet_arguments)
                .with_ready(ready_arguments)
                .returning("array"),
                MethodEntry::public_async("newInstance", &[], instantiate)
                    .with_attribute(accepted)
                    .with_quiet(instantiate_quietly)
                    .returning("object"),
                MethodEntry::public("__toString", &[], |_, o, _| {
                    Ok(Value::from(format!(
                        "Attribute [ {} ]\n",
                        attribute(o)?.info.name
                    )))
                })
                .returning("string"),
            ]
        },
        hooks: Some(&UNCLONEABLE),
        ..ClassEntry::class("ReflectionAttribute")
    });
}

fn attribute(this: Option<&Rc<Object>>) -> Result<ReflectedAttribute, NativeError> {
    load(this)
}

pub(crate) async fn class_attributes(
    context: &mut dyn Context,
    class: &ClassInfo,
    args: &[Value],
) -> NativeResult {
    if let Some((name, flags)) = class_marker(class) {
        let marker = AttributeInfo {
            validation_error: None,
            site: None,
            name: name.into(),
            name_value: Value::from(name),
            target: AttributeTarget::Class,
            arguments: flags
                .into_iter()
                .map(|flags| (None, AttributeValue::Literal(Value::Int(flags))))
                .collect(),
        };
        return list(context, &[Rc::new(marker)], args, "ReflectionClass").await;
    }
    list(context, &class.attributes, args, "ReflectionClass").await
}

pub(crate) fn class_marker(class: &ClassInfo) -> Option<(&'static str, Option<i64>)> {
    if class.name == "stdClass" {
        return Some(("AllowDynamicProperties", None));
    }
    if class.extension.as_deref() == Some("Core") {
        return builtin_flags(&class.name).map(|flags| ("Attribute", Some(flags)));
    }
    None
}

/// A named `IS_INSTANCEOF` filter always looks up the class, even for an
/// empty list. The lookup may autoload the class or throw.
pub(crate) fn accepts_empty_filter(arguments: &[Option<Value>]) -> bool {
    matches!(
        arguments,
        [] | [Some(Value::InternedStr(_) | Value::String(_) | Value::Null)]
            | [
                Some(Value::InternedStr(_) | Value::String(_) | Value::Null),
                Some(Value::Int(0))
            ]
            | [Some(Value::Null), Some(Value::Int(INSTANCEOF))]
    )
}

pub(crate) async fn list(
    context: &mut dyn Context,
    attributes: &[Rc<AttributeInfo>],
    args: &[Value],
    reflector: &str,
) -> NativeResult {
    let flags = args::int(args, 1).unwrap_or_default();
    if flags != 0 && flags != INSTANCEOF {
        return Err(NativeError::value_error(format!(
            "{reflector}::getAttributes(): Argument #2 ($flags) must be a valid attribute filter flag"
        )));
    }
    let name = args::string(args, 0);
    let instance_of = if flags == INSTANCEOF {
        name.map(|name| name.to_string_lossy())
    } else {
        None
    };
    let Some(instance_of) = instance_of else {
        return list_exact(context, attributes, name.map(|name| name.as_bytes()));
    };
    lookup(context, &instance_of, || {
        format!("Class \"{instance_of}\" not found")
    })
    .await?;
    let mut result = PhpArray::with_capacity(attributes.len());
    for info in attributes {
        if is_instance_of(context, &info.name, &instance_of).await? {
            result.push(attribute_object(context, attributes, info)?)?;
        }
    }
    Ok(result.into())
}

/// `getAttributes()` without a filter, or with the exact name of the
/// attributes to list.
pub(crate) fn quiet_list(
    env: &mut dyn MethodEnv,
    attributes: &[Rc<AttributeInfo>],
    arguments: &[Option<Value>],
) -> Option<Value> {
    if attributes.is_empty() && accepts_empty_filter(arguments) {
        return Some(Value::from(PhpArray::new()));
    }
    let name = match arguments {
        [] | [Some(Value::Null)] | [Some(Value::Null), Some(Value::Int(0 | INSTANCEOF))] => None,
        [Some(name)] | [Some(name), Some(Value::Int(0))] => Some(name.as_str_bytes()?),
        _ => return None,
    };
    let mut result = PhpArray::with_capacity(attributes.len());
    for info in attributes {
        if name.is_none_or(|name| name.eq_ignore_ascii_case(info.name.as_bytes())) {
            let state = reflected(attributes, info);
            let names = std::slice::from_ref(&info.name_value);
            result
                .push(crate::quiet_reflector(
                    env,
                    ReflectorKind::Attribute,
                    names,
                    state,
                )?)
                .ok()?;
        }
    }
    Some(result.into())
}

pub(crate) fn list_exact(
    context: &mut dyn Context,
    attributes: &[Rc<AttributeInfo>],
    name: Option<&[u8]>,
) -> NativeResult {
    let mut result = PhpArray::with_capacity(attributes.len());
    for info in attributes {
        if name.is_none_or(|name| name.eq_ignore_ascii_case(info.name.as_bytes())) {
            result.push(attribute_object(context, attributes, info)?)?;
        }
    }
    Ok(result.into())
}

fn attribute_object(
    context: &mut dyn Context,
    attributes: &[Rc<AttributeInfo>],
    info: &Rc<AttributeInfo>,
) -> NativeResult {
    allocate_reflector(
        context,
        ReflectorKind::Attribute,
        std::slice::from_ref(&info.name_value),
        reflected(attributes, info),
    )
}

fn reflected(attributes: &[Rc<AttributeInfo>], info: &Rc<AttributeInfo>) -> ReflectedAttribute {
    let repeated = attributes.len() > 1
        && attributes
            .iter()
            .filter(|item| info.name.eq_ignore_ascii_case(&item.name))
            .nth(1)
            .is_some();
    ReflectedAttribute {
        info: Rc::clone(info),
        repeated,
    }
}

async fn is_instance_of(
    context: &mut dyn Context,
    class: &str,
    target: &str,
) -> Result<bool, NativeError> {
    let mut next = Some(class.to_owned());
    while let Some(name) = next {
        let info = match engine(context)?.reflect_class(&name).await {
            Ok(class) => class,
            Err(error) if missing_class(&error) => return Ok(false),
            Err(error) => return Err(error),
        };
        if info
            .name
            .eq_ignore_ascii_case(target.trim_start_matches('\\'))
            || info
                .interfaces
                .iter()
                .any(|name| name.eq_ignore_ascii_case(target.trim_start_matches('\\')))
        {
            return Ok(true);
        }
        next = info.parent.clone();
    }
    Ok(false)
}

fn instantiate(
    context: &mut dyn Context,
    this: Option<Rc<Object>>,
    _: Vec<Value>,
) -> LocalFuture<'_, NativeResult> {
    Box::pin(async move {
        let attr = attribute(this.as_ref())?;
        let name = &attr.info.name;
        let class = lookup(context, name, || {
            format!("Attribute class \"{name}\" not found")
        })
        .await?;
        let marker = class
            .attributes
            .iter()
            .find(|info| info.name.eq_ignore_ascii_case("Attribute"));
        let flags = if let Some(flags) =
            builtin_flags(&class.name).filter(|_| class.extension.as_deref() == Some("Core"))
        {
            flags
        } else if let Some(marker) = marker {
            marker_flags(context, marker).await?
        } else {
            return Err(NativeError::error(format!(
                "Attempting to use non-attribute class \"{name}\" as attribute"
            )));
        };
        check_target(&attr, flags)?;
        let values = arguments(context, &attr.info).await?;
        if let Some(value) =
            engine(context)?.reflect_construct_plain(&class, ConstructionArguments::Array(&values))
        {
            return Ok(value);
        }
        context.push_callback_frame("ReflectionAttribute->newInstance", this, Vec::new());
        let result = match engine(context) {
            Ok(engine) => {
                engine
                    .reflect_construct_attribute(&class, values, attr.info.site.clone())
                    .await
            }
            Err(error) => Err(error),
        };
        context.pop_callback_frame();
        result
    })
}

/// The attribute `newInstance()` makes an instance of, when its class is
/// loaded and PHP accepts it where it is.
#[inline(never)]
fn accepted(context: &mut dyn Context, this: &Rc<Object>) -> Option<(u32, Rc<AttributeInfo>)> {
    let attr = attribute(Some(this)).ok()?;
    let reflection = engine(context).ok()?;
    let class = reflection.reflect_loaded_class(&attr.info.name)?;
    let flags = literal_flags(&class, |initializer| {
        reflection.reflect_initializer_literal(initializer)
    })?;
    check_target(&attr, flags).ok()?;
    Some((class.id, attr.info))
}

/// `newInstance()` of such an attribute whose constructor only stores its
/// arguments.
fn instantiate_quietly(
    env: &mut dyn MethodEnv,
    this: Option<&Rc<Object>>,
    _: &str,
    _: &[Option<Value>],
) -> Option<Value> {
    let attr = crate::quiet_state::<ReflectedAttribute>(this)?;
    let class = env.class_info(attr.info.name.as_bytes())?;
    if !class.only_stores_arguments {
        return None;
    }
    let literal = |initializer: &Initializer| env.initializer_literal(initializer).cloned();
    let flags = literal_flags(&class, literal)?;
    check_target(&attr, flags).ok()?;
    // As many as such a constructor has at most.
    let mut values = [const { Value::Null }; 4];
    let values = values.get_mut(..attr.info.arguments.len())?;
    for (value, (_, argument)) in values.iter_mut().zip(&attr.info.arguments) {
        *value = match argument {
            AttributeValue::Literal(value) => value.clone(),
            AttributeValue::Expression(initializer) => literal(initializer)?,
        };
    }
    env.construct_plain(
        class.id,
        ConstructionArguments::Attribute(&attr.info, values),
    )
}

/// The flags of an attribute class whose `#[Attribute]` has a literal
/// argument or none.
fn literal_flags(
    class: &ClassInfo,
    literal: impl FnOnce(&Initializer) -> Option<Value>,
) -> Option<i64> {
    let marker = class
        .attributes
        .iter()
        .find(|info| info.name.eq_ignore_ascii_case("Attribute"))?;
    let Some((_, argument)) = marker.arguments.first() else {
        return Some(127);
    };
    let value = match argument {
        AttributeValue::Literal(value) => value.clone(),
        AttributeValue::Expression(initializer) => literal(initializer)?,
    };
    let Value::Int(flags) = value else {
        return None;
    };
    flags_value(flags).ok()
}

fn check_target(attr: &ReflectedAttribute, flags: i64) -> Result<(), NativeError> {
    let name = &attr.info.name;
    if flags & attr.info.target as i64 == 0 {
        let targets = target_names(flags);
        return Err(NativeError::error(format!(
            "Attribute \"{name}\" cannot target {} (allowed targets: {targets})",
            attr.info.target.name()
        )));
    }
    if let Some(error) = &attr.info.validation_error {
        return Err(NativeError::error(error.clone()));
    }
    if attr.repeated && flags & REPEATABLE == 0 {
        return Err(NativeError::error(format!(
            "Attribute \"{name}\" must not be repeated"
        )));
    }
    Ok(())
}

/// Zend reads only the marker's first stored argument and requires an integer.
async fn marker_flags(
    context: &mut dyn Context,
    marker: &AttributeInfo,
) -> Result<i64, NativeError> {
    let Some((_, argument)) = marker.arguments.first() else {
        return Ok(127);
    };
    let value = argument_value(context, argument).await?;
    let Value::Int(flags) = value else {
        let actual = match value {
            Value::Boolean(value) => value.get().to_string(),
            other => other.type_name(),
        };
        return Err(NativeError::error(format!(
            "Attribute::__construct(): Argument #1 ($flags) must be of type int, {actual} given"
        )));
    };
    flags_value(flags)
}

fn flags_value(flags: i64) -> Result<i64, NativeError> {
    let flags = flags as u32;
    if flags & !255 != 0 {
        return Err(NativeError::error("Invalid attribute flags specified"));
    }
    Ok(i64::from(flags))
}

async fn argument_value(context: &mut dyn Context, argument: &AttributeValue) -> NativeResult {
    match argument {
        AttributeValue::Expression(initializer) => {
            engine(context)?.reflect_evaluate(initializer.clone()).await
        }
        AttributeValue::Literal(value) => Ok(value.clone()),
    }
}

/// Literal arguments need only a fresh PHP array.
fn literal_arguments(object: &Object, args: &[Option<Value>]) -> Option<Value> {
    if !args.is_empty() {
        return None;
    }
    known_arguments(object, |_| None)
}

/// The same with the expressions that this request found to be literals.
fn quiet_arguments(
    env: &mut dyn MethodEnv,
    this: Option<&Rc<Object>>,
    _: &str,
    _: &[Option<Value>],
) -> Option<Value> {
    known_arguments(this?, |initializer| {
        env.initializer_literal(initializer).cloned()
    })
}

/// The same the first time a request reads them.
fn ready_arguments(
    context: &mut dyn Context,
    this: &Rc<Object>,
    _: &[Value],
) -> Option<NativeResult> {
    let reflection = engine(context).ok()?;
    known_arguments(this, |initializer| {
        reflection.reflect_initializer_literal(initializer)
    })
    .map(Ok)
}

/// Any other expression can run PHP, so leave the entire list to the
/// evaluator on encountering one.
fn known_arguments(
    object: &Object,
    mut literal: impl FnMut(&Initializer) -> Option<Value>,
) -> Option<Value> {
    let native = object.native.try_borrow().ok()?;
    let attribute = native.as_ref()?.downcast_ref::<ReflectedAttribute>()?;
    let mut result = PhpArray::with_capacity(attribute.info.arguments.len());
    for (name, value) in &attribute.info.arguments {
        let value = match value {
            AttributeValue::Literal(value) => value.clone(),
            AttributeValue::Expression(initializer) => literal(initializer)?,
        };
        append_argument(&mut result, name.as_deref(), value).ok()?;
    }
    Some(result.into())
}

fn append_argument(
    result: &mut PhpArray,
    name: Option<&str>,
    value: Value,
) -> Result<(), NativeError> {
    match name {
        Some(name) => {
            result.insert(ArrayKey::str(name), value);
        }
        None => {
            result.push(value)?;
        }
    }
    Ok(())
}

async fn arguments(
    context: &mut dyn Context,
    attribute: &AttributeInfo,
) -> Result<PhpArray, NativeError> {
    let mut result = PhpArray::with_capacity(attribute.arguments.len());
    for (name, argument) in &attribute.arguments {
        let value = argument_value(context, argument).await?;
        append_argument(&mut result, name.as_deref(), value)?;
    }
    Ok(result)
}

fn missing_class(error: &NativeError) -> bool {
    matches!(error, NativeError::Throw { class: "ReflectionException", message, .. }
        if message.starts_with("Class \"") && message.ends_with("\" does not exist"))
}

async fn lookup(
    context: &mut dyn Context,
    name: &str,
    missing: impl FnOnce() -> String,
) -> Result<Rc<phera_extension_api::reflection::ClassInfo>, NativeError> {
    engine(context)?.reflect_class(name).await.map_err(|error| {
        if missing_class(&error) {
            NativeError::error(missing())
        } else {
            error
        }
    })
}
