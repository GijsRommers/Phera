//! `ReflectionClass` exposes class identity, source locations and construction.

use phera_extension_api::value::{Shared, WeakValue};
use std::{borrow::Cow, rc::Rc};

use phera_extension_api::reflection::lazy::{SKIP_DESTRUCTOR, SKIP_INITIALIZATION_ON_SERIALIZE};
use phera_extension_api::reflection::{
    ClassInfo, ConstructionArguments, ReflectedClassKind, ReflectorKind,
};
use phera_extension_api::{
    ArrayKey, ClassEntry, ConstantValue, Context, DependsOn, LocalFuture, MethodEntry, NativeError,
    NativeResult, Object, Param, ParamType, PhpArray, PropertyEntry, PropertyType, Registry, Value,
    Visibility, args,
};

use crate::{
    UNCLONEABLE, allocate_reflector, bind_value, engine, exception, inspect, load, receiver,
};

pub(crate) const NAME_PROPERTY: PropertyEntry =
    PropertyEntry::typed("name", PropertyType::String, Visibility::Public);

#[derive(Clone)]
pub(crate) struct ReflectedClass {
    pub info: Rc<ClassInfo>,
    pub object: Option<WeakValue<Object>>,
}

pub(crate) fn register(registry: &mut Registry) {
    use ConstantValue::Int;
    registry.class(ClassEntry {
        interfaces: &["Stringable", "Reflector"],
        properties: const { &[NAME_PROPERTY] },
        constants: const {
            &[
                ("IS_IMPLICIT_ABSTRACT", Int(16)),
                ("IS_EXPLICIT_ABSTRACT", Int(64)),
                ("IS_FINAL", Int(32)),
                ("IS_READONLY", Int(65536)),
                (
                    "SKIP_INITIALIZATION_ON_SERIALIZE",
                    Int(SKIP_INITIALIZATION_ON_SERIALIZE),
                ),
                ("SKIP_DESTRUCTOR", Int(SKIP_DESTRUCTOR)),
            ]
        },
        methods: &METHODS,
        hooks: Some(&UNCLONEABLE),
        ..ClassEntry::class("ReflectionClass")
    });
    registry.class(ClassEntry {
        parent: Some("ReflectionClass"),
        methods: const {
            &[MethodEntry::public_async(
                "__construct",
                const { &[Param::new("object", ParamType::Object)] },
                construct,
            )
            .with_ready(construct_loaded)
            .with_quiet(|env, this, _, args| {
                let [Some(target @ Value::Object(object))] = args else {
                    return None;
                };
                let info = env.class_info(object.class.name().as_bytes())?;
                let this = this.filter(|this| this.native.try_borrow_mut().is_ok())?;
                bind_class(this, target, info).ok()
            })]
        },
        ..ClassEntry::class("ReflectionObject")
    });
}

