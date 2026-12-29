//! `ReflectionParameter('handle', 'request')` selects a parameter by name or position.

use phera_extension_api::value::Shared;
use std::rc::Rc;

use phera_extension_api::reflection::{
    FunctionInfo, FunctionTarget, ParameterDefault, ParameterInfo, ReflectorKind,
};
use phera_extension_api::{
    ArrayKey, ClassEntry, Context, LocalFuture, MethodEntry, NativeResult, Object, Param,
    ParamType, Registry, Value,
};

use crate::class::{NAME_PROPERTY, reflect_class, target_class};
use crate::{
    UNCLONEABLE, allocate_reflector, bind_value, engine, exception, inspect, load, receiver,
};

#[derive(Clone)]
pub(crate) struct ReflectedParameter {
    pub(crate) function: Rc<FunctionInfo>,
    pub(crate) position: usize,
}

impl ReflectedParameter {
    fn info(&self) -> Result<&ParameterInfo, phera_extension_api::NativeError> {
        parameter_info(&self.function, self.position)
    }
}

fn parameter_info(
    function: &FunctionInfo,
    position: usize,
) -> Result<&ParameterInfo, phera_extension_api::NativeError> {
    crate::frameless::get_parameters(function)
        .get(position)
        .ok_or_else(|| exception("The parameter specified by its offset could not be found"))
}

