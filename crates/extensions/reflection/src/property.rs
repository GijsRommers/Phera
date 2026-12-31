//! `ReflectionProperty::setValue($object, $value)` bypasses ordinary property visibility.

use phera_extension_api::value::Shared;
use std::rc::Rc;

use phera_extension_api::reflection::lazy::LazyPropertyOperation;
use phera_extension_api::reflection::{
    ClassSelector, MemberInfo, MemberKind, PropertyHookKind, PropertyRead, PropertyWrite,
};
use phera_extension_api::{
    ArrayKey, ClassEntry, ConstantValue, Context, MethodEntry, NativeError, NativeResult, Object,
    Param, ParamType, PhpArray, Registry, Value, args,
};

use crate::class::NAME_PROPERTY;
use crate::member::{
    ACCESS, CLASS_ARGUMENT, CLASS_PROPERTY, accessible, attributes, construct, data, declaring,
    doc_comment, reflected,
};
use crate::{UNCLONEABLE, engine};

const OBJECT: &[Param] = const {
    &[Param::new("object", ParamType::Object)
        .nullable()
        .with_default(ConstantValue::Null)]
};
const HOOK: &[Param] = const { &[Param::new("type", ParamType::Class("PropertyHookType"))] };
const HOOKS: [PropertyHookKind; 2] = [PropertyHookKind::Get, PropertyHookKind::Set];
const RAW_OBJECT: &[Param] = const { &[Param::new("object", ParamType::Object)] };