const IDENTITY_METHODS: &[MethodEntry] = const {
    &[
        MethodEntry::public_async(
            "__construct",
            const { &[Param::new("objectOrClass", ParamType::ObjectOrString)] },
            construct,
        )
        .with_ready(construct_loaded)
        .with_quiet(|env, this, _, args| {
            let [Some(target)] = args else {
                return None;
            };
            let info = env.class_info(target_name(target)?)?;
            let object = this?;
            if object.class.name() != "ReflectionClass" {
                return None;
            }
            let name = info.name_value.clone();
            *object.native.try_borrow_mut().ok()? = Some(Box::new(info));
            object.update(|properties| properties.set_slot(0, name));
            Some(Value::Null)
        })
        .depends_on(DependsOn::Arguments),
        MethodEntry::public("getName", &[], |_, o, _| {
            data(o, |r| crate::frameless::class_name(r).clone())
        })
        .with_direct(|o, a| direct(o, a, |r| crate::frameless::class_name(r).clone()))
        .depends_on(DependsOn::Arguments),
        MethodEntry::public("getShortName", &[], |_, o, _| {
            data(o, |r| Value::from(split(&r.name).1))
        })
        .with_direct(|o, a| direct(o, a, |r| Value::from(split(&r.name).1)))
        .depends_on(DependsOn::Arguments),
        MethodEntry::public("getNamespaceName", &[], |_, o, _| {
            data(o, |r| Value::from(split(&r.name).0))
        })
        .with_direct(|o, a| direct(o, a, |r| Value::from(split(&r.name).0)))
        .depends_on(DependsOn::Arguments),
        MethodEntry::public("inNamespace", &[], |_, o, _| {
            data(o, |r| Value::Bool(!split(&r.name).0.is_empty()))
        })
        .with_direct(|o, a| direct(o, a, |r| Value::Bool(!split(&r.name).0.is_empty())))
        .depends_on(DependsOn::Arguments),
        MethodEntry::public("isInternal", &[], |_, o, _| {
            data(o, |r| Value::Bool(r.source.is_none()))
        })
        .with_direct(|o, a| direct(o, a, |r| Value::Bool(r.source.is_none()))),
        MethodEntry::public("isUserDefined", &[], |_, o, _| {
            data(o, |r| Value::Bool(r.source.is_some()))
        })
        .with_direct(|o, a| direct(o, a, |r| Value::Bool(r.source.is_some()))),
        MethodEntry::public("isAnonymous", &[], |_, o, _| {
            data(o, |r| Value::Bool(r.anonymous))
        })
        .with_direct(|o, a| direct(o, a, |r| Value::Bool(r.anonymous))),
        MethodEntry::public("isInstantiable", &[], |_, o, _| {
            data(o, |r| Value::Bool(crate::frameless::is_instantiable(r)))
        })
        .with_direct(|o, a| direct(o, a, |r| Value::Bool(crate::frameless::is_instantiable(r)))),
        MethodEntry::public("isCloneable", &[], |_, o, _| {
            data(o, |r| Value::Bool(r.cloneable))
        })
        .with_direct(|o, a| direct(o, a, |r| Value::Bool(r.cloneable))),
        MethodEntry::public("isIterable", &[], |_, o, _| {
            data(o, |r| Value::Bool(r.iterable))
        })
        .with_direct(|o, a| direct(o, a, |r| Value::Bool(r.iterable))),
        MethodEntry::public("isIterateable", &[], |_, o, _| {
            data(o, |r| Value::Bool(r.iterable))
        })
        .with_direct(|o, a| direct(o, a, |r| Value::Bool(r.iterable))),
        MethodEntry::public("isAbstract", &[], |_, o, _| {
            data(o, |r| Value::Bool(crate::frameless::class_is_abstract(r)))
        })
        .with_direct(|o, a| {
            direct(o, a, |r| {
                Value::Bool(crate::frameless::class_is_abstract(r))
            })
        }),
        MethodEntry::public("isFinal", &[], |_, o, _| {
            data(o, |r| Value::Bool(r.modifiers & 32 != 0))
        })
        .with_direct(|o, a| direct(o, a, |r| Value::Bool(r.modifiers & 32 != 0))),
        MethodEntry::public("isReadOnly", &[], |_, o, _| {
            data(o, |r| Value::Bool(r.modifiers & 65536 != 0))
        })
        .with_direct(|o, a| direct(o, a, |r| Value::Bool(r.modifiers & 65536 != 0))),
        MethodEntry::public("isInterface", &[], |_, o, _| {
            data(o, |r| Value::Bool(crate::frameless::is_interface(r)))
        })
        .with_direct(|o, a| direct(o, a, |r| Value::Bool(crate::frameless::is_interface(r)))),
        MethodEntry::public("isTrait", &[], |_, o, _| {
            data(o, |r| Value::Bool(r.kind == ReflectedClassKind::Trait))
        })
        .with_direct(|o, a| direct(o, a, |r| Value::Bool(r.kind == ReflectedClassKind::Trait))),
        MethodEntry::public("isEnum", &[], |_, o, _| {
            data(o, |r| Value::Bool(r.kind == ReflectedClassKind::Enum))
        })
        .with_direct(|o, a| direct(o, a, |r| Value::Bool(r.kind == ReflectedClassKind::Enum))),
        MethodEntry::public("getModifiers", &[], |_, o, _| {
            data(o, |r| Value::Int(r.modifiers))
        })
        .with_direct(|o, a| direct(o, a, |r| Value::Int(r.modifiers))),
        shared_getter!("getFileName", |r| {
            r.source
                .as_ref()
                .map_or(Value::Bool(false), |s| Value::from(s.file.as_str()))
        }),
        shared_getter!("getStartLine", |r| {
            r.source
                .as_ref()
                .map_or(Value::Bool(false), |s| Value::Int(s.start_line.into()))
        }),
        shared_getter!("getEndLine", |r| {
            r.source
                .as_ref()
                .map_or(Value::Bool(false), |s| Value::Int(s.end_line.into()))
        }),
        shared_getter!("getDocComment", |r| {
            r.source
                .as_ref()
                .and_then(|s| s.doc_comment.as_ref())
                .map_or(Value::Bool(false), |doc| Value::from(doc.clone()))
        }),
        shared_getter!("getExtensionName", |r| {
            r.extension
                .as_ref()
                .map_or(Value::Bool(false), |name| Value::from(name.as_str()))
        }),
        MethodEntry::public(
            "isInstance",
            const { &[Param::new("object", ParamType::Object)] },
            |_, o, a| {
                data(o, |r| {
                    Value::Bool(
                        args::object(a, 0)
                            .is_some_and(|object| object.class.is_instance_of(&r.name)),
                    )
                })
            },
        )
        .with_direct(|o, a| {
            let [Some(Value::Object(object))] = a else {
                return None;
            };
            direct(o, &[], |r| {
                Value::Bool(object.class.is_instance_of(&r.name))
            })
        }),
        MethodEntry::public_async("getParentClass", &[], parent).with_quiet(|env, this, _, _| {
            inspect_class(this, |class| match &class.parent {
                Some(name) => quiet_class(env, name),
                None => Some(Value::Bool(false)),
            })
            .ok()?
        }),
        shared_getter!("getInterfaceNames", |r| names(&r.interfaces)),
        shared_getter!("getTraitNames", |r| names(&r.traits)),
        MethodEntry::public("getTraitAliases", &[], aliases),
        MethodEntry::public_async("getInterfaces", &[], |c, o, _| {
            relations(c, o, |r| &r.interfaces)
        })
        .with_quiet(|_, this, _, _| no_relations(this, |r| &r.interfaces)),
        MethodEntry::public_async("getTraits", &[], |c, o, _| relations(c, o, |r| &r.traits))
            .with_quiet(|_, this, _, _| no_relations(this, |r| &r.traits)),
        MethodEntry::public_async(
            "isSubclassOf",
            const {
                &[Param::new(
                    "class",
                    ParamType::ClassUnion("ReflectionClass|string"),
                )]
            },
            |c, o, a| relationship(c, o, a, Relationship::Subclass),
        )
        .with_quiet(|env, this, _, args| {
            quiet_relationship(env, this, args, Relationship::Subclass)
        }),
        MethodEntry::public_async(
            "implementsInterface",
            const {
                &[Param::new(
                    "interface",
                    ParamType::ClassUnion("ReflectionClass|string"),
                )]
            },
            |c, o, a| relationship(c, o, a, Relationship::Interface),
        )
        .with_quiet(|env, this, _, args| {
            quiet_relationship(env, this, args, Relationship::Interface)
        }),
        MethodEntry::public_async_named(
            "newInstance",
            const { &[Param::new("args", ParamType::Mixed).variadic()] },
            |c, o, a, names| {
                Box::pin(async move {
                    let arguments = crate::function::forwarded_arguments(&a, 0, names)?;
                    if let Some(value) = construct_plain(c, o.as_ref(), &arguments) {
                        return Ok(value);
                    }
                    instantiate(
                        c,
                        o,
                        Some(arguments),
                        Some(("ReflectionClass->newInstance", a)),
                    )
                    .await
                })
            },
        )
        .with_quiet(|env, this, _, args| {
            if !args.is_empty() {
                return None;
            }
            let class = crate::quiet_state::<Rc<ClassInfo>>(this)?.id;
            env.construct_plain(class, ConstructionArguments::Array(&PhpArray::new()))
        }),
        MethodEntry::public_async(
            "newInstanceArgs",
            const { &[Param::new("args", ParamType::Array).optional()] },
            |c, o, a| {
                let arguments = args::array(&a, 0)
                    .map(|a| (**a).clone())
                    .unwrap_or_default();
                instantiate(
                    c,
                    o,
                    Some(arguments),
                    Some(("ReflectionClass->newInstanceArgs", a)),
                )
            },
        )
        .with_ready(new_instance_args_ready)
        .with_quiet(|env, this, _, args| {
            let empty;
            let arguments = match args {
                [] => {
                    empty = PhpArray::new();
                    &empty
                }
                [Some(Value::Array(arguments))] => arguments,
                _ => return None,
            };
            let class = crate::quiet_state::<Rc<ClassInfo>>(this)?.id;
            env.construct_plain(class, ConstructionArguments::Array(arguments))
        }),
        MethodEntry::public("newInstanceWithoutConstructor", &[], |c, o, _| {
            let class = reflected_class(o)?;
            engine(c)?.reflect_new_instance_without_constructor(&class.info)
        })
        .with_quiet(|env, this, _, _| {
            // The normal path refuses what cannot be instantiated.
            let class = crate::quiet_state::<Rc<ClassInfo>>(this)?;
            if class.source.is_none()
                || class.kind != ReflectedClassKind::Class
                || class.is_abstract
            {
                return None;
            }
            env.allocate(&class.name).map(Value::Object)
        }),
        MethodEntry::public_async("getAttributes", crate::attribute::FILTER, |c, o, a| {
            Box::pin(async move {
                let target = reflected_class(o.as_ref())?;
                crate::attribute::class_attributes(c, &target.info, &a).await
            })
        })
        .with_ready(attributes_ready)
        .with_quiet(|env, this, _, args| {
            let info = crate::quiet_state::<Rc<ClassInfo>>(this)?;
            if crate::attribute::class_marker(&info).is_some() {
                return None;
            }
            crate::attribute::quiet_list(env, &info.attributes, args)
        }),
        MethodEntry::public("__toString", &[], |_, o, _| {
            data(o, |r| {
                Value::from(format!(
                    "{} [ {} class {} ]\n",
                    if r.source.is_some() {
                        "Class"
                    } else {
                        "Class <internal>"
                    },
                    "",
                    r.name
                ))
            })
        })
        .returning("string"),
    ]
};

