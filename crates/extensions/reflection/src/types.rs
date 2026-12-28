//! `ReflectionNamedType` preserves `?int`; union members report their own names.

use phera_extension_api::value::Shared;
use std::rc::Rc;

use phera_extension_api::reflection::{DeclaredType, ReflectedType, ReflectorKind};
use phera_extension_api::{
    ClassEntry, ClassKind, Context, MethodEntry, NativeResult, Object, Registry, Value,
};

use crate::{UNCLONEABLE, allocate_reflector, inspect, load, values};

pub(crate) fn register(registry: &mut Registry) {
    registry.class(ClassEntry {
        kind: ClassKind::AbstractClass,
        interfaces: &["Stringable"],
        methods: const {
            &[
                MethodEntry::public("allowsNull", &[], |_, o, _| {
                    inspect(o, |ty: &Rc<ReflectedType>| {
                        Value::Bool(allows_null(&ty.text))
                    })
                })
                .tentative_return("bool")
                .with_direct(|o, a| direct(o, a, |ty| Value::Bool(allows_null(&ty.text)))),
                MethodEntry::public("__toString", &[], |_, o, _| {
                    inspect(o, |ty: &Rc<ReflectedType>| Value::from(ty.text.as_str()))
                })
                .returning("string")
                .with_direct(|o, a| direct(o, a, |ty| Value::from(ty.text.as_str()))),
            ]
        },
        hooks: Some(&UNCLONEABLE),
        ..ClassEntry::class("ReflectionType")
    });
    registry.class(ClassEntry {
        parent: Some("ReflectionType"),
        methods: const {
            &[
                MethodEntry::public("getName", &[], |_, o, _| {
                    inspect(o, |ty: &Rc<ReflectedType>| ty.name.clone())
                })
                .tentative_return("string")
                .with_direct(|o, a| direct(o, a, |ty| ty.name.duplicate())),
                MethodEntry::public("isBuiltin", &[], |_, o, _| {
                    inspect(o, |ty: &Rc<ReflectedType>| {
                        Value::Bool(is_builtin(ty.text.trim_start_matches('?')))
                    })
                })
                .tentative_return("bool")
                .with_direct(|o, a| {
                    direct(o, a, |ty| {
                        Value::Bool(is_builtin(ty.text.trim_start_matches('?')))
                    })
                }),
            ]
        },
        ..ClassEntry::class("ReflectionNamedType")
    });
    for name in ["ReflectionUnionType", "ReflectionIntersectionType"] {
        registry.class(ClassEntry {
            parent: Some("ReflectionType"),
            methods: const { &[MethodEntry::public("getTypes", &[], members).returning("array")] },
            ..ClassEntry::class(name)
        });
    }
}

/// A new reflector of `declared`, or `null` without a type.
pub(crate) fn make(context: &mut dyn Context, declared: Option<&DeclaredType>) -> NativeResult {
    match declared {
        Some(declared) => object(context, declared.reflected(describe).clone()),
        None => Ok(Value::Null),
    }
}

fn object(context: &mut dyn Context, ty: Rc<ReflectedType>) -> NativeResult {
    allocate_reflector(context, ty.kind, &[], ty)
}

/// [`make`] in a quiet method.
#[inline]
pub(crate) fn quiet_make(
    env: &mut dyn phera_extension_api::MethodEnv,
    declared: Option<&DeclaredType>,
) -> Option<Value> {
    let Some(declared) = declared else {
        return Some(Value::Null);
    };
    let ty = declared.reflected(describe);
    crate::quiet_reflector(env, ty.kind, &[], ty.clone())
}

/// What a declared type's reflector shows.
fn describe(declared: &str) -> ReflectedType {
    let (kind, text) = if declared.contains('|') {
        let items = declared.split('|').collect::<Vec<_>>();
        if let [first, "null"] | ["null", first] = items.as_slice()
            && !first.contains('&')
            && *first != "iterable"
        {
            (ReflectorKind::NamedType, format!("?{first}"))
        } else {
            (ReflectorKind::UnionType, normalize_union(items))
        }
    } else if declared.contains('&') {
        (
            ReflectorKind::IntersectionType,
            declared.trim_matches(['(', ')']).to_owned(),
        )
    } else {
        (ReflectorKind::NamedType, declared.to_owned())
    };
    ReflectedType {
        kind,
        name: Value::from(text.trim_start_matches('?')),
        text,
    }
}

fn members(context: &mut dyn Context, this: Option<&Shared<Object>>, _: &[Value]) -> NativeResult {
    let ty: Rc<ReflectedType> = load(this)?;
    let separator = match ty.kind {
        ReflectorKind::UnionType => '|',
        _ => '&',
    };
    let mut members = Vec::new();
    for member in ty.text.split(separator) {
        members.push(object(context, Rc::new(describe(member)))?);
    }
    values(members)
}

const BUILTIN_ORDER: &[&str] = &[
    "static", "callable", "object", "array", "string", "int", "float", "bool", "false", "true",
    "null",
];

fn normalize_union(mut members: Vec<&str>) -> String {
    if let Some(index) = members.iter().position(|member| *member == "iterable") {
        members[index] = "Traversable";
        members.push("array");
    }
    members.sort_by_key(|name| {
        BUILTIN_ORDER
            .iter()
            .position(|candidate| candidate == name)
            .map_or(0, |position| position + 1)
    });
    members
        .into_iter()
        .map(|member| {
            if member.contains('&') && !member.starts_with('(') {
                format!("({member})")
            } else {
                member.to_owned()
            }
        })
        .collect::<Vec<_>>()
        .join("|")
}

pub(crate) fn allows_null(text: &str) -> bool {
    text.starts_with('?') || text == "mixed" || text.split('|').any(|name| name == "null")
}

pub(crate) fn is_builtin(name: &str) -> bool {
    matches!(name, "mixed" | "void" | "never" | "iterable")
        || name != "static" && BUILTIN_ORDER.contains(&name)
}

fn direct(
    object: &Object,
    arguments: &[Option<Value>],
    read: impl FnOnce(&ReflectedType) -> Value,
) -> Option<Value> {
    if !arguments.is_empty() {
        return None;
    }
    let native = object.native.try_borrow().ok()?;
    let ty = native.as_ref()?.downcast_ref::<Rc<ReflectedType>>()?;
    Some(read(ty))
}
