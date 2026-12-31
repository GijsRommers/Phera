//! `new ReflectionClassConstant(C::class, 'VERSION')` selects the declaring member.

use phera_extension_api::value::Shared;
use std::rc::Rc;

use phera_extension_api::reflection::{MemberInfo, MemberKind};
use phera_extension_api::{
    ClassEntry, ConstantValue, Context, LocalFuture, MethodEntry, NativeResult, Object, Param,
    ParamType, PropertyEntry, PropertyType, Registry, Value, Visibility, args,
};

use crate::class::{NAME_PROPERTY, load_target_class, loaded_target_class, reflect_class};
use crate::{UNCLONEABLE, engine, exception, inspect, load, receiver};

pub(crate) const CLASS_PROPERTY: PropertyEntry =
    PropertyEntry::typed("class", PropertyType::String, Visibility::Public);
pub(crate) const CLASS_ARGUMENT: Param = Param::new("class", ParamType::ObjectOrString);
pub(crate) const ACCESS: &[Param] = const { &[Param::new("accessible", ParamType::Bool)] };

pub(crate) fn register(registry: &mut Registry) {
    use ConstantValue::Int;
    registry.class(ClassEntry {
        interfaces: &["Reflector"],
        properties: const { &[NAME_PROPERTY, CLASS_PROPERTY] },
        constants: const {
            &[
                ("IS_PUBLIC", Int(1)),
                ("IS_PROTECTED", Int(2)),
                ("IS_PRIVATE", Int(4)),
                ("IS_FINAL", Int(32)),
            ]
        },
        methods: const {
            &[
                MethodEntry::public_async(
                    "__construct",
                    const { &[CLASS_ARGUMENT, Param::new("constant", ParamType::String)] },
                    |c, o, a| construct(c, o, a, MemberKind::Constant),
                )
                .with_ready(|c, o, a| construct_loaded(c, o, a, MemberKind::Constant)),
                getter!("getName", |m: &Rc<MemberInfo>| Value::from(m.name.as_str())),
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
                getter!("isEnumCase", |m: &Rc<MemberInfo>| Value::Bool(m.enum_case))
                    .returning("bool"),
                getter!("isFinal", |m: &Rc<MemberInfo>| Value::Bool(
                    m.modifiers & 32 != 0
                )),
                getter!("getDocComment", |m: &Rc<MemberInfo>| doc_comment(m)),
                MethodEntry::public("getValue", &[], |c, o, _| {
                    let member = reflected(o)?;
                    engine(c)?.reflect_class_constant(&member.class, &member.name)
                }),
                getter!("hasType", |m: &Rc<MemberInfo>| Value::Bool(
                    m.declared_type.is_some()
                )),
                MethodEntry::public("getType", &[], |c, o, _| {
                    crate::types::make(c, reflected(o)?.declared_type.as_ref())
                }),
                MethodEntry::public("isDeprecated", &[], |_, o, _| {
                    data(o, |m| {
                        Value::Bool(
                            m.attributes
                                .iter()
                                .any(|a| a.name.eq_ignore_ascii_case("Deprecated")),
                        )
                    })
                }),
                MethodEntry::public_async("getDeclaringClass", &[], declaring).with_quiet(
                    |env, this, _, _| {
                        crate::class::quiet_class(
                            env,
                            &crate::quiet_state::<Rc<MemberInfo>>(this)?.class,
                        )
                    },
                ),
                MethodEntry::public_async("getAttributes", crate::attribute::FILTER, |c, o, a| {
                    attributes(c, o, a, "ReflectionClassConstant")
                })
                .with_quiet(quiet_attributes),
                MethodEntry::public("__toString", &[], |_, o, _| {
                    data(o, |m| {
                        Value::from(format!("Constant [ {}::{} ]\n", m.class, m.name))
                    })
                })
                .returning("string"),
            ]
        },
        hooks: Some(&UNCLONEABLE),
        ..ClassEntry::class("ReflectionClassConstant")
    });
    crate::property::register(registry);
}

/// `getAttributes()` without a filter that needs a class.
pub(crate) fn quiet_attributes(
    env: &mut dyn phera_extension_api::MethodEnv,
    this: Option<&Shared<Object>>,
    _: &str,
    arguments: &[Option<Value>],
) -> Option<Value> {
    let reflected = crate::quiet_state::<Rc<MemberInfo>>(this)?;
    crate::attribute::quiet_list(env, &reflected.attributes, arguments)
}

