//! `ReflectionFunction` and `ReflectionMethod` share callable metadata.

use phera_extension_api::value::Shared;
use phera_extension_api::value::WeakValue;
use std::rc::Rc;

use phera_extension_api::reflection::{FunctionInfo, FunctionTarget, MemberInfo, ReflectorKind};
use phera_extension_api::{
    ArrayKey, ClassEntry, ClassKind, ConstantValue, Context, LocalFuture, MethodEntry,
    NativeResult, Object, Param, ParamType, PhpArray, PhpString, Registry, Value,
};

use crate::class::{NAME_PROPERTY, reflect_class, split};
pub(crate) mod display;
use crate::{
    UNCLONEABLE, allocate_reflector, bind_value, engine, exception, inspect, load, receiver,
};

pub(crate) const ARGS: Param = Param::new("args", ParamType::Mixed).variadic();
pub(crate) const ARRAY: Param = Param::new("args", ParamType::Array);

pub(crate) fn register(registry: &mut Registry) {
    registry.class(ClassEntry {
        kind: ClassKind::AbstractClass,
        interfaces: &["Reflector"],
        properties: &[NAME_PROPERTY],
        methods: ABSTRACT_METHODS,
        hooks: Some(&UNCLONEABLE),
        ..ClassEntry::class("ReflectionFunctionAbstract")
    });
    registry.class(ClassEntry {
        parent: Some("ReflectionFunctionAbstract"),
        constants: &[("IS_DEPRECATED", ConstantValue::Int(2048))],
        methods: const {
            &[
                MethodEntry::public(
                    "__construct",
                    const { &[Param::new("function", ParamType::ClosureOrString)] },
                    construct,
                )
                .with_ready(|c, o, a| Some(construct(c, Some(o), a)))
                .with_quiet(|env, this, _, args| {
                    let [Some(value)] = args else {
                        return None;
                    };
                    let function = env.function_info(value)?;
                    let object = this?;
                    if object.native.try_borrow_mut().is_err() {
                        return None;
                    }
                    keep_closure(object, &function.target);
                    bind_value(object, Some(function.names()[0].clone()), function.clone()).ok()
                }),
                MethodEntry::public("isAnonymous", &[], |_, o, _| {
                    data(o, |f| Value::Bool(f.anonymous))
                }),
                MethodEntry::public_async_named("invoke", &[ARGS], |c, o, a, names| {
                    Box::pin(async move {
                        let function = reflected(o.as_ref())?;
                        let args = forwarded_arguments(&a, 0, names)?;
                        let traced = ("ReflectionFunction->invoke", o, a);
                        call(c, traced, function.target.clone(), None, args).await
                    })
                })
                .tentative_return("mixed"),
                MethodEntry::public_async("invokeArgs", &[ARRAY], |c, o, a| {
                    Box::pin(async move {
                        let function = reflected(o.as_ref())?;
                        let args = argument_array(&a, 0);
                        let traced = ("ReflectionFunction->invokeArgs", o, a);
                        call(c, traced, function.target.clone(), None, args).await
                    })
                })
                .tentative_return("mixed"),
                MethodEntry::public("getClosure", &[], |c, o, _| {
                    engine(c)?.reflect_closure(reflected(o)?.target.clone(), None)
                })
                .returning("Closure"),
                MethodEntry::public("__toString", &[], |_, o, _| {
                    data(o, |f| Value::from(display::function(f)))
                })
                .returning("string"),
            ]
        },
        ..ClassEntry::class("ReflectionFunction")
    });
    crate::method::register(registry);
}

