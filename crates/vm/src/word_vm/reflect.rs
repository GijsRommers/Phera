//! The declarations of the program as the reflection extension describes
//! them, for `new ReflectionClass($object)`.

use phera_bytecode::Visibility;
use phera_extension_api::reflection::{
    AttributeValue, ClassInfo, FunctionInfo, FunctionTarget, MemberInfo, ParameterInfo,
    ReflectedClassKind,
};
use phera_value::Value;

use super::WordVm;
use super::calls::Callee;
use super::classes::{Method, is};
use super::frame::NONE;

/// PHP's `ReflectionMethod::IS_*` bits.
const fn visibility_bit(visibility: Visibility) -> i64 {
    match visibility {
        Visibility::Public => 1,
        Visibility::Protected => 2,
        Visibility::Private => 4,
    }
}
const STATIC: i64 = 16;
const FINAL: i64 = 32;
const ABSTRACT: i64 = 64;

impl WordVm<'_> {
    pub fn describe_class(&self, class: u32) -> ClassInfo {
        let linked = &self.classes[class as usize];
        let kind = if linked.is(is::INTERFACE) {
            ReflectedClassKind::Interface
        } else {
            ReflectedClassKind::Class
        };
        let constructor = linked.magic.construct;
        let has_abstract_method = linked.methods.values().any(|method| method.is_abstract);
        let is_abstract = linked.is(is::ABSTRACT) || has_abstract_method;
        ClassInfo {
            id: class,
            name: linked.display.clone(),
            name_value: Value::from(linked.display.as_str()),
            kind,
            source: None,
            extension: None,
            parent: (linked.parent != NONE).then(|| self.class_name(linked.parent).to_owned()),
            interfaces: linked
                .interfaces
                .iter()
                .map(|&interface| self.class_name(interface).to_owned())
                .collect(),
            traits: Vec::new(),
            enum_backing: None,
            trait_aliases: Vec::new(),
            modifiers: 0,
            is_abstract,
            instantiable: kind == ReflectedClassKind::Class
                && !is_abstract
                && constructor.is_none_or(|method| method.visibility == Visibility::Public),
            cloneable: false,
            iterable: linked.is(is::ITERATOR) || linked.is(is::AGGREGATE),
            anonymous: self.text(linked.name).contains('\0'),
            constructor: constructor.map(|_| "__construct".to_owned()),
            attributes: Vec::new(),
        }
    }

    /// A method of a class, by its name in any case. `Err` for one that is
    /// built in, whose parameters this VM does not know.
    pub fn describe_method(&self, class: u32, name: &str) -> Option<Result<FunctionInfo, ()>> {
        let lower = name.to_ascii_lowercase();
        let word = self.heap.strings.find_interned(lower.as_bytes())?;
        let method = self.classes.get(class as usize)?.methods.get(&word)?;
        let Callee::User(function) = method.callee else {
            return Some(Err(()));
        };
        Some(Ok(self.describe_function(function, method)))
    }

    fn describe_function(&self, function: u32, method: &Method) -> FunctionInfo {
        let linked = &self.program.functions[function as usize];
        let source = linked.source;
        let unit = self.program.unit;
        let class = self.class_name(method.declaring).to_owned();
        let name = self.text(method.name);
        let modifiers = visibility_bit(method.visibility)
            | if method.is_static { STATIC } else { 0 }
            | if method.is_final { FINAL } else { 0 }
            | if method.is_abstract { ABSTRACT } else { 0 };
        let parameters = source
            .parameters
            .iter()
            .enumerate()
            .map(|(position, parameter)| {
                let optional = position >= linked.required as usize;
                ParameterInfo {
                    name: unit.names[parameter.name.index()].clone(),
                    position,
                    declared_type: parameter
                        .ty
                        .map(|ty| unit.types[ty.index()].display.clone()),
                    by_reference: parameter.by_reference,
                    can_pass_by_value: !parameter.by_reference,
                    variadic: parameter.variadic,
                    optional,
                    promoted: false,
                    // Only whether there is one is asked of it here.
                    default: (optional && parameter.has_default)
                        .then(|| AttributeValue::Literal(Value::Null).into()),
                    default_constant: None,
                    default_display: parameter.default_display.clone(),
                    internal: false,
                    attributes: Vec::new(),
                }
            })
            .collect();
        let target = FunctionTarget::Method {
            class: class.clone(),
            name: name.clone(),
        };
        FunctionInfo {
            target,
            member: Some(MemberInfo {
                name: name.clone(),
                class: class.clone(),
                modifiers,
                lookup_class: class,
                ..MemberInfo::default()
            }),
            name,
            source: None,
            extension: None,
            parameters,
            returns_reference: false,
            return_type: source
                .return_type
                .map(|ty| unit.types[ty.index()].display.clone()),
            tentative_return_type: None,
            is_closure: false,
            anonymous: false,
            is_static: method.is_static,
            is_generator: source.is_generator,
            deprecated: false,
            closure_this: None,
            closure_scope: None,
            closure_called: None,
            attributes: Vec::new(),
        }
    }
}
