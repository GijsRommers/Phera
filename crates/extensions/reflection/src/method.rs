//! `ReflectionMethod::invoke($object, $argument)` can call a private method.

use phera_extension_api::value::Shared;
use std::rc::Rc;

use phera_extension_api::reflection::{FunctionInfo, FunctionTarget, MemberInfo};
use phera_extension_api::{
    ClassEntry, ConstantValue, Context, LocalFuture, MethodEntry, NativeResult, Object, Param,
    ParamType, PhpString, Registry, Value, args,
};

use crate::class::{load_target_class, loaded_target_class, reflect_class};
use crate::function::{
    ARGS, ARRAY, argument_array, data, direct, forwarded_arguments, make, method, reflected,
};
use crate::member::{ACCESS, CLASS_PROPERTY, accessible};
use crate::{engine, exception, inspect, receiver};

const INSTANCE: Param = Param::new("object", ParamType::Object).nullable();

pub(crate) fn register(registry: &mut Registry) {
    use ConstantValue::Int;
    registry.class(ClassEntry {
        parent: Some("ReflectionFunctionAbstract"),
        properties: &[CLASS_PROPERTY],
        constants: &[
            ("IS_STATIC", Int(16)),
            ("IS_PUBLIC", Int(1)),
            ("IS_PROTECTED", Int(2)),
            ("IS_PRIVATE", Int(4)),
            ("IS_ABSTRACT", Int(64)),
            ("IS_FINAL", Int(32)),
        ],
        methods: const {
            &[
                MethodEntry::public_async(
                    "__construct",
                    const {
                        &[
                            Param::new("objectOrMethod", ParamType::ObjectOrString),
                            Param::new("method", ParamType::String)
                                .nullable()
                                .with_default(ConstantValue::Null),
                        ]
                    },
                    construct,
                )
                .with_preparation(|context, _, arguments| {
                    if arguments.len() == 1 {
                        context.deprecated("Calling ReflectionMethod::__construct() with 1 argument is deprecated, use ReflectionMethod::createFromMethodName() instead".into());
                    }
                    Ok(phera_extension_api::MethodPreparation::Default)
                })
                .with_ready(construct_loaded)
                .with_quiet(construct_known),
                MethodEntry::public_async(
                    "createFromMethodName",
                    const { &[Param::new("method", ParamType::String)] },
                    create_from_method_name,
                )
                .static_()
                .returning("static"),
                MethodEntry::public("isPublic", &[], |_, o, _| flags(o, crate::frameless::is_public))
                    .with_direct(|o, a| direct_flags(o, a, crate::frameless::is_public)),
                MethodEntry::public("isProtected", &[], |_, o, _| flags(o, |m| m.modifiers & 2 != 0))
                    .with_direct(|o, a| direct_flags(o, a, |m| m.modifiers & 2 != 0)),
                MethodEntry::public("isPrivate", &[], |_, o, _| flags(o, |m| m.modifiers & 4 != 0))
                    .with_direct(|o, a| direct_flags(o, a, |m| m.modifiers & 4 != 0)),
                MethodEntry::public("isFinal", &[], |_, o, _| flags(o, |m| m.modifiers & 32 != 0))
                    .with_direct(|o, a| direct_flags(o, a, |m| m.modifiers & 32 != 0)),
                MethodEntry::public("isAbstract", &[], |_, o, _| flags(o, crate::frameless::method_is_abstract))
                    .with_direct(|o, a| direct_flags(o, a, crate::frameless::method_is_abstract)),
                MethodEntry::public("isConstructor", &[], |_, o, _| {
                    data(o, |f| {
                        Value::Bool(f.name.eq_ignore_ascii_case("__construct"))
                    })
                })
                .with_direct(|o, a| {
                    direct(o, a, |f| {
                        Value::Bool(f.name.eq_ignore_ascii_case("__construct"))
                    })
                }),
                MethodEntry::public("isDestructor", &[], |_, o, _| {
                    data(o, |f| {
                        Value::Bool(f.name.eq_ignore_ascii_case("__destruct"))
                    })
                })
                .with_direct(|o, a| {
                    direct(o, a, |f| {
                        Value::Bool(f.name.eq_ignore_ascii_case("__destruct"))
                    })
                }),
                MethodEntry::public("getModifiers", &[], |_, o, _| {
                    inspect(o, |function: &Rc<FunctionInfo>| {
                        Ok(Value::Int(method(function)?.modifiers))
                    })?
                })
                .with_direct(|o, a| direct_member(o, a, |m| Value::Int(m.modifiers))),
                MethodEntry::public_async("getDeclaringClass", &[], declaring).with_quiet(
                    |env, this, _, _| {
                        let function = crate::quiet_state::<Rc<FunctionInfo>>(this)?;
                        crate::class::quiet_class(env, &function.member.as_ref()?.class)
                    },
                ),
                MethodEntry::public("hasPrototype", &[], |c, o, _| {
                    Ok(Value::Bool(prototype_target(c, &*reflected(o)?)?.is_some()))
                }),
                MethodEntry::public("getPrototype", &[], prototype),
                MethodEntry::public("setAccessible", ACCESS, |_, o, _| {
                    reflected(o)?;
                    Ok(Value::Null)
                }).with_preparation(|c, _, _| accessible(c, "ReflectionMethod")),
                MethodEntry::public(
                    "getClosure",
                    const { &[INSTANCE.with_default(ConstantValue::Null)] },
                    |c, o, a| {
                        let function = reflected(o)?;
                        let member = method(&function)?;
                        let object = args::object(a, 0).cloned();
                        if !function.is_static && object.is_none() {
                            return Err(phera_extension_api::NativeError::value_error(
                                "ReflectionMethod::getClosure(): Argument #1 ($object) cannot be null for non-static methods",
                            ));
                        }
                        if !function.is_static
                            && object.as_ref().is_some_and(|object| {
                                !object.class.is_instance_of(&member.class)
                            })
                        {
                            return Err(exception(
                                "Given object is not an instance of the class this method was declared in",
                            ));
                        }
                        let target = match &function.target {
                            FunctionTarget::ClosureInvoke(_) | FunctionTarget::PropertyHook { .. } => function.target.clone(),
                            _ => FunctionTarget::Method {
                                class: member.class.clone(),
                                name: member.name.clone(),
                            },
                        };
                        engine(c)?.reflect_closure(target, object)
                    },
                ),
                MethodEntry::public_async_named("invoke", &[INSTANCE, ARGS], |c, o, a, names| {
                    invoke(c, o, a, Arguments::Forwarded(names))
                }),
                MethodEntry::public_async("invokeArgs", &[INSTANCE, ARRAY], |c, o, a| {
                    invoke(c, o, a, Arguments::Array)
                }),
                MethodEntry::public("__toString", &[], |_, o, _| {
                    let f = reflected(o)?;
                    let m = method(&f)?;
                    Ok(Value::from(format!("Method [ {}::{} ]\n", m.class, m.name)))
                })
                .returning("string"),
            ]
        },
        ..ClassEntry::class("ReflectionMethod")
    });
}