const ABSTRACT_METHODS: &[MethodEntry] = &[
    MethodEntry::public("getName", &[], |_, o, _| data(o, |f| f.names()[0].clone()))
        .with_direct(direct_get_name),
    MethodEntry::public("getShortName", &[], |_, o, _| {
        data(o, |f| Value::from(name_parts(f).1))
    }),
    MethodEntry::public("getNamespaceName", &[], |_, o, _| {
        data(o, |f| Value::from(name_parts(f).0))
    }),
    MethodEntry::public("inNamespace", &[], |_, o, _| {
        data(o, |f| Value::Bool(!name_parts(f).0.is_empty()))
    }),
    MethodEntry::public("isClosure", &[], |_, o, _| {
        data(o, |f| Value::Bool(f.is_closure))
    })
    .with_direct(direct_is_closure),
    MethodEntry::public("isDeprecated", &[], |_, o, _| {
        data(o, |f| Value::Bool(f.deprecated))
    })
    .with_direct(direct_is_deprecated),
    MethodEntry::public("isInternal", &[], |_, o, _| {
        data(o, |f| Value::Bool(f.source.is_none()))
    })
    .with_direct(direct_is_internal),
    MethodEntry::public("isUserDefined", &[], |_, o, _| {
        data(o, |f| Value::Bool(f.source.is_some()))
    })
    .with_direct(direct_is_user_defined),
    MethodEntry::public("isGenerator", &[], |_, o, _| {
        data(o, |f| Value::Bool(f.is_generator))
    })
    .with_direct(direct_is_generator),
    MethodEntry::public("isStatic", &[], |_, o, _| {
        data(o, |f| Value::Bool(f.is_static))
    })
    .with_direct(direct_is_static),
    MethodEntry::public("isVariadic", &[], |_, o, _| {
        data(o, |f| Value::Bool(f.parameters.iter().any(|p| p.variadic)))
    }),
    MethodEntry::public("getClosureThis", &[], |_, o, _| {
        data(o, |f| {
            f.closure_this
                .as_ref()
                .and_then(WeakValue::upgrade)
                .map_or(Value::Null, Value::Object)
        })
    }),
    MethodEntry::public_async("getClosureScopeClass", &[], |c, o, _| {
        class(c, o, |f| f.closure_scope.as_ref().map(|class| class.name()))
    }),
    MethodEntry::public_async("getClosureCalledClass", &[], |c, o, _| {
        class(c, o, |f| {
            f.closure_called.as_ref().map(|class| class.name())
        })
    })
    .with_quiet(|env, this, _, _| {
        match &crate::quiet_state::<Rc<FunctionInfo>>(this)?.closure_called {
            Some(class) => crate::class::quiet_class(env, class.name()),
            None => Some(Value::Null),
        }
    }),
    MethodEntry::public("getClosureUsedVariables", &[], |c, o, _| {
        engine(c)?.reflect_closure_uses(&reflected(o)?.target)
    })
    .with_quiet(|env, this, _, _| {
        env.closure_uses(&crate::quiet_state::<Rc<FunctionInfo>>(this)?.target)
    }),
    MethodEntry::public("getFileName", &[], |_, o, _| {
        data(o, |f| {
            f.source
                .as_ref()
                .map_or(Value::Bool(false), |s| Value::from(s.file.as_str()))
        })
    }),
    MethodEntry::public("getDocComment", &[], |_, o, _| {
        data(o, |f| {
            f.source
                .as_ref()
                .and_then(|s| s.doc_comment.as_ref())
                .map_or(Value::Bool(false), |doc| Value::from(doc.clone()))
        })
    }),
    MethodEntry::public("getStartLine", &[], |_, o, _| {
        data(o, |f| {
            f.source
                .as_ref()
                .map_or(Value::Bool(false), |s| Value::Int(s.start_line.into()))
        })
    }),
    MethodEntry::public("getEndLine", &[], |_, o, _| {
        data(o, |f| {
            f.source
                .as_ref()
                .map_or(Value::Bool(false), |s| Value::Int(s.end_line.into()))
        })
    }),
    MethodEntry::public("getExtensionName", &[], |_, o, _| {
        data(o, |f| {
            f.extension
                .as_ref()
                .map_or(Value::Bool(false), |s| Value::from(s.as_str()))
        })
    }),
    MethodEntry::public("getExtension", &[], |c, o, _| {
        match &reflected(o)?.extension {
            Some(name) => crate::extension::create(c, name),
            None => Ok(Value::Null),
        }
    }),
    MethodEntry::public("getNumberOfParameters", &[], |_, o, _| {
        data(o, |f| Value::Int(f.parameters.len() as i64))
    }),
    MethodEntry::public("getNumberOfRequiredParameters", &[], |_, o, _| {
        data(o, |f| {
            Value::Int(f.parameters.iter().filter(|p| !p.optional).count() as i64)
        })
    }),
    MethodEntry::public("getParameters", &[], parameters)
        .with_quiet(|env, this, _, _| crate::parameter::quiet_all(env, &reflected(this).ok()?)),
    MethodEntry::public("getStaticVariables", &[], |c, o, _| {
        engine(c)?.reflect_statics(&reflected(o)?.target)
    }),
    MethodEntry::public("returnsReference", &[], |_, o, _| {
        data(o, |f| Value::Bool(f.returns_reference))
    })
    .with_direct(direct_returns_reference),
    MethodEntry::public("hasReturnType", &[], |_, o, _| {
        data(o, |f| Value::Bool(f.return_type.is_some()))
    })
    .with_direct(direct_has_return_type),
    MethodEntry::public("getReturnType", &[], |c, o, _| {
        crate::types::make(c, reflected(o)?.return_type.as_ref())
    })
    .with_quiet(|env, this, _, _| {
        let function = crate::quiet_state::<Rc<FunctionInfo>>(this)?;
        crate::types::quiet_make(env, function.return_type.as_ref())
    }),
    MethodEntry::public("hasTentativeReturnType", &[], |_, o, _| {
        data(o, |f| Value::Bool(f.tentative_return_type.is_some()))
    }),
    MethodEntry::public("getTentativeReturnType", &[], |c, o, _| {
        crate::types::make(c, reflected(o)?.tentative_return_type.as_ref())
    }),
    MethodEntry::public_async("getAttributes", crate::attribute::FILTER, attributes)
        .with_quiet(quiet_attributes),
];