pub(crate) fn register(registry: &mut Registry) {
    use ConstantValue::Int;
    registry.class(ClassEntry {
        interfaces: &["Reflector"],
        properties: const { &[NAME_PROPERTY, CLASS_PROPERTY] },
        constants: const {
            &[
                ("IS_STATIC", Int(16)),
                ("IS_READONLY", Int(128)),
                ("IS_PUBLIC", Int(1)),
                ("IS_PROTECTED", Int(2)),
                ("IS_PRIVATE", Int(4)),
                ("IS_ABSTRACT", Int(64)),
                ("IS_PROTECTED_SET", Int(2048)),
                ("IS_PRIVATE_SET", Int(4096)),
                ("IS_VIRTUAL", Int(512)),
                ("IS_FINAL", Int(32)),
            ]
        },
        methods: const {
            &[
                MethodEntry::public_async(
                    "__construct",
                    const { &[CLASS_ARGUMENT, Param::new("property", ParamType::String)] },
                    |c, o, a| construct(c, o, a, MemberKind::Property),
                )
                .with_ready(|c, o, a| {
                    crate::member::construct_loaded(c, o, a, MemberKind::Property)
                })
                .with_quiet(crate::member::construct_known_property),
                getter!("getName", |m: &Rc<MemberInfo>| m
                    .property_names
                    .as_ref()
                    .map_or_else(
                        || Value::from(m.name.as_str()),
                        |names| names[0].clone()
                    )),
                MethodEntry::public("getMangledName", &[], |_, o, _| {
                    data(o, |m| {
                        Value::from(match m.modifiers & 7 {
                            4 => format!("\0{}\0{}", m.class, m.name),
                            2 => format!("\0*\0{}", m.name),
                            _ => m.name.clone(),
                        })
                    })
                }),
                getter!("getModifiers", |m: &Rc<MemberInfo>| Value::Int(m.modifiers)),
                getter!("isPublic", |m: &Rc<MemberInfo>| Value::Bool(
                    m.modifiers & 1 != 0
                )),
                getter!("isProtected", |m: &Rc<MemberInfo>| Value::Bool(
                    m.modifiers & 2 != 0
                )),
                getter!("isPrivate", |m: &Rc<MemberInfo>| Value::Bool(
                    m.modifiers & 4 != 0
                )),
                getter!("isStatic", |m: &Rc<MemberInfo>| Value::Bool(
                    m.modifiers & 16 != 0
                )),
                getter!("isFinal", |m: &Rc<MemberInfo>| Value::Bool(
                    m.modifiers & 32 != 0
                ))
                .returning("bool"),
                getter!("isAbstract", |m: &Rc<MemberInfo>| Value::Bool(
                    m.modifiers & 64 != 0
                ))
                .returning("bool"),
                getter!("isReadOnly", |m: &Rc<MemberInfo>| Value::Bool(
                    m.modifiers & 128 != 0
                )),
                getter!("isVirtual", |m: &Rc<MemberInfo>| Value::Bool(
                    m.modifiers & 512 != 0
                ))
                .returning("bool"),
                getter!("isProtectedSet", |m: &Rc<MemberInfo>| Value::Bool(
                    m.modifiers & 2048 != 0
                )),
                getter!("isPrivateSet", |m: &Rc<MemberInfo>| Value::Bool(
                    m.modifiers & 4096 != 0
                )),
                getter!("isDefault", |m: &Rc<MemberInfo>| Value::Bool(!m.dynamic)),
                getter!("isDynamic", |m: &Rc<MemberInfo>| Value::Bool(m.dynamic)),
                getter!("isPromoted", |m: &Rc<MemberInfo>| Value::Bool(m.promoted)),
                getter!("hasDefaultValue", |m: &Rc<MemberInfo>| Value::Bool(
                    m.has_default
                )),
                MethodEntry::public("getDefaultValue", &[], default_value),
                MethodEntry::public("getValue", OBJECT, |c, o, a| {
                    read(c, o, a, PropertyRead::Value, "getValue")
                })
                .with_direct(crate::property_slots::get_value),
                MethodEntry::public("isInitialized", OBJECT, |c, o, a| {
                    read(c, o, a, PropertyRead::Initialized, "isInitialized")
                })
                .with_direct(crate::property_slots::is_initialized),
                MethodEntry::public("getRawValue", RAW_OBJECT, |c, o, a| {
                    read(c, o, a, PropertyRead::Raw, "getRawValue")
                })
                .returning("mixed")
                .with_direct(crate::property_slots::get_raw_value),
                MethodEntry::public(
                    "setRawValue",
                    const {
                        &[
                            Param::new("object", ParamType::Object),
                            Param::new("value", ParamType::Mixed),
                        ]
                    },
                    |c, o, a| {
                        let member = reflected(o)?;
                        if member.modifiers & 16 != 0 {
                            return Err(crate::exception(
                                "May not use setRawValue on static properties",
                            ));
                        }
                        set_raw(c, member, a)
                    },
                )
                .returning("void")
                .with_direct(crate::property_slots::set_raw_value),
                MethodEntry::public_async(
                    "setRawValueWithoutLazyInitialization",
                    const { &[crate::lazy::OBJECT, Param::new("value", ParamType::Mixed)] },
                    crate::lazy::write_property,
                )
                .returning("void")
                .with_direct(crate::property_slots::set_raw_value),
                MethodEntry::public(
                    "skipLazyInitialization",
                    const { &[crate::lazy::OBJECT] },
                    |c, o, a| crate::lazy::property(c, o, a, LazyPropertyOperation::Skip),
                )
                .returning("void"),
                MethodEntry::public("isLazy", const { &[crate::lazy::OBJECT] }, |c, o, a| {
                    crate::lazy::property(c, o, a, LazyPropertyOperation::IsLazy)
                })
                .returning("bool")
                .with_direct(crate::property_slots::is_lazy),
                MethodEntry::public(
                    "setValue",
                    const {
                        &[
                            Param::new("objectOrValue", ParamType::Mixed)
                                .arity_checked_by_handler(),
                            Param::new("value", ParamType::Mixed).optional(),
                        ]
                    },
                    set_value,
                )
                .with_direct(crate::property_slots::set_value),
                getter!("hasType", |m: &Rc<MemberInfo>| Value::Bool(
                    m.declared_type.is_some()
                )),
                MethodEntry::public("getType", &[], |c, o, _| {
                    crate::types::make(c, reflected(o)?.declared_type.as_ref())
                })
                .with_quiet(|env, this, _, _| {
                    let property = reflected(this).ok()?;
                    crate::types::quiet_make(env, property.declared_type.as_ref())
                }),
                MethodEntry::public("getSettableType", &[], |c, o, _| {
                    let ty = engine(c)?.reflect_property_settable_type(&*reflected(o)?);
                    crate::types::make(c, ty.as_ref())
                })
                .returning("?ReflectionType"),
                MethodEntry::public("hasHooks", &[], |c, o, _| {
                    let member = reflected(o)?;
                    let engine = engine(c)?;
                    Ok(Value::Bool(HOOKS.iter().any(|kind| {
                        engine.reflect_property_hook(&member, *kind).is_some()
                    })))
                })
                .returning("bool"),
                MethodEntry::public("getHooks", &[], |c, o, _| {
                    let member = reflected(o)?;
                    let mut hooks = PhpArray::new();
                    for kind in HOOKS {
                        if let Some(target) = engine(c)?.reflect_property_hook(&member, kind) {
                            hooks.insert(
                                ArrayKey::str(kind.name()),
                                crate::function::make(c, target)?,
                            );
                        }
                    }
                    Ok(Value::from(hooks))
                })
                .returning("array"),
                MethodEntry::public("hasHook", HOOK, |c, o, a| {
                    let member = reflected(o)?;
                    let kind = hook_kind(a)?;
                    Ok(Value::Bool(
                        engine(c)?.reflect_property_hook(&member, kind).is_some(),
                    ))
                })
                .returning("bool"),
                MethodEntry::public("getHook", HOOK, |c, o, a| {
                    let member = reflected(o)?;
                    let kind = hook_kind(a)?;
                    match engine(c)?.reflect_property_hook(&member, kind) {
                        Some(target) => crate::function::make(c, target),
                        None => Ok(Value::Null),
                    }
                })
                .returning("?ReflectionMethod"),
                getter!("getDocComment", |m: &Rc<MemberInfo>| doc_comment(m)),
                MethodEntry::public("setAccessible", ACCESS, |_, o, _| {
                    reflected(o)?;
                    Ok(Value::Null)
                })
                .with_preparation(|c, _, _| accessible(c, "ReflectionProperty")),
                MethodEntry::public_async("getDeclaringClass", &[], declaring).with_quiet(
                    |env, this, _, _| {
                        crate::class::quiet_class(env, &crate::member::reflected(this).ok()?.class)
                    },
                ),
                MethodEntry::public_async("getAttributes", crate::attribute::FILTER, |c, o, a| {
                    attributes(c, o, a, "ReflectionProperty")
                })
                .with_quiet(crate::member::quiet_attributes),
                MethodEntry::public("__toString", &[], |_, o, _| {
                    data(o, |m| Value::from(format!("Property [ ${} ]\n", m.name)))
                })
                .returning("string"),
            ]
        },
        hooks: Some(&UNCLONEABLE),
        ..ClassEntry::class("ReflectionProperty")
    });
}