const METHOD_COUNT: usize =
    IDENTITY_METHODS.len() + crate::class_members::METHODS.len() + crate::lazy::CLASS_METHODS.len();

const METHODS: [MethodEntry; METHOD_COUNT] = {
    let mut methods = [IDENTITY_METHODS[0]; METHOD_COUNT];
    let mut index = 0;
    while index < IDENTITY_METHODS.len() {
        methods[index] = IDENTITY_METHODS[index];
        index += 1;
    }
    let mut member = 0;
    while member < crate::class_members::METHODS.len() {
        methods[index] = crate::class_members::METHODS[member];
        index += 1;
        member += 1;
    }
    let mut lazy = 0;
    while lazy < crate::lazy::CLASS_METHODS.len() {
        methods[index] = crate::lazy::CLASS_METHODS[lazy];
        index += 1;
        lazy += 1;
    }
    methods
};

fn construct(
    context: &mut dyn Context,
    this: Option<Shared<Object>>,
    args: Vec<Value>,
) -> LocalFuture<'_, NativeResult> {
    Box::pin(async move {
        let this = receiver(this.as_ref())?;
        let argument = args
            .first()
            .ok_or_else(|| exception("Missing reflection class name"))?;
        let info = load_target_class(context, argument).await?;
        bind_class(this, argument, info)
    })
}