pub(crate) fn register(registry: &mut Registry) {
    registry.class(ClassEntry {
        interfaces: &["Reflector"],
        properties: &[NAME_PROPERTY],
        methods: const {
            &[
                MethodEntry::public_async(
                    "__construct",
                    const {
                        &[
                            Param::new("function", ParamType::Mixed),
                            Param::new("param", ParamType::IntOrString),
                        ]
                    },
                    construct,
                )
                .with_quiet(construct_known),
                MethodEntry::public("getName", &[], |_, o, _| {
                    data(o, |p| p.name_value().clone())
                })
                .with_direct(|o, a| direct(o, a, |p| p.name_value().clone())),
                MethodEntry::public("getPosition", &[], |_, o, _| {
                    data(o, |p| Value::Int(p.position as i64))
                })
                .with_direct(|o, a| direct(o, a, |p| Value::Int(p.position as i64))),
                MethodEntry::public("hasType", &[], |_, o, _| {
                    data(o, |p| Value::Bool(crate::frameless::has_type(p)))
                })
                .with_direct(|o, a| direct(o, a, |p| Value::Bool(crate::frameless::has_type(p)))),
                MethodEntry::public("getType", &[], |c, o, _| {
                    crate::types::make(c, parameter(o)?.info()?.declared_type.as_ref())
                })
                .with_quiet(|env, this, _, _| {
                    let parameter = parameter(this).ok()?;
                    crate::types::quiet_make(env, parameter.info().ok()?.declared_type.as_ref())
                }),
                MethodEntry::public("allowsNull", &[], |_, o, _| {
                    data(o, |p| Value::Bool(crate::frameless::allows_null(p)))
                })
                .with_direct(|o, a| {
                    direct(o, a, |p| Value::Bool(crate::frameless::allows_null(p)))
                }),
                MethodEntry::public("isOptional", &[], |_, o, _| {
                    data(o, |p| Value::Bool(crate::frameless::is_optional(p)))
                })
                .with_direct(|o, a| {
                    direct(o, a, |p| Value::Bool(crate::frameless::is_optional(p)))
                }),
                MethodEntry::public("isVariadic", &[], |_, o, _| {
                    data(o, |p| Value::Bool(p.variadic))
                })
                .with_direct(|o, a| direct(o, a, |p| Value::Bool(p.variadic))),
                MethodEntry::public("isPassedByReference", &[], |_, o, _| {
                    data(o, |p| Value::Bool(p.by_reference))
                })
                .with_direct(|o, a| direct(o, a, |p| Value::Bool(p.by_reference))),
                MethodEntry::public("canBePassedByValue", &[], |_, o, _| {
                    data(o, |p| Value::Bool(p.can_pass_by_value))
                })
                .with_direct(|o, a| direct(o, a, |p| Value::Bool(p.can_pass_by_value))),
                MethodEntry::public("isPromoted", &[], |_, o, _| {
                    data(o, |p| Value::Bool(p.promoted))
                })
                .with_direct(|o, a| direct(o, a, |p| Value::Bool(p.promoted))),
                MethodEntry::public("isDefaultValueAvailable", &[], |_, o, _| {
                    data(o, |p| {
                        Value::Bool(crate::frameless::is_default_value_available(p))
                    })
                })
                .with_direct(|o, a| {
                    direct(o, a, |p| {
                        Value::Bool(crate::frameless::is_default_value_available(p))
                    })
                }),
                MethodEntry::public_async("getDefaultValue", &[], default_value)
                    .with_direct(|o, a| direct_opt(o, a, literal_default))
                    .with_quiet(|env, this, _, _| {
                        let parameter = crate::quiet_state::<ReflectedParameter>(this)?;
                        let info = parameter.info().ok()?;
                        literal_default(info).or_else(|| match info.default.as_ref()? {
                            // An array of literals, evaluated before.
                            ParameterDefault::Expression(initializer) => {
                                env.initializer_literal(initializer).cloned()
                            }
                            _ => None,
                        })
                    }),
                MethodEntry::public("isDefaultValueConstant", &[], |_, o, _| {
                    inspect(o, |parameter: &ReflectedParameter| {
                        let parameter = require_default(parameter)?;
                        Ok(Value::Bool(parameter.default_constant.is_some()))
                    })?
                })
                .with_direct(direct_is_default_value_constant),
                MethodEntry::public("getDefaultValueConstantName", &[], |_, o, _| {
                    inspect(o, |parameter: &ReflectedParameter| {
                        let parameter = require_default(parameter)?;
                        Ok(parameter
                            .default_constant
                            .as_ref()
                            .map_or(Value::Null, |name| Value::from(name.as_str())))
                    })?
                }),
                MethodEntry::public("getDeclaringFunction", &[], |c, o, _| {
                    crate::function::make(c, parameter(o)?.function.target.clone())
                })
                .with_quiet(|env, this, _, _| {
                    let parameter = crate::quiet_state::<ReflectedParameter>(this)?;
                    crate::function::quiet_known(env, &parameter.function)
                }),
                MethodEntry::public_async("getDeclaringClass", &[], declaring).with_quiet(
                    |env, this, _, _| match &parameter(this).ok()?.function.member {
                        Some(member) => crate::class::quiet_class(env, &member.class),
                        None => Some(Value::Null),
                    },
                ),
                MethodEntry::public_async("getClass", &[], legacy_class).with_preparation(
                    |c, _, _| {
                        phera_extension_api::deprecated_method(c, "ReflectionParameter::getClass")
                    },
                ),
                MethodEntry::public("isArray", &[], |_, o, _| legacy_type(o, "array"))
                    .with_preparation(|c, _, _| {
                        phera_extension_api::deprecated_method(c, "ReflectionParameter::isArray")
                    }),
                MethodEntry::public("isCallable", &[], |_, o, _| legacy_type(o, "callable"))
                    .with_preparation(|c, _, _| {
                        phera_extension_api::deprecated_method(c, "ReflectionParameter::isCallable")
                    }),
                MethodEntry::public_async(
                    "getAttributes",
                    crate::attribute::FILTER,
                    |c, o, args| {
                        Box::pin(async move {
                            let parameter = parameter(o.as_ref())?;
                            crate::attribute::list(
                                c,
                                &parameter.info()?.attributes,
                                &args,
                                "ReflectionParameter",
                            )
                            .await
                        })
                    },
                )
                .with_quiet(|env, this, _, arguments| {
                    let parameter = crate::quiet_state::<ReflectedParameter>(this)?;
                    crate::attribute::quiet_list(env, &parameter.info().ok()?.attributes, arguments)
                }),
                MethodEntry::public("__toString", &[], |_, o, _| {
                    data(o, |p| {
                        Value::from(crate::function::display::display_parameter(p))
                    })
                })
                .returning("string"),
            ]
        },
        hooks: Some(&UNCLONEABLE),
        ..ClassEntry::class("ReflectionParameter")
    });
}

fn parameter(
    this: Option<&Shared<Object>>,
) -> Result<ReflectedParameter, phera_extension_api::NativeError> {
    load(this)
}

fn data(this: Option<&Shared<Object>>, read: impl FnOnce(&ParameterInfo) -> Value) -> NativeResult {
    inspect(this, |parameter: &ReflectedParameter| {
        Ok(read(parameter.info()?))
    })?
}

fn direct_opt(
    object: &Object,
    arguments: &[Option<Value>],
    read: impl FnOnce(&ParameterInfo) -> Option<Value>,
) -> Option<Value> {
    if !arguments.is_empty() {
        return None;
    }
    let native = object.native.try_borrow().ok()?;
    let parameter = native.as_ref()?.downcast_ref::<ReflectedParameter>()?;
    let info = parameter.function.parameters.get(parameter.position)?;
    read(info)
}

fn direct(
    object: &Object,
    arguments: &[Option<Value>],
    read: impl FnOnce(&ParameterInfo) -> Value,
) -> Option<Value> {
    direct_opt(object, arguments, |info| Some(read(info)))
}

fn direct_is_default_value_constant(object: &Object, arguments: &[Option<Value>]) -> Option<Value> {
    direct_opt(object, arguments, |p| {
        p.default
            .as_ref()
            .map(|_| Value::Bool(p.default_constant.is_some()))
    })
}