fn read(
    context: &mut dyn Context,
    this: Option<&Shared<Object>>,
    args: &[Value],
    mode: PropertyRead,
    method: &str,
) -> NativeResult {
    let member = reflected(this)?;
    let object = args::object(args, 0).cloned();
    if method == "getRawValue" {
        if object
            .as_ref()
            .is_some_and(|object| !object.class.is_instance_of(&member.lookup_class))
        {
            return Err(crate::exception(
                "Given object is not an instance of the class this property was declared in",
            ));
        }
        if member.modifiers & 16 != 0 {
            return Err(crate::exception(
                "May not use getRawValue on static properties",
            ));
        }
    }
    if member.modifiers & 16 == 0 && object.is_none() {
        return Err(NativeError::type_error(format!(
            "ReflectionProperty::{method}(): Argument #1 ($object) must be provided for instance properties"
        )));
    }
    if member.dynamic
        && let Some(object) = object
    {
        if matches!(mode, PropertyRead::Value) {
            return crate::class_members::with_instance(context, object, move |context, object| {
                read_dynamic(context, &member, object, mode)
            });
        }
        return read_dynamic(context, &member, object, mode);
    }
    engine(context)?.reflect_property_read(&member, object, mode)
}

fn read_dynamic(
    context: &mut dyn Context,
    member: &MemberInfo,
    object: Shared<Object>,
    mode: PropertyRead,
) -> NativeResult {
    if let Some(actual) = declared_property(context, &object, &member.name)? {
        if matches!(mode, PropertyRead::Raw) && actual.modifiers & 16 != 0 {
            return Err(crate::exception(
                "May not use getRawValue on static properties",
            ));
        }
        return engine(context)?.reflect_property_read(&actual, Some(object), mode);
    }
    let value = object.get(&ArrayKey::str(member.name.as_str()));
    if matches!(mode, PropertyRead::Initialized) {
        Ok(Value::Bool(value.is_some()))
    } else if let Some(value) = value {
        Ok(value.deref().clone())
    } else {
        let class = object
            .class
            .name()
            .split_once('\0')
            .map_or(object.class.name(), |(name, _)| name);
        context.warning(format!("Undefined property: {class}::${}", member.name));
        Ok(Value::Null)
    }
}