/// Bind `new ReflectionClass(Service::class)` once Service is linked.
fn construct_loaded(
    context: &mut dyn Context,
    this: &Shared<Object>,
    args: &[Value],
) -> Option<NativeResult> {
    let argument = args.first()?;
    let info = loaded_target_class(context, argument)?;
    Some(bind_class(this, argument, info))
}

/// `ReflectionObject($object)` also retains the instance for dynamic members.
fn bind_class(this: &Object, argument: &Value, info: Rc<ClassInfo>) -> NativeResult {
    let object = match argument {
        Value::Object(object) if this.class.is_instance_of("ReflectionObject") => {
            crate::keep(this, Value::Object(object.clone()));
            Some(Shared::downgrade(object))
        }
        _ => None,
    };
    let name = Some(info.name_value.clone());
    if object.is_some() {
        bind_value(this, name, ReflectedClass { info, object })
    } else {
        bind_value(this, name, info)
    }
}

/// Resolve `new ReflectionClass($object)` from the linked object, or a named
/// target from the table. A name miss leaves the call to the autoload path.
pub(crate) fn loaded_target_class(
    context: &mut dyn Context,
    target: &Value,
) -> Option<Rc<ClassInfo>> {
    let reflection = context.reflection()?;
    match target {
        Value::Object(object) => reflection.reflect_object_class(object),
        Value::InternedStr(name) => {
            let name = String::from_utf8_lossy(name.as_bytes());
            reflection.reflect_loaded_class(&name)
        }
        Value::String(name) => {
            let name = String::from_utf8_lossy(name.as_bytes());
            reflection.reflect_loaded_class(&name)
        }
        _ => None,
    }
}