pub(crate) fn construct(
    context: &mut dyn Context,
    this: Option<Shared<Object>>,
    args: Vec<Value>,
    kind: MemberKind,
) -> LocalFuture<'_, NativeResult> {
    Box::pin(async move {
        let this = receiver(this.as_ref())?;
        let argument = args
            .first()
            .ok_or_else(|| exception("Missing reflection class name"))?;
        let info = load_target_class(context, argument).await?;
        bind_member(context, this, &args, kind, info)
    })
}

/// Bind an already loaded member, as in `new ReflectionProperty($post, 'title')`.
pub(crate) fn construct_loaded(
    context: &mut dyn Context,
    this: &Shared<Object>,
    args: &[Value],
    kind: MemberKind,
) -> Option<NativeResult> {
    let info = loaded_target_class(context, args.first()?)?;
    Some(bind_member(context, this, args, kind, info))
}

/// `new ReflectionProperty($post, 'title')` of a declared property of a
/// class whose properties were reflected before.
pub(crate) fn construct_known_property(
    env: &mut dyn phera_extension_api::MethodEnv,
    this: Option<&Shared<Object>>,
    _: &str,
    args: &[Option<Value>],
) -> Option<Value> {
    let [Some(first), Some(name)] = args else {
        return None;
    };
    let name = std::str::from_utf8(name.as_str_bytes()?).ok()?;
    let class = env.class_info(crate::class::target_name(first)?)?;
    let member = crate::class_members::find(env.properties(class.id)?, name, MemberKind::Property)?;
    let this = this.filter(|this| this.native.try_borrow_mut().is_ok())?;
    crate::bind_names(this, member.property_names.as_ref()?, member.clone()).ok()
}

fn bind_member(
    context: &mut dyn Context,
    this: &Object,
    args: &[Value],
    kind: MemberKind,
    info: Rc<phera_extension_api::reflection::ClassInfo>,
) -> NativeResult {
    let object = match args.first() {
        Some(Value::Object(object)) => Some(Shared::downgrade(object)),
        _ => None,
    };
    let class = crate::class::ReflectedClass { info, object };
    let name = args::string(args, 1)
        .map(|name| String::from_utf8_lossy(name.as_bytes()))
        .unwrap_or_default();
    let member = crate::class_members::find(
        crate::class_members::members(context, &class, kind)?,
        &name,
        kind,
    )
    .ok_or_else(|| {
        let name = match kind {
            MemberKind::Method => format!("Method {}::{name}()", class.info.name),
            MemberKind::Property => format!("Property {}::${name}", class.info.name),
            MemberKind::Constant => format!("Constant {}::{name}", class.info.name),
        };
        exception(format!("{name} does not exist"))
    })?;
    if let Some(names) = &member.property_names {
        return crate::bind_names(this, names, member.clone());
    }
    let names = [member.name.as_str(), &member.class].map(Value::from);
    crate::bind_names(this, &names, member)
}

pub(crate) fn reflected(
    this: Option<&Shared<Object>>,
) -> Result<Rc<MemberInfo>, phera_extension_api::NativeError> {
    load(this)
}

pub(crate) fn data(
    this: Option<&Shared<Object>>,
    result: impl FnOnce(&MemberInfo) -> Value,
) -> NativeResult {
    inspect(this, |member: &Rc<MemberInfo>| result(member))
}

pub(crate) fn doc_comment(member: &MemberInfo) -> Value {
    let source = member.source.as_ref();
    source
        .and_then(|source| source.doc_comment.as_ref())
        .map_or(Value::Bool(false), |doc| Value::from(doc.clone()))
}

pub(crate) fn declaring(
    context: &mut dyn Context,
    this: Option<Shared<Object>>,
    _: Vec<Value>,
) -> LocalFuture<'_, NativeResult> {
    Box::pin(async move {
        let member = reflected(this.as_ref())?;
        reflect_class(context, &member.class).await
    })
}

pub(crate) fn attributes<'a>(
    context: &'a mut dyn Context,
    this: Option<Shared<Object>>,
    args: Vec<Value>,
    class: &'static str,
) -> LocalFuture<'a, NativeResult> {
    Box::pin(async move {
        let member = reflected(this.as_ref())?;
        crate::attribute::list(context, &member.attributes, &args, class).await
    })
}

pub(crate) fn accessible(
    context: &mut dyn Context,
    class: &str,
) -> Result<phera_extension_api::MethodPreparation, phera_extension_api::NativeError> {
    phera_extension_api::deprecated_method(context, &format!("{class}::setAccessible"))
}