pub(crate) fn make(context: &mut dyn Context, target: FunctionTarget) -> NativeResult {
    let function = engine(context)?.reflect_function(&target)?;
    let value = allocate_reflector(
        context,
        reflector_kind(&function),
        function.names(),
        function.clone(),
    )?;
    if let Value::Object(object) = &value
        && matches!(
            function.target,
            FunctionTarget::Closure(_) | FunctionTarget::ClosureInvoke(_)
        )
    {
        keep_closure(object, &function.target);
    }
    Ok(value)
}

fn reflector_kind(function: &FunctionInfo) -> ReflectorKind {
    if function.member.is_some() {
        ReflectorKind::Method
    } else {
        ReflectorKind::Function
    }
}

/// [`make`] for a function reflected before, in a quiet method.
pub(crate) fn quiet_method(
    env: &mut dyn phera_extension_api::MethodEnv,
    class: u32,
    name: &str,
) -> Option<Value> {
    let function = env.reflected_method(class, name)?;
    crate::quiet_reflector(
        env,
        reflector_kind(&function),
        function.names(),
        function.clone(),
    )
}

fn construct(
    context: &mut dyn Context,
    this: Option<&Shared<Object>>,
    args: &[Value],
) -> NativeResult {
    let target = match args.first() {
        Some(Value::Object(object)) if object.class.name() == "Closure" => {
            FunctionTarget::Closure(Shared::downgrade(object))
        }
        Some(Value::InternedStr(name)) => FunctionTarget::Named(name.to_string_lossy()),
        Some(Value::String(name)) => FunctionTarget::Named(name.to_string_lossy()),
        other => {
            return Err(phera_extension_api::NativeError::type_error(format!(
                "ReflectionFunction::__construct(): Argument #1 ($function) must be of type Closure|string, {} given",
                other.map_or("null".into(), Value::type_name)
            )));
        }
    };
    let function = engine(context)?.reflect_function(&target)?;
    let object = receiver(this)?;
    keep_closure(object, &function.target);
    bind_value(object, Some(function.names()[0].clone()), function.clone())
}

pub(crate) fn keep_closure(object: &Object, target: &FunctionTarget) {
    match target {
        FunctionTarget::Closure(closure) | FunctionTarget::ClosureInvoke(closure) => {
            if let Some(closure) = closure.upgrade() {
                crate::keep(object, Value::Object(closure));
            }
        }
        _ => {
            if object
                .native
                .try_borrow()
                .is_ok_and(|native| native.is_some())
            {
                object.remove(&ArrayKey::str(crate::RETAINED));
            }
        }
    }
}

pub(crate) fn reflected(
    this: Option<&Shared<Object>>,
) -> Result<Rc<FunctionInfo>, phera_extension_api::NativeError> {
    load(this)
}

pub(crate) fn data(
    this: Option<&Shared<Object>>,
    result: impl FnOnce(&FunctionInfo) -> Value,
) -> NativeResult {
    inspect(this, |function: &Rc<FunctionInfo>| result(function))
}

fn name_parts(function: &FunctionInfo) -> (&str, &str) {
    if function.anonymous || function.member.is_some() {
        ("", function.name.as_str())
    } else {
        split(&function.name)
    }
}

fn parameters(
    context: &mut dyn Context,
    this: Option<&Shared<Object>>,
    _: &[Value],
) -> NativeResult {
    let function = reflected(this)?;
    let parameters = crate::frameless::get_parameters(&function);
    let mut result = PhpArray::with_capacity(parameters.len());
    for position in 0..parameters.len() {
        result.push(crate::parameter::make(context, &function, position)?)?;
    }
    Ok(Value::from(result))
}

fn class(
    context: &mut dyn Context,
    this: Option<Shared<Object>>,
    select: fn(&FunctionInfo) -> Option<&str>,
) -> LocalFuture<'_, NativeResult> {
    Box::pin(async move {
        let function = reflected(this.as_ref())?;
        match select(&function) {
            Some(name) => reflect_class(context, name).await,
            None => Ok(Value::Null),
        }
    })
}

fn attributes(
    context: &mut dyn Context,
    this: Option<Shared<Object>>,
    arguments: Vec<Value>,
) -> LocalFuture<'_, NativeResult> {
    Box::pin(async move {
        let function = reflected(this.as_ref())?;
        crate::attribute::list(
            context,
            &function.attributes,
            &arguments,
            "ReflectionFunctionAbstract",
        )
        .await
    })
}