/// The bound call also accepts shapes such as `new ReflectionClass(objectOrClass: $name)`.
pub(crate) async fn load_target_class(
    context: &mut dyn Context,
    target: &Value,
) -> Result<Rc<ClassInfo>, NativeError> {
    if let Some(info) = loaded_target_class(context, target) {
        return Ok(info);
    }
    let name = target_class(target)?;
    engine(context)?.reflect_class(&name).await
}

/// Borrow the class name while resolving `new ReflectionEnumUnitCase(Status::class, 'Ready')`.
/// The bytes of [`target_class`]'s answer.
pub(crate) fn target_name(value: &Value) -> Option<&[u8]> {
    match value {
        Value::Object(object) => Some(object.class.name().as_bytes()),
        name => name.as_str_bytes(),
    }
}

pub(crate) fn target_class(value: &Value) -> Result<Cow<'_, str>, NativeError> {
    match value {
        Value::Object(object) => Ok(Cow::Borrowed(object.class.name())),
        Value::InternedStr(_) | Value::String(_) => {
            let name = value.as_str_bytes().unwrap_or_default();
            Ok(std::str::from_utf8(name)
                .map_or_else(|_| String::from_utf8_lossy(name), Cow::Borrowed))
        }
        _ => Err(exception("Expected a class name or object")),
    }
}

pub(crate) fn reflected_class(
    this: Option<&Shared<Object>>,
) -> Result<ReflectedClass, phera_extension_api::NativeError> {
    if let Some(info) = crate::quiet_state::<Rc<ClassInfo>>(this) {
        return Ok(ReflectedClass {
            info: Rc::clone(&info),
            object: None,
        });
    }
    load(this)
}

/// Class and enum reflectors need only a shared metadata handle. Only a
/// ReflectionObject retains an instance and needs its fork-aware weak link.
pub(crate) fn inspect_class<R>(
    this: Option<&Shared<Object>>,
    read: impl FnOnce(&ClassInfo) -> R,
) -> Result<R, NativeError> {
    if let Some(info) = crate::quiet_state::<Rc<ClassInfo>>(this) {
        return Ok(read(&info));
    }
    inspect(this, |class: &ReflectedClass| read(&class.info))
}

pub(crate) fn quiet_class(
    env: &mut dyn phera_extension_api::MethodEnv,
    name: &str,
) -> Option<Value> {
    let info = env.class_info(name.as_bytes())?;
    let name = info.name_value.clone();
    crate::quiet_reflector(env, reflector_kind(&info), &[name], info)
}

fn reflector_kind(info: &ClassInfo) -> ReflectorKind {
    if info.kind == ReflectedClassKind::Enum {
        ReflectorKind::Enum
    } else {
        ReflectorKind::Class
    }
}

pub(crate) async fn reflect_class(context: &mut dyn Context, name: &str) -> NativeResult {
    let info = engine(context)?.reflect_class(name).await?;
    let name = info.name_value.clone();
    allocate_reflector(context, reflector_kind(&info), &[name], info)
}

pub(crate) fn split(name: &str) -> (&str, &str) {
    let class_name = name.split('\0').next().unwrap_or(name);
    class_name.rfind('\\').map_or(("", name), |separator| {
        (&name[..separator], &name[separator + 1..])
    })
}

#[inline(never)]
fn attributes_ready(
    context: &mut dyn Context,
    this: &Shared<Object>,
    arguments: &[Value],
) -> Option<NativeResult> {
    let class = reflected_class(Some(this)).ok()?;
    if class.info.extension.is_some() || class.info.attributes.is_empty() {
        return None;
    }
    let name = match arguments {
        [] | [Value::Null] | [Value::Null, Value::Int(0 | 2)] => None,
        [Value::String(_) | Value::InternedStr(_)]
        | [Value::String(_) | Value::InternedStr(_), Value::Int(0)] => args::string(arguments, 0),
        _ => return None,
    };
    Some(crate::attribute::list_exact(
        context,
        &class.info.attributes,
        name.map(|name| name.as_bytes()),
    ))
}

