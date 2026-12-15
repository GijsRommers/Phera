//! Queries over resolved metadata. The caller validates the receiver and
//! materializes ReflectionMethod and ReflectionParameter objects in its VM.
use phera_extension_api::{
    Value,
    reflection::{ClassInfo, FunctionInfo, MemberInfo, ParameterInfo, ReflectedClassKind},
};

/// Shared byte IDs follow standard (0–49), date (50–59), SPL (60–65),
/// reflection (66–79), ctype (80–90) and hash (91–93).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u8)]
pub enum FramelessId {
    /// [class_name]
    ClassGetName = 66,
    /// [is_instantiable]
    IsInstantiable,
    /// [class_is_abstract]
    ClassIsAbstract,
    /// [is_interface]
    IsInterface,
    /// [get_constructor]
    GetConstructor,
    /// [method_name]
    MethodGetName,
    /// [is_public]
    IsPublic,
    /// [method_is_abstract]
    MethodIsAbstract,
    /// [get_parameters]
    GetParameters,
    /// [parameter_name]
    ParameterGetName,
    /// [has_type]
    HasType,
    /// [is_optional]
    IsOptional,
    /// [is_default_value_available]
    IsDefaultValueAvailable,
    /// [allows_null]
    AllowsNull,
}

pub fn class_name(class: &ClassInfo) -> &Value {
    &class.name_value
}

pub fn is_instantiable(class: &ClassInfo) -> bool {
    class.instantiable
}

pub fn class_is_abstract(class: &ClassInfo) -> bool {
    class.is_abstract
}

pub fn is_interface(class: &ClassInfo) -> bool {
    class.kind == ReflectedClassKind::Interface
}

/// Lookup __construct on this linked class to preserve inherited constructors.
pub fn get_constructor(class: &ClassInfo) -> Option<u32> {
    class.constructor.as_ref().map(|_| class.id)
}

pub fn method_name(function: &FunctionInfo) -> &str {
    &function.name
}

pub fn is_public(member: &MemberInfo) -> bool {
    member.modifiers & 1 != 0
}

pub fn method_is_abstract(member: &MemberInfo) -> bool {
    member.modifiers & 64 != 0
}

pub fn get_parameters(function: &FunctionInfo) -> &[ParameterInfo] {
    &function.parameters
}

pub fn parameter_name(parameter: &ParameterInfo) -> &str {
    &parameter.name
}

pub fn has_type(parameter: &ParameterInfo) -> bool {
    parameter.declared_type.is_some()
}

pub fn is_optional(parameter: &ParameterInfo) -> bool {
    parameter.optional
}

pub fn is_default_value_available(parameter: &ParameterInfo) -> bool {
    parameter.default.is_some()
}

pub fn allows_null(parameter: &ParameterInfo) -> bool {
    parameter
        .declared_type
        .as_deref()
        .is_none_or(crate::types::allows_null)
}