/// Calls a reflected function for the method `traced`, which a trace taken
/// inside the function shows.
pub(crate) fn call<'a>(
    context: &'a mut dyn Context,
    traced: (&'static str, Option<Shared<Object>>, Vec<Value>),
    target: FunctionTarget,
    receiver: Option<Shared<Object>>,
    arguments: PhpArray,
) -> LocalFuture<'a, NativeResult> {
    Box::pin(async move {
        let (name, this, shown) = traced;
        context.push_callback_frame(name, this, shown);
        let result = match engine(context) {
            Ok(engine) => engine.reflect_invoke(target, receiver, arguments).await,
            Err(error) => Err(error),
        };
        context.pop_callback_frame();
        result
    })
}

pub(crate) fn forwarded_arguments(
    args: &[Value],
    skip: usize,
    named: &[(usize, PhpString)],
) -> Result<PhpArray, phera_extension_api::NativeError> {
    if named.is_empty() {
        let values = args.get(skip..).unwrap_or_default();
        return Ok(PhpArray::from_values(values.iter().cloned(), values.len()));
    }
    let mut array = PhpArray::new();
    let mut named = named.iter().peekable();
    for (index, argument) in args.iter().enumerate().skip(skip) {
        if named.peek().is_some_and(|(position, _)| *position == index)
            && let Some((_, name)) = named.next()
        {
            array.insert(ArrayKey::String(name.clone()), argument.clone());
        } else {
            array.push(argument.clone())?;
        }
    }
    Ok(array)
}

pub(crate) fn argument_array(args: &[Value], index: usize) -> PhpArray {
    phera_extension_api::args::array(args, index)
        .map(|array| (**array).clone())
        .unwrap_or_default()
}

pub(crate) fn method(
    function: &FunctionInfo,
) -> Result<&MemberInfo, phera_extension_api::NativeError> {
    function
        .member
        .as_ref()
        .ok_or_else(|| exception("Not a reflected method"))
}

/// A getter run by the interpreter loop itself (a direct method): it reads
/// the reflected function from the object's state, and gives `None`, for
/// the ordinary call to raise PHP's error, when arguments were passed.
pub(crate) fn direct(
    object: &Object,
    arguments: &[Option<Value>],
    read: impl FnOnce(&FunctionInfo) -> Value,
) -> Option<Value> {
    if !arguments.is_empty() {
        return None;
    }
    let native = object.native.try_borrow().ok()?;
    let function = native.as_ref()?.downcast_ref::<Rc<FunctionInfo>>()?;
    Some(read(function))
}

fn direct_get_name(object: &Object, arguments: &[Option<Value>]) -> Option<Value> {
    direct(object, arguments, |f| f.names()[0].clone())
}

fn direct_is_closure(object: &Object, arguments: &[Option<Value>]) -> Option<Value> {
    direct(object, arguments, |f| Value::Bool(f.is_closure))
}

fn direct_is_deprecated(object: &Object, arguments: &[Option<Value>]) -> Option<Value> {
    direct(object, arguments, |f| Value::Bool(f.deprecated))
}

fn direct_is_internal(object: &Object, arguments: &[Option<Value>]) -> Option<Value> {
    direct(object, arguments, |f| Value::Bool(f.source.is_none()))
}

fn direct_is_user_defined(object: &Object, arguments: &[Option<Value>]) -> Option<Value> {
    direct(object, arguments, |f| Value::Bool(f.source.is_some()))
}

fn direct_is_generator(object: &Object, arguments: &[Option<Value>]) -> Option<Value> {
    direct(object, arguments, |f| Value::Bool(f.is_generator))
}

fn direct_is_static(object: &Object, arguments: &[Option<Value>]) -> Option<Value> {
    direct(object, arguments, |f| Value::Bool(f.is_static))
}

fn direct_returns_reference(object: &Object, arguments: &[Option<Value>]) -> Option<Value> {
    direct(object, arguments, |f| Value::Bool(f.returns_reference))
}

fn direct_has_return_type(object: &Object, arguments: &[Option<Value>]) -> Option<Value> {
    direct(object, arguments, |f| Value::Bool(f.return_type.is_some()))
}

/// `getAttributes()` without a filter that needs a class.
pub(crate) fn quiet_attributes(
    env: &mut dyn phera_extension_api::MethodEnv,
    this: Option<&Shared<Object>>,
    _: &str,
    arguments: &[Option<Value>],
) -> Option<Value> {
    let reflected = crate::quiet_state::<Rc<FunctionInfo>>(this)?;
    crate::attribute::quiet_list(env, &reflected.attributes, arguments)
}