fn direct(
    object: &Object,
    arguments: &[Option<Value>],
    read: impl FnOnce(&ClassInfo) -> Value,
) -> Option<Value> {
    if !arguments.is_empty() {
        return None;
    }
    let native = object.native.try_borrow().ok()?;
    let state = native.as_ref()?;
    let info = state.downcast_ref::<Rc<ClassInfo>>().or_else(|| {
        state
            .downcast_ref::<ReflectedClass>()
            .map(|class| &class.info)
    })?;
    Some(read(info))
}

fn data(this: Option<&Shared<Object>>, result: impl FnOnce(&ClassInfo) -> Value) -> NativeResult {
    inspect_class(this, result)
}

fn names(list: &[String]) -> Value {
    if list.is_empty() {
        return Value::empty_array();
    }
    let names = list.iter().map(|name| Value::from(name.as_str()));
    PhpArray::from_values(names, list.len()).into()
}

fn aliases(_: &mut dyn Context, this: Option<&Shared<Object>>, _: &[Value]) -> NativeResult {
    inspect_class(this, |class| {
        let mut aliases = PhpArray::new();
        for (alias, original) in &class.trait_aliases {
            aliases.insert(
                ArrayKey::str(alias.as_str()),
                Value::from(original.as_str()),
            );
        }
        Value::from(aliases)
    })
}

/// [`relations`] of a class without any.
fn no_relations(
    this: Option<&Shared<Object>>,
    select: fn(&ClassInfo) -> &[String],
) -> Option<Value> {
    inspect_class(this, |class| select(class).is_empty())
        .ok()?
        .then(Value::empty_array)
}

fn relations(
    context: &mut dyn Context,
    this: Option<Shared<Object>>,
    select: fn(&ClassInfo) -> &[String],
) -> LocalFuture<'_, NativeResult> {
    Box::pin(async move {
        let class = reflected_class(this.as_ref())?;
        let mut result = PhpArray::new();
        for name in select(&class.info) {
            result.insert(
                ArrayKey::str(name.as_str()),
                reflect_class(context, name).await?,
            );
        }
        Ok(Value::from(result))
    })
}

fn parent(
    context: &mut dyn Context,
    this: Option<Shared<Object>>,
    _: Vec<Value>,
) -> LocalFuture<'_, NativeResult> {
    Box::pin(async move {
        let class = reflected_class(this.as_ref())?;
        match &class.info.parent {
            Some(name) => reflect_class(context, name).await,
            None => Ok(Value::Bool(false)),
        }
    })
}

#[derive(Clone, Copy)]
enum Relationship {
    Subclass,
    Interface,
}

/// What the class's own declaration tells, before its parents are asked.
fn declared_relationship(
    class: &ClassInfo,
    other: &ClassInfo,
    relationship: Relationship,
) -> Option<bool> {
    if class.name == other.name {
        return Some(matches!(relationship, Relationship::Interface));
    }
    // The list includes the interfaces that parents implement.
    if class.interfaces.contains(&other.name) {
        return Some(true);
    }
    // Only classes are parents of a class.
    (other.kind == ReflectedClassKind::Interface).then_some(false)
}

/// [`relationship`] between classes reflected before in this request. An
/// unknown class and a refused argument take the normal path.
fn quiet_relationship(
    env: &mut dyn phera_extension_api::MethodEnv,
    this: Option<&Shared<Object>>,
    args: &[Option<Value>],
    relationship: Relationship,
) -> Option<Value> {
    let other = match args {
        [Some(Value::Object(object))] => reflected_class(Some(object)).ok()?.info,
        [Some(name)] => env.class_info(name.as_str_bytes()?)?,
        _ => return None,
    };
    if matches!(relationship, Relationship::Interface)
        && other.kind != ReflectedClassKind::Interface
    {
        return None;
    }
    inspect_class(this, |class| {
        if let Some(related) = declared_relationship(class, &other, relationship) {
            return Some(Value::Bool(related));
        }
        let mut ancestor;
        let mut parent = class.parent.as_deref();
        while let Some(name) = parent {
            if name == other.name {
                return Some(Value::Bool(true));
            }
            ancestor = env.class_info(name.as_bytes())?;
            parent = ancestor.parent.as_deref();
        }
        Some(Value::Bool(false))
    })
    .ok()?
}