fn construct(
    context: &mut dyn Context,
    this: Option<Shared<Object>>,
    arguments: Vec<Value>,
) -> LocalFuture<'_, NativeResult> {
    Box::pin(async move {
        let this = receiver(this.as_ref())?;
        let first = arguments
            .first()
            .ok_or_else(|| exception("Expected a class or method name"))?;
        let (class, name) = if let Some(name) = args::string(&arguments, 1) {
            (
                load_target_class(context, first).await?,
                name.to_string_lossy(),
            )
        } else {
            let (class, name) = match first.str_ref() {
                Some(name) => split_method(
                    &name.to_string_lossy(),
                    "ReflectionMethod::__construct()",
                    "objectOrMethod",
                )?,
                None => {
                    return Err(phera_extension_api::NativeError::throw(
                        "ValueError",
                        "ReflectionMethod::__construct(): Argument #2 ($method) cannot be null when argument #1 ($objectOrMethod) is an object",
                    ));
                }
            };
            (engine(context)?.reflect_class(&class).await?, name)
        };
        bind_method(context, this, first, class.id, name)
    })
}

/// Resolve `new ReflectionMethod($object, 'run')` without running PHP.
/// The one-argument form keeps its deprecation and parsing in the binder.
fn construct_loaded(
    context: &mut dyn Context,
    this: &Shared<Object>,
    args: &[Value],
) -> Option<NativeResult> {
    let [first, name] = args else {
        return None;
    };
    let name = name.str_ref()?;
    let class = loaded_target_class(context, first)?;
    Some(bind_method(
        context,
        this,
        first,
        class.id,
        name.to_string_lossy(),
    ))
}

/// `new ReflectionMethod($object, 'run')` of a method reflected before.
fn construct_known(
    env: &mut dyn phera_extension_api::MethodEnv,
    this: Option<&Shared<Object>>,
    _: &str,
    args: &[Option<Value>],
) -> Option<Value> {
    let [Some(first), Some(name)] = args else {
        return None;
    };
    let name = std::str::from_utf8(name.as_str_bytes()?).ok()?;
    let function = known_method(env, first, name)?;
    let this = this?;
    if function.member.is_none() || this.native.try_borrow_mut().is_err() {
        return None;
    }
    crate::function::keep_closure(this, &function.target);
    crate::bind_names(this, function.names(), function.clone()).ok()
}

pub(crate) fn known_method(
    env: &dyn phera_extension_api::MethodEnv,
    receiver: &Value,
    name: &str,
) -> Option<Rc<FunctionInfo>> {
    if closure_invoke_target(receiver, name).is_some() {
        return None;
    }
    let class = env.class_info(crate::class::target_name(receiver)?)?;
    env.reflected_method(class.id, name)
}