pub(crate) fn make(
    context: &mut dyn Context,
    function: &Rc<FunctionInfo>,
    position: usize,
) -> NativeResult {
    let value = ReflectedParameter {
        function: function.clone(),
        position,
    };
    let name = parameter_info(function, position)?.name_value();
    let closure = match &value.function.target {
        FunctionTarget::Closure(closure) | FunctionTarget::ClosureInvoke(closure) => {
            closure.upgrade()
        }
        _ => None,
    };
    let reflected = allocate_reflector(
        context,
        ReflectorKind::Parameter,
        std::slice::from_ref(name),
        value,
    )?;
    if let (Some(closure), Value::Object(object)) = (closure, &reflected) {
        crate::keep(object, Value::Object(closure));
    }
    Ok(reflected)
}

/// Every parameter of a function that is no closure, in a quiet method.
pub(crate) fn quiet_all(
    env: &mut dyn phera_extension_api::MethodEnv,
    function: &Rc<FunctionInfo>,
) -> Option<Value> {
    if matches!(
        function.target,
        FunctionTarget::Closure(_) | FunctionTarget::ClosureInvoke(_)
    ) {
        return None;
    }
    let mut parameters = Vec::with_capacity(function.parameters.len());
    for (position, parameter) in function.parameters.iter().enumerate() {
        let reflected = crate::quiet_reflector(
            env,
            ReflectorKind::Parameter,
            std::slice::from_ref(parameter.name_value()),
            ReflectedParameter {
                function: function.clone(),
                position,
            },
        )?;
        parameters.push(Some(reflected));
    }
    Some(crate::reflector_list(parameters))
}

fn construct(
    context: &mut dyn Context,
    this: Option<Shared<Object>>,
    args: Vec<Value>,
) -> LocalFuture<'_, NativeResult> {
    Box::pin(async move {
        let value = args.first().ok_or_else(|| exception("Missing function"))?;
        let target = function_target(value)?;
        if let FunctionTarget::Method { class, .. } = &target {
            engine(context)?.reflect_class(class).await?;
        }
        let function = engine(context)?.reflect_function(&target)?;
        let position = select_parameter(&function, args.get(1))?;
        bind_parameter(receiver(this.as_ref())?, function, position)
    })
}

/// Resolve only declarations already reflected in this request. A closure's
/// __invoke signature belongs to the individual closure, never the class.
fn construct_known(
    env: &mut dyn phera_extension_api::MethodEnv,
    this: Option<&Shared<Object>>,
    _: &str,
    args: &[Option<Value>],
) -> Option<Value> {
    let [Some(target), Some(selector)] = args else {
        return None;
    };
    let function = match target {
        Value::Array(pair) => {
            let receiver = pair.get_int(0)?;
            let method = std::str::from_utf8(pair.get_int(1)?.as_str_bytes()?).ok()?;
            crate::method::known_method(env, receiver, method)?
        }
        Value::Object(object) if object.class.name() != "Closure" => {
            crate::method::known_method(env, target, "__invoke")?
        }
        Value::String(_) | Value::InternedStr(_) => env.function_info(target)?,
        _ => return None,
    };
    let position = parameter_position(&function, selector)?;
    let object = this?;
    // Reinitialization may release a retained closure.
    if object.native.try_borrow_mut().ok()?.is_some() {
        return None;
    }
    bind_parameter(object, function, position).ok()
}

fn parameter_position(function: &FunctionInfo, selector: &Value) -> Option<usize> {
    if let Value::Int(index) = selector {
        return usize::try_from(*index)
            .ok()
            .filter(|&i| i < function.parameters.len());
    }
    let name = selector.as_str_bytes()?;
    function
        .parameters
        .iter()
        .position(|p| p.name.as_bytes() == name)
}

fn select_parameter(
    function: &FunctionInfo,
    selector: Option<&Value>,
) -> Result<usize, phera_extension_api::NativeError> {
    selector.and_then(|arg| parameter_position(function, arg)).ok_or_else(|| match selector {
        Some(Value::Int(index)) if *index < 0 => phera_extension_api::NativeError::value_error(
            "ReflectionParameter::__construct(): Argument #2 ($param) must be greater than or equal to 0",
        ),
        Some(Value::String(_) | Value::InternedStr(_)) => exception("The parameter specified by its name could not be found"),
        _ => exception("The parameter specified by its offset could not be found"),
    })
}

fn bind_parameter(object: &Object, function: Rc<FunctionInfo>, position: usize) -> NativeResult {
    let name = function.parameters[position].name_value().clone();
    crate::function::keep_closure(object, &function.target);
    bind_value(
        object,
        Some(name),
        ReflectedParameter { function, position },
    )
}

