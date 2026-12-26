//! What the compiler asks about a built-in function, for a file and for the
//! code of `eval()`.

/// How calls to the function `name` can be compiled; `None` for a function
/// that this process does not have.
pub fn native_function(
    registry: &phera_extension_api::Registry,
    name: &str,
) -> Option<phera_compiler::NativeFunction> {
    let name = phera_extension_api::folded_name(name);
    let Some(entry) = registry.get_called_function(&name) else {
        if crate::loop_takes_direct_calls(&name) {
            return Some(phera_compiler::NativeFunction::Direct {
                positional: 4,
                by_reference: 0,
            });
        }
        return crate::is_intrinsic_function(&name)
            .then_some(phera_compiler::NativeFunction::General);
    };
    Some(match entry.handler {
        phera_extension_api::NativeFn::DeprecatedSync(_)
        | phera_extension_api::NativeFn::DeprecatedAsync(_) => {
            phera_compiler::NativeFunction::General
        }
        phera_extension_api::NativeFn::Async(_)
            if registry.sync_selector(entry.name).is_none()
                && !crate::loop_takes_direct_calls(&name) =>
        {
            phera_compiler::NativeFunction::General
        }
        phera_extension_api::NativeFn::Async(_)
        | phera_extension_api::NativeFn::Sync(_)
        | phera_extension_api::NativeFn::Lean(_)
            if entry
                .params
                .last()
                .is_some_and(|parameter| parameter.variadic)
                && entry.params.iter().all(|parameter| !parameter.by_ref) =>
        {
            phera_compiler::NativeFunction::Direct {
                positional: 4,
                by_reference: 0,
            }
        }
        _ => direct_positions(entry.params),
    })
}

/// The parameters of a native function that an argument can be named after,
/// with the default values that PHP documents for them.
pub fn native_parameters(
    registry: &phera_extension_api::Registry,
    name: &str,
) -> Vec<phera_compiler::NativeParameter> {
    let name = phera_extension_api::folded_name(name);
    let Some(signature) = phera_extension_api::native_parameters::signature(&name) else {
        return Vec::new();
    };
    // The function's own record decides about a named argument at run time.
    // One that calls a parameter something else is left to it.
    let declared = registry
        .get_called_function(&name)
        .map(|entry| entry.params);
    signature
        .parameters()
        .enumerate()
        .take_while(|(index, parameter)| {
            !parameter.variadic
                && declared.is_none_or(|declared| {
                    declared
                        .get(*index)
                        .is_some_and(|declared| declared.name == parameter.name)
                })
        })
        .map(|(_, parameter)| phera_compiler::NativeParameter {
            name: parameter.name,
            default: match parameter.by_ref {
                true => None,
                false => parameter.default().and_then(literal_constant),
            },
        })
        .collect()
}

/// The value of the constant `name` of a built-in class, when reading it
/// does nothing else: `None` for a deprecated one and for an enum's case.
pub fn native_class_constant(
    registry: &phera_extension_api::Registry,
    class: &str,
    name: &str,
) -> Option<phera_bytecode::Constant> {
    use phera_bytecode::Constant;
    use phera_extension_api::ConstantValue;
    let (declaring, value) = declared_constant(registry, registry.get_class(class)?, name)?;
    if declaring
        .deprecated_constants
        .iter()
        .any(|(deprecated, _)| *deprecated == name)
    {
        return None;
    }
    Some(match value {
        ConstantValue::Null => Constant::Null,
        ConstantValue::Bool(value) => Constant::Bool(value),
        ConstantValue::Int(value) => Constant::Int(value),
        ConstantValue::Float(value) => Constant::Float(value),
        ConstantValue::String(value) => Constant::String(value.as_bytes().to_vec()),
        ConstantValue::EmptyArray => return None,
    })
}

/// The constant `name` of `class`, with the class that declares it: its own, one of
/// its interfaces (`DateTime::ATOM`) or one of its parent, as they are linked.
fn declared_constant<'a>(
    registry: &'a phera_extension_api::Registry,
    class: &'a phera_extension_api::ClassEntry,
    name: &str,
) -> Option<(
    &'a phera_extension_api::ClassEntry,
    phera_extension_api::ConstantValue,
)> {
    if let phera_extension_api::ClassKind::UnitEnum(cases) = class.kind
        && cases.contains(&name)
    {
        return None;
    }
    if let Some((_, value)) = class.constants.iter().find(|(own, _)| *own == name) {
        return Some((class, *value));
    }
    class
        .interfaces
        .iter()
        .rev()
        .chain(&class.parent)
        .find_map(|inherited| declared_constant(registry, registry.get_class(inherited)?, name))
}

fn literal_constant(
    default: phera_extension_api::native_parameters::StubDefault,
) -> Option<phera_bytecode::Constant> {
    use phera_bytecode::Constant;
    Some(match default.literal()? {
        phera_value::Value::Null => Constant::Null,
        phera_value::Value::Boolean(value) => Constant::Bool(value.get()),
        phera_value::Value::Int(value) => Constant::Int(value),
        phera_value::Value::Double(value) => Constant::Float(value.get()),
        phera_value::Value::Array(array) if array.is_empty() => Constant::Array(Vec::new()),
        text => Constant::String(text.as_str_bytes()?.to_vec()),
    })
}

/// How a native function's leading parameters can be passed by position:
/// by value, and (within the four a direct call checks) by reference when
/// the parameter takes a variable of any type as it is, as `$matches` of
/// `preg_match`. A by-reference parameter of a declared type, or one a
/// variadic follows, ends them.
fn direct_positions(parameters: &[phera_extension_api::Param]) -> phera_compiler::NativeFunction {
    let mut by_reference = 0u64;
    let mut positional = 0;
    for (index, parameter) in parameters.iter().enumerate() {
        if parameter.variadic {
            break;
        }
        if parameter.by_ref {
            let any = matches!(
                parameter.ty,
                phera_extension_api::ParamType::Mixed | phera_extension_api::ParamType::Untyped
            );
            if !any || index >= 4 || parameters.iter().any(|later| later.variadic) {
                break;
            }
            by_reference |= 1 << index;
        }
        positional = index + 1;
    }
    phera_compiler::NativeFunction::Direct {
        positional,
        by_reference,
    }
}