fn default_value(
    context: &mut dyn Context,
    this: Option<&Shared<Object>>,
    _: &[Value],
) -> NativeResult {
    let member = reflected(this)?;
    if !member.has_default {
        context.deprecated("ReflectionProperty::getDefaultValue() for a property without a default value is deprecated, use ReflectionProperty::hasDefaultValue() to check if the default value exists".into());
        return Ok(Value::Null);
    }
    engine(context)?.reflect_property_read(&member, None, PropertyRead::Default)
}

fn hook_kind(args: &[Value]) -> Result<PropertyHookKind, NativeError> {
    let name = args::object(args, 0).and_then(|object| object.get(&ArrayKey::str("name")));
    match name.as_ref().and_then(Value::as_str_bytes) {
        Some(b"Get") => Ok(PropertyHookKind::Get),
        Some(b"Set") => Ok(PropertyHookKind::Set),
        _ => Err(NativeError::type_error("Expected a PropertyHookType case")),
    }
}

fn declared_property(
    context: &mut dyn Context,
    object: &Object,
    name: &str,
) -> Result<Option<Rc<MemberInfo>>, NativeError> {
    Ok(engine(context)?
        .reflect_members(
            ClassSelector::Name(object.class.name()),
            MemberKind::Property,
        )
        .iter()
        .find(|candidate| candidate.name == name)
        .cloned())
}

fn set_raw(context: &mut dyn Context, member: Rc<MemberInfo>, args: &[Value]) -> NativeResult {
    let object = args::object(args, 0).cloned();
    let value = args.get(1).cloned().unwrap_or_default();
    if let Some(object) = object.as_ref()
        && (member.dynamic || !object.class.is_instance_of(&member.class))
        && let Some(actual) = declared_property(context, object, &member.name)?
    {
        if actual.modifiers & 16 != 0 {
            return Err(crate::exception(
                "May not use setRawValue on static properties",
            ));
        }
        return engine(context)?.reflect_property_write(
            &actual,
            Some(object.clone()),
            value,
            PropertyWrite::Raw,
        );
    }
    if member.dynamic
        && let Some(object) = object
    {
        return engine(context)?.reflect_dynamic_property_write(object, &member.name, value);
    }
    engine(context)?.reflect_property_write(&member, object, value, PropertyWrite::Raw)
}

fn set_value(
    context: &mut dyn Context,
    this: Option<&Shared<Object>>,
    args: &[Value],
) -> NativeResult {
    let member = reflected(this)?;
    let (object, value) = write_arguments(context, &member, args)?;
    if member.dynamic
        && let Some(object) = object
    {
        engine(context)?.reflect_dynamic_property_write(object, &member.name, value)
    } else {
        engine(context)?.reflect_property_write(&member, object, value, PropertyWrite::Value)
    }
}

fn write_arguments(
    context: &mut dyn Context,
    member: &MemberInfo,
    args: &[Value],
) -> Result<(Option<Shared<Object>>, Value), NativeError> {
    let (object, value) = match args {
        [value] if member.modifiers & 16 != 0 => {
            context.deprecated(
                "Calling ReflectionProperty::setValue() with a single argument is deprecated"
                    .into(),
            );
            (None, value)
        }
        [_, value] if member.modifiers & 16 != 0 => (None, value),
        [Value::Object(object), value] => (Some(object.clone()), value),
        [first, _] => {
            return Err(NativeError::type_error(format!(
                "ReflectionProperty::setValue(): Argument #1 ($objectOrValue) must be of type object, {} given",
                first.value_name()
            )));
        }
        _ => {
            return Err(NativeError::throw(
                "ArgumentCountError",
                format!(
                    "ReflectionProperty::setValue() expects exactly 2 arguments, {} given",
                    args.len()
                ),
            ));
        }
    };
    Ok((object, value.clone()))
}