fn relationship(
    context: &mut dyn Context,
    this: Option<Shared<Object>>,
    args: Vec<Value>,
    relationship: Relationship,
) -> LocalFuture<'_, NativeResult> {
    Box::pin(async move {
        let class = reflected_class(this.as_ref())?;
        let other = match args.first() {
            Some(Value::Object(object)) if object.class.is_instance_of("ReflectionClass") => {
                reflected_class(Some(object))?.info
            }
            Some(Value::InternedStr(name)) => {
                let name = name.to_string_lossy();
                engine(context)?
                    .reflect_class(&name)
                    .await
                    .map_err(|error| match relationship {
                        Relationship::Interface
                            if matches!(
                                &error,
                                phera_extension_api::NativeError::Throw {
                                    class: "ReflectionException",
                                    ..
                                }
                            ) =>
                        {
                            exception(format!("Interface \"{name}\" does not exist"))
                        }
                        _ => error,
                    })?
            }
            Some(Value::String(name)) => {
                let name = name.to_string_lossy();
                engine(context)?
                    .reflect_class(&name)
                    .await
                    .map_err(|error| match relationship {
                        Relationship::Interface
                            if matches!(
                                &error,
                                phera_extension_api::NativeError::Throw {
                                    class: "ReflectionException",
                                    ..
                                }
                            ) =>
                        {
                            exception(format!("Interface \"{name}\" does not exist"))
                        }
                        _ => error,
                    })?
            }
            _ => {
                let actual = args.first().map_or("null".into(), Value::type_name);
                let signature = match relationship {
                    Relationship::Subclass => "isSubclassOf(): Argument #1 ($class)",
                    Relationship::Interface => "implementsInterface(): Argument #1 ($interface)",
                };
                return Err(phera_extension_api::NativeError::type_error(format!(
                    "ReflectionClass::{signature} must be of type ReflectionClass|string, {actual} given"
                )));
            }
        };
        if matches!(relationship, Relationship::Interface)
            && other.kind != ReflectedClassKind::Interface
        {
            return Err(exception(format!("{} is not an interface", other.name)));
        }
        if let Some(related) = declared_relationship(&class.info, &other, relationship) {
            return Ok(Value::Bool(related));
        }
        let mut parent = class.info.parent.clone();
        while let Some(name) = parent {
            if name == other.name {
                return Ok(Value::Bool(true));
            }
            parent = engine(context)?.reflect_class(&name).await?.parent.clone();
        }
        Ok(Value::Bool(false))
    })
}

fn instantiate<'a>(
    context: &'a mut dyn Context,
    this: Option<Shared<Object>>,
    arguments: Option<PhpArray>,
    trace: Option<(&'static str, Vec<Value>)>,
) -> LocalFuture<'a, NativeResult> {
    Box::pin(async move {
        let class = reflected_class(this.as_ref())?;
        let traced = trace.is_some();
        if let Some((method, args)) = trace {
            context.push_callback_frame(method, this, args);
        }
        let result = match engine(context) {
            Ok(engine) => engine.reflect_construct(&class.info, arguments).await,
            Err(error) => Err(error),
        };
        if traced {
            context.pop_callback_frame();
        }
        result
    })
}

#[inline(never)]
fn new_instance_args_ready(
    context: &mut dyn Context,
    this: &Shared<Object>,
    arguments: &[Value],
) -> Option<NativeResult> {
    let empty = PhpArray::new();
    let arguments = match arguments {
        [] => &empty,
        [Value::Array(arguments)] => arguments,
        _ => return None,
    };
    construct_plain(context, Some(this), arguments).map(Ok)
}

fn construct_plain(
    context: &mut dyn Context,
    this: Option<&Shared<Object>>,
    arguments: &PhpArray,
) -> Option<Value> {
    let class = reflected_class(this).ok()?;
    engine(context)
        .ok()?
        .reflect_construct_plain(&class.info, ConstructionArguments::Array(arguments))
}