fn bind_method(
    context: &mut dyn Context,
    this: &Object,
    first: &Value,
    class: u32,
    name: String,
) -> NativeResult {
    let target =
        closure_invoke_target(first, &name).unwrap_or(FunctionTarget::LinkedMethod { class, name });
    let function = engine(context)?.reflect_function(&target)?;
    crate::function::keep_closure(this, &target);
    method(&function)?;
    crate::bind_names(this, function.names(), function.clone())
}

pub(crate) fn method_target(receiver: &Value, class: String, name: String) -> FunctionTarget {
    closure_invoke_target(receiver, &name).unwrap_or(FunctionTarget::Method { class, name })
}

fn closure_invoke_target(receiver: &Value, name: &str) -> Option<FunctionTarget> {
    if name.eq_ignore_ascii_case("__invoke")
        && let Value::Object(closure) = receiver
        && closure.class.is_instance_of("Closure")
    {
        Some(FunctionTarget::ClosureInvoke(Shared::downgrade(closure)))
    } else {
        None
    }
}

fn create_from_method_name(
    context: &mut dyn Context,
    _: Option<Shared<Object>>,
    arguments: Vec<Value>,
) -> LocalFuture<'_, NativeResult> {
    Box::pin(async move {
        let text = args::string(&arguments, 0)
            .map(|s| s.to_string_lossy())
            .unwrap_or_default();
        let (class, name) =
            split_method(&text, "ReflectionMethod::createFromMethodName()", "method")?;
        engine(context)?.reflect_class(&class).await?;
        make(context, FunctionTarget::Method { class, name })
    })
}

pub(crate) fn split_method(
    name: &str,
    function: &str,
    parameter: &str,
) -> Result<(String, String), phera_extension_api::NativeError> {
    name.split_once("::")
        .map(|(class, name)| (class.to_owned(), name.to_owned()))
        .ok_or_else(|| {
            exception(format!(
                "{function}: Argument #1 (${parameter}) must be a valid method name"
            ))
        })
}

fn flags(this: Option<&Shared<Object>>, test: fn(&MemberInfo) -> bool) -> NativeResult {
    inspect(this, |function: &Rc<FunctionInfo>| {
        Ok(Value::Bool(test(method(function)?)))
    })?
}

fn direct_member(
    object: &Object,
    arguments: &[Option<Value>],
    read: impl FnOnce(&MemberInfo) -> Value,
) -> Option<Value> {
    if !arguments.is_empty() {
        return None;
    }
    let native = object.native.try_borrow().ok()?;
    let function = native.as_ref()?.downcast_ref::<Rc<FunctionInfo>>()?;
    Some(read(function.member.as_ref()?))
}

fn direct_flags(
    object: &Object,
    arguments: &[Option<Value>],
    test: fn(&MemberInfo) -> bool,
) -> Option<Value> {
    direct_member(object, arguments, |member| Value::Bool(test(member)))
}

fn declaring(
    context: &mut dyn Context,
    this: Option<Shared<Object>>,
    _: Vec<Value>,
) -> LocalFuture<'_, NativeResult> {
    Box::pin(async move {
        let function = reflected(this.as_ref())?;
        reflect_class(context, &method(&function)?.class).await
    })
}

fn prototype(
    context: &mut dyn Context,
    this: Option<&Shared<Object>>,
    _: &[Value],
) -> NativeResult {
    let function = reflected(this)?;
    let member = method(&function)?;
    let prototype = prototype_target(context, &function)?.ok_or_else(|| {
        exception(format!(
            "Method {}::{} does not have a prototype",
            member.class, member.name
        ))
    })?;
    make(context, prototype)
}

fn prototype_target(
    context: &mut dyn Context,
    function: &phera_extension_api::reflection::FunctionInfo,
) -> Result<Option<FunctionTarget>, phera_extension_api::NativeError> {
    let engine = engine(context)?;
    Ok(match function.target {
        FunctionTarget::PropertyHook { property, kind } => {
            engine.reflect_hook_prototype(property, kind)
        }
        _ => engine
            .reflect_prototype(method(function)?)
            .map(|prototype| FunctionTarget::Method {
                class: prototype.class,
                name: prototype.name,
            }),
    })
}

enum Arguments<'a> {
    Array,
    Forwarded(&'a [(usize, PhpString)]),
}

fn invoke<'a>(
    context: &'a mut dyn Context,
    this: Option<Shared<Object>>,
    args: Vec<Value>,
    mode: Arguments<'a>,
) -> LocalFuture<'a, NativeResult> {
    Box::pin(async move {
        let function = reflected(this.as_ref())?;
        let object = args::object(&args, 0).cloned();
        let (name, arguments) = match mode {
            Arguments::Array => ("ReflectionMethod->invokeArgs", argument_array(&args, 1)),
            Arguments::Forwarded(names) => (
                "ReflectionMethod->invoke",
                forwarded_arguments(&args, 1, names)?,
            ),
        };
        let traced = (name, this, args);
        crate::function::call(context, traced, function.target.clone(), object, arguments).await
    })
}
