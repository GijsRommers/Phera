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