fn function_target(value: &Value) -> Result<FunctionTarget, phera_extension_api::NativeError> {
    match value {
        Value::InternedStr(name) => Ok(FunctionTarget::Named(name.to_string_lossy())),
        Value::String(name) => Ok(FunctionTarget::Named(name.to_string_lossy())),
        Value::Object(object) if object.class.name() == "Closure" => {
            Ok(FunctionTarget::Closure(Shared::downgrade(object)))
        }
        Value::Object(object) => Ok(FunctionTarget::Method {
            class: object.class.name().into(),
            name: "__invoke".into(),
        }),
        Value::Array(array) => {
            let (Some(class), Some(method)) = (
                array.get(&ArrayKey::Int(0)),
                array.get(&ArrayKey::Int(1)).and_then(Value::str_ref),
            ) else {
                return Err(exception(
                    "Expected array($object, $method) or array($classname, $method)",
                ));
            };
            Ok(crate::method::method_target(
                class,
                target_class(class)?.into_owned(),
                method.to_string_lossy(),
            ))
        }
        _ => Err(exception(format!(
            "ReflectionParameter::__construct(): Argument #1 ($function) must be a string, an array(class, method), or a callable object, {} given",
            value.value_name()
        ))),
    }
}

fn require_default(
    parameter: &ReflectedParameter,
) -> Result<&ParameterInfo, phera_extension_api::NativeError> {
    let info = parameter.info()?;
    if info.default.is_none() {
        return Err(exception(
            "Internal error: Failed to retrieve the default value",
        ));
    }
    Ok(info)
}

fn default_value(
    context: &mut dyn Context,
    this: Option<Shared<Object>>,
    _: Vec<Value>,
) -> LocalFuture<'_, NativeResult> {
    Box::pin(async move {
        let parameter = parameter(this.as_ref())?;
        let info = require_default(&parameter)?;
        if let Some(value) = literal_default(info) {
            return Ok(value);
        }
        match info.default.clone() {
            Some(ParameterDefault::Literal(value)) => Ok(value),
            Some(ParameterDefault::Expression(initializer)) => {
                engine(context)?.reflect_evaluate(initializer).await
            }
            Some(ParameterDefault::NativeEnumCase { class, case }) => {
                engine(context)?.reflect_class_constant(class, case)
            }
            None => Err(exception(
                "Internal error: Failed to retrieve the default value",
            )),
        }
    })
}

/// The default value when it is written out: `$page = 1`.
fn literal_default(info: &ParameterInfo) -> Option<Value> {
    match info.default.as_ref()? {
        ParameterDefault::Literal(Value::Int(number))
            if !info.internal && info.declared_type.as_deref().is_some_and(default_is_float) =>
        {
            Some(Value::Float(*number as f64))
        }
        ParameterDefault::Literal(value) => Some(value.clone()),
        _ => None,
    }
}

fn default_is_float(ty: &str) -> bool {
    let mut members = ty.trim_start_matches('?').split('|');
    members.clone().any(|member| member == "float") && !members.any(|member| member == "int")
}

fn declaring(
    context: &mut dyn Context,
    this: Option<Shared<Object>>,
    _: Vec<Value>,
) -> LocalFuture<'_, NativeResult> {
    Box::pin(async move {
        let parameter = parameter(this.as_ref())?;
        match &parameter.function.member {
            Some(member) => reflect_class(context, &member.class).await,
            None => Ok(Value::Null),
        }
    })
}

fn legacy_class(
    context: &mut dyn Context,
    this: Option<Shared<Object>>,
    _: Vec<Value>,
) -> LocalFuture<'_, NativeResult> {
    Box::pin(async move {
        let parameter = parameter(this.as_ref())?;
        let Some(declared) = parameter.info()?.declared_type.as_deref() else {
            return Ok(Value::Null);
        };
        let declared = declared.trim_start_matches('?');
        match declared {
            "self" => match &parameter.function.member {
                Some(member) => reflect_class(context, &member.class).await,
                None => Ok(Value::Null),
            },
            "parent" => {
                if let Some(member) = &parameter.function.member
                    && let Some(parent) = engine(context)?
                        .reflect_class(&member.class)
                        .await?
                        .parent
                        .clone()
                {
                    return reflect_class(context, &parent).await;
                }
                Ok(Value::Null)
            }
            _ if crate::types::is_builtin(declared) || declared.contains(['|', '&']) => {
                Ok(Value::Null)
            }
            _ => reflect_class(context, declared).await,
        }
    })
}

fn legacy_type(this: Option<&Shared<Object>>, ty: &str) -> NativeResult {
    data(this, |parameter| {
        Value::Bool(
            parameter
                .declared_type
                .as_deref()
                .is_some_and(|declared| declared.trim_start_matches('?') == ty),
        )
    })
}
