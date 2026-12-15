//! What a class may change of what it inherits.
//!
//! ```php
//! class Shape { public function area(): float { ... } }
//! class Square extends Shape { private function area(): string { ... } }
//! // Fatal error: Access level to Square::area() must be public (as in class Shape)
//! ```
//!
//! The checks run once, while a class is linked. A class that fails one ends
//! the program, as in PHP.

use std::borrow::Cow;

use phera_bytecode::{Parameter, TypeId, Visibility};
use phera_extension_api::{ConstantValue, MethodReturn, Param};

use super::calls::Callee;
use super::classes::{Method, Property, is};
use super::errors::Severity;
use super::frame::NONE;
use super::{Res, WordVm};

/// The declared parameters and return type of a method of an extension.
#[derive(Clone, Copy)]
pub struct HostSignature {
    pub parameters: &'static [Param],
    pub returns: Option<MethodReturn>,
}

struct SignatureParameter<'a> {
    name: &'a str,
    ty: Option<Cow<'a, str>>,
    by_reference: bool,
    variadic: bool,
    optional: bool,
    /// The default as it is written, for messages.
    default: Option<Cow<'a, str>>,
}

struct Signature<'a> {
    /// The class that declares the method, which `self` means.
    class: u32,
    name: String,
    parameters: Vec<SignatureParameter<'a>>,
    returns: Option<&'a str>,
    /// PHP only warns about a return type it added to its own methods later.
    tentative: bool,
    returns_reference: bool,
}

/// How one type relates to another when every class was known.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Fit {
    Fits,
    Differs,
    /// It depends on a class that is not declared yet.
    Unknown,
}

impl From<bool> for Fit {
    fn from(fits: bool) -> Self {
        if fits { Self::Fits } else { Self::Differs }
    }
}

impl Fit {
    /// Fits when all do; an unknown decides only if nothing differs.
    fn all(parts: impl Iterator<Item = Self>) -> Self {
        parts.fold(Self::Fits, |all, part| match (all, part) {
            (Self::Differs, _) | (_, Self::Differs) => Self::Differs,
            (Self::Unknown, _) | (_, Self::Unknown) => Self::Unknown,
            _ => Self::Fits,
        })
    }

    /// Fits when one does.
    fn any(parts: impl Iterator<Item = Self>) -> Self {
        parts.fold(Self::Differs, |any, part| match (any, part) {
            (Self::Fits, _) | (_, Self::Fits) => Self::Fits,
            (Self::Unknown, _) | (_, Self::Unknown) => Self::Unknown,
            _ => Self::Differs,
        })
    }
}

/// The word PHP uses, and the rest of the sentence when a subclass may also
/// be more open.
const fn required_access(inherited: Visibility) -> (&'static str, &'static str) {
    match inherited {
        Visibility::Public => ("public", ""),
        _ => ("protected", " or weaker"),
    }
}

pub(super) const fn narrows(inherited: Visibility, own: Visibility) -> bool {
    matches!(
        (inherited, own),
        (
            Visibility::Public,
            Visibility::Protected | Visibility::Private
        ) | (Visibility::Protected, Visibility::Private)
    )
}

impl WordVm<'_> {
    /// Checks a method of `class` against the one of the same name it
    /// inherits from a parent or an interface.
    pub(super) fn check_override(&mut self, class: u32, inherited: Method, own: Method) -> Res {
        let line = self.declaration_line(own);
        let constructor = own.name == self.words.construct;
        if inherited.visibility == Visibility::Private && !(constructor && inherited.is_final) {
            return Ok(());
        }
        let parent = self.class_name(inherited.declaring).to_owned();
        let child = self.class_name(class).to_owned();
        let (base_name, own_name) = (self.text(inherited.name), self.text(own.name));
        if inherited.is_final {
            let message = format!("Cannot override final method {parent}::{base_name}()");
            return self.fatal(message, line);
        }
        if inherited.is_static != own.is_static {
            let (before, after) = match inherited.is_static {
                true => ("static", "non static"),
                false => ("non static", "static"),
            };
            let message = format!(
                "Cannot make {before} method {parent}::{base_name}() {after} in class {child}"
            );
            return self.fatal(message, line);
        }
        if own.is_abstract && !inherited.is_abstract {
            let message = format!(
                "Cannot make non abstract method {parent}::{base_name}() abstract in class {child}"
            );
            return self.fatal(message, line);
        }
        if narrows(inherited.visibility, own.visibility) {
            let (access, or_weaker) = required_access(inherited.visibility);
            let message = format!(
                "Access level to {child}::{own_name}() must be {access} (as in class {parent}){or_weaker}"
            );
            return self.fatal(message, line);
        }
        if constructor {
            let parent = self.classes[class as usize].parent;
            if parent != NONE && self.prescribed_constructor(parent) {
                return self.unsupported("a constructor prescribed further up");
            }
            if !inherited.is_abstract {
                return Ok(());
            }
        }
        self.check_signature(inherited, own, line)
    }

    /// Whether a class has a constructor with a body, while something it
    /// extends or implements declares an abstract one. PHP holds every
    /// constructor below to only one of those declarations.
    fn prescribed_constructor(&self, class: u32) -> bool {
        let constructor = |class: u32| {
            self.classes[class as usize]
                .methods
                .get(&self.words.construct)
        };
        constructor(class).is_some_and(|own| !own.is_abstract)
            && self.classes[class as usize]
                .supers
                .iter()
                .any(|&above| constructor(above).is_some_and(|method| method.is_abstract))
    }

    fn check_signature(&mut self, inherited: Method, own: Method, line: u32) -> Res {
        let (Some(base), Some(child)) = (self.signature(inherited), self.signature(own)) else {
            return Ok(());
        };
        let parameters = self.parameters_fit(&base, &child);
        let returns = match base.returns {
            None => Fit::Fits,
            Some(wanted) => match child.returns {
                None => Fit::Differs,
                Some(given) => self.subtype(given, child.class, wanted, base.class),
            },
        };
        let (parent_text, child_text) = (self.display(&base), self.display(&child));
        if parameters == Fit::Fits && returns == Fit::Fits {
            return Ok(());
        }
        if parameters == Fit::Fits && returns == Fit::Differs && base.tentative {
            return match self.accepts_return_type_change(own) {
                true => Ok(()),
                false => {
                    let message = format!(
                        "Return type of {child_text} should either be compatible with \
                         {parent_text}, or the #[\\ReturnTypeWillChange] attribute should be used \
                         to temporarily suppress the notice"
                    );
                    self.diagnose_at(Severity::Deprecated, &message, line)
                }
            };
        }
        if parameters == Fit::Unknown || returns == Fit::Unknown {
            return self.unsupported("a method signature with a class that is not declared yet");
        }
        self.fatal(
            format!("Declaration of {child_text} must be compatible with {parent_text}"),
            line,
        )
    }

    /// Whether whoever calls the inherited method may call the new one.
    fn parameters_fit(&self, base: &Signature<'_>, child: &Signature<'_>) -> Fit {
        let required = |signature: &Signature<'_>| {
            let required = |p: &&SignatureParameter<'_>| !p.optional && !p.variadic;
            signature.parameters.iter().filter(required).count()
        };
        if base.returns_reference && !child.returns_reference || required(child) > required(base) {
            return Fit::Differs;
        }
        let rest = child
            .parameters
            .last()
            .filter(|parameter| parameter.variadic);
        Fit::all(base.parameters.iter().enumerate().map(|(at, wanted)| {
            let Some(own) = child.parameters.get(at).or(rest) else {
                return Fit::Differs;
            };
            let same_shape = wanted.by_reference == own.by_reference
                && (!wanted.variadic || own.variadic)
                && (!wanted.optional || own.optional || own.variadic);
            match (&wanted.ty, &own.ty) {
                _ if !same_shape => Fit::Differs,
                (_, None) => Fit::Fits,
                (None, Some(own)) => (own == "mixed").into(),
                (Some(wanted), Some(own)) => self.subtype(wanted, base.class, own, child.class),
            }
        }))
    }

    /// Whether every value of type `narrow`, written in class `narrow_in`,
    /// is also one of type `wide`.
    fn subtype(&self, narrow: &str, narrow_in: u32, wide: &str, wide_in: u32) -> Fit {
        let relative = |ty: &str| {
            ty.split(['?', '|', '&', '(', ')'])
                .any(|part| matches!(part, "self" | "parent" | "static"))
        };
        if narrow == wide && (narrow_in == wide_in || !relative(narrow)) {
            return Fit::Fits;
        }
        let (narrow, wide) = (alternatives(narrow), alternatives(wide));
        Fit::all(narrow.split('|').map(|source| {
            Fit::any(wide.split('|').map(|target| {
                Fit::all(target.trim_matches(['(', ')']).split('&').map(|bound| {
                    let members = source.trim_matches(['(', ')']).split('&');
                    Fit::any(
                        members.map(|member| self.atom_fits(member, narrow_in, bound, wide_in)),
                    )
                }))
            }))
        }))
    }

    fn atom_fits(&self, source: &str, source_in: u32, target: &str, target_in: u32) -> Fit {
        if source == "never" || target == "mixed" && source != "void" {
            return Fit::Fits;
        }
        if target == "static" {
            let is_final = self.classes[source_in as usize].is(is::FINAL);
            let own = self.named_class(source, source_in) == Some(source_in);
            return (source == "static" || own && is_final).into();
        }
        let same = match target {
            "bool" => matches!(source, "bool" | "true" | "false"),
            "callable" => matches!(source, "callable" | "Closure"),
            _ => false,
        };
        if same {
            return Fit::Fits;
        }
        if !is_class_name(source) || !is_class_name(target) && target != "object" {
            return source.eq_ignore_ascii_case(target).into();
        }
        match (
            self.named_class(source, source_in),
            self.named_class(target, target_in),
        ) {
            (Some(_), _) if target == "object" => Fit::Fits,
            (Some(source), Some(target)) => self.is_subclass(source, target).into(),
            _ if source.eq_ignore_ascii_case(target) => Fit::Fits,
            _ => Fit::Unknown,
        }
    }

    /// The class a type names, with `self`, `static` and `parent` as they
    /// are meant inside `class`.
    fn named_class(&self, name: &str, class: u32) -> Option<u32> {
        match name {
            "self" | "static" => Some(class),
            "parent" => Some(self.classes[class as usize].parent),
            _ => {
                let lower = name.to_ascii_lowercase();
                let word = self.heap.strings.find_interned(lower.as_bytes())?;
                self.class_names.get(&word).copied()
            }
        }
    }

    fn signature(&self, method: Method) -> Option<Signature<'_>> {
        let name = self.text(method.name);
        let class = method.declaring;
        let Callee::User(function) = method.callee else {
            let host = self.program.host.signature(self.class_name(class), &name)?;
            let (returns, tentative) = match host.returns? {
                MethodReturn::Required(ty) => (ty, false),
                MethodReturn::Tentative(ty) => (ty, true),
            };
            return Some(Signature {
                class,
                name,
                parameters: host.parameters.iter().map(host_parameter).collect(),
                returns: Some(returns),
                tentative,
                returns_reference: false,
            });
        };
        let source = self.program.functions[function as usize].source;
        let parameter = |parameter: &'_ Parameter| SignatureParameter {
            name: self.program.name(parameter.name),
            ty: parameter.ty.map(|ty| self.type_text(ty).into()),
            by_reference: parameter.by_reference,
            variadic: parameter.variadic,
            optional: parameter.has_default,
            default: None,
        };
        let mut parameters: Vec<_> = source.parameters.iter().map(parameter).collect();
        for (parameter, source) in parameters.iter_mut().zip(&source.parameters) {
            parameter.default = source.default_display.as_deref().map(Cow::Borrowed);
        }
        Some(Signature {
            class,
            name,
            parameters,
            returns: source.return_type.map(|ty| self.type_text(ty)),
            tentative: false,
            returns_reference: source.returns_reference,
        })
    }

    fn type_text(&self, ty: TypeId) -> &str {
        &self.program.unit.types[ty.index()].display
    }

    /// `Square::area(?int $scale = null): float`
    fn display(&self, signature: &Signature<'_>) -> String {
        let parameters: Vec<String> = signature
            .parameters
            .iter()
            .map(|parameter| {
                let ty = parameter.ty.as_ref().map_or_else(String::new, |ty| {
                    self.display_type(ty, signature.class) + " "
                });
                let default = parameter.default.as_ref();
                format!(
                    "{ty}{}{}${}{}",
                    if parameter.by_reference { "&" } else { "" },
                    if parameter.variadic { "..." } else { "" },
                    parameter.name,
                    default.map_or_else(String::new, |value| format!(" = {value}")),
                )
            })
            .collect();
        format!(
            "{}{}::{}({}){}",
            if signature.returns_reference {
                "& "
            } else {
                ""
            },
            phera_value::class_display_name(self.class_name(signature.class)),
            signature.name,
            parameters.join(", "),
            signature.returns.map_or_else(String::new, |ty| {
                format!(": {}", self.display_type(ty, signature.class))
            }),
        )
    }

    /// A type as PHP's messages write it: with the class `self` means.
    fn display_type(&self, ty: &str, class: u32) -> String {
        let separators = ['|', '&', '?', '(', ')'];
        let mut text = String::new();
        for segment in ty.split_inclusive(separators) {
            let name = segment.trim_end_matches(separators);
            match name {
                "self" | "parent" => {
                    let class = self.named_class(name, class);
                    text.push_str(class.map_or(name, |class| self.class_name(class)));
                }
                _ => text.push_str(name),
            }
            text.push_str(&segment[name.len()..]);
        }
        match ty.split(['?', '|']).any(|member| member == "iterable") {
            true => crate::types::expanded_iterable_display(&text),
            false => text,
        }
    }

    /// The line of the method's `function` keyword.
    fn declaration_line(&self, method: Method) -> u32 {
        match method.callee {
            Callee::User(function) => {
                self.program.functions[function as usize]
                    .source
                    .definition_line
            }
            _ => 0,
        }
    }

    /// Whether a method carries `#[\ReturnTypeWillChange]`.
    fn accepts_return_type_change(&self, method: Method) -> bool {
        self.has_attribute(method, "ReturnTypeWillChange")
    }

    fn has_attribute(&self, method: Method, name: &str) -> bool {
        // Function 0 is the file itself, which has no entry of its own.
        let Callee::User(function) = method.callee else {
            return false;
        };
        let metadata = &self.program.unit.function_metadata;
        metadata.get(function as usize - 1).is_some_and(|metadata| {
            let attributes = &metadata.declaration.attributes;
            crate::attribute_diagnostics::attribute(attributes, name).is_some()
        })
    }

    /// `#[\Override]` promises that there is something to override.
    pub(super) fn check_override_attribute(&mut self, own: Method, overrides: bool) -> Res {
        if overrides
            || !self.program.unit.has_link_attributes
            || !self.has_attribute(own, "Override")
        {
            return Ok(());
        }
        let message = format!(
            "{}::{}() has #[\\Override] attribute, but no matching parent method exists",
            self.class_name(own.declaring),
            self.text(own.name),
        );
        self.fatal(message, self.declaration_line(own))
    }

    /// Checks a property against the one of the same name that the parent
    /// lets this class see.
    pub(super) fn check_property_override(
        &mut self,
        inherited: &Property,
        own: &Property,
        is_static: (bool, bool),
        line: u32,
    ) -> Res {
        let parent = self.class_name(inherited.declaring).to_owned();
        let child = self.class_name(own.declaring).to_owned();
        let name = self.text(own.name);
        if inherited.is_final {
            let message = format!("Cannot override final property {parent}::${name}");
            return self.fatal(message, line);
        }
        if is_static.0 != is_static.1 {
            let (before, after) = match is_static.0 {
                true => ("static", "non static"),
                false => ("non static", "static"),
            };
            let message =
                format!("Cannot redeclare {before} {parent}::${name} as {after} {child}::${name}");
            return self.fatal(message, line);
        }
        if inherited.readonly != own.readonly {
            let (before, after) = match inherited.readonly {
                true => ("readonly", "non-readonly"),
                false => ("non-readonly", "readonly"),
            };
            let message = format!(
                "Cannot redeclare {before} property {parent}::${name} as {after} {child}::${name}"
            );
            return self.fatal(message, line);
        }
        if narrows(inherited.visibility, own.visibility) {
            let (access, or_weaker) = required_access(inherited.visibility);
            let message = format!(
                "Access level to {child}::${name} must be {access} (as in class {parent}){or_weaker}"
            );
            return self.fatal(message, line);
        }
        if narrows(inherited.set_visibility, own.set_visibility) {
            return self.unsupported("a property with a narrower set visibility than its parent's");
        }
        let fit = match (inherited.ty, own.ty) {
            (None, None) => return Ok(()),
            (Some(base), Some(own_type)) => {
                let (base, text) = (self.type_text(base), self.type_text(own_type));
                Fit::all(
                    [
                        self.subtype(text, own.declaring, base, inherited.declaring),
                        self.subtype(base, inherited.declaring, text, own.declaring),
                    ]
                    .into_iter(),
                )
            }
            _ => Fit::Differs,
        };
        match (fit, inherited.ty) {
            (Fit::Fits, _) => Ok(()),
            (Fit::Unknown, _) => {
                self.unsupported("a property type with a class that is not declared yet")
            }
            (Fit::Differs, Some(ty)) => {
                let ty = self.display_type(self.type_text(ty), inherited.declaring);
                let message =
                    format!("Type of {child}::${name} must be {ty} (as in class {parent})");
                self.fatal(message, line)
            }
            (Fit::Differs, None) => {
                let message = format!(
                    "Type of {child}::${name} must be omitted to match the parent definition in class {parent}"
                );
                self.fatal(message, line)
            }
        }
    }
}

/// The parts of a type of which a value has to fit one.
fn alternatives(ty: &str) -> Cow<'_, str> {
    if ty.split(['?', '|']).any(|member| member == "iterable") {
        crate::types::expanded_iterable_display(ty).into()
    } else if let Some(non_null) = ty.strip_prefix('?') {
        format!("null|{non_null}").into()
    } else {
        ty.into()
    }
}

/// Whether a part of a type names a class, `self` and the like included.
fn is_class_name(name: &str) -> bool {
    !matches!(
        name,
        "" | "null"
            | "true"
            | "false"
            | "bool"
            | "int"
            | "float"
            | "string"
            | "array"
            | "object"
            | "mixed"
            | "iterable"
            | "callable"
            | "void"
            | "never"
    )
}

fn host_parameter(parameter: &'static Param) -> SignatureParameter<'static> {
    let name = parameter.ty.name();
    let ty = if !parameter.nullable || name == "mixed" {
        name.into()
    } else if name.contains('|') {
        format!("{name}|null").into()
    } else {
        format!("?{name}").into()
    };
    SignatureParameter {
        name: parameter.name,
        ty: Some(ty),
        by_reference: parameter.by_ref,
        variadic: parameter.variadic,
        optional: parameter.optional,
        default: parameter
            .default_name
            .map(Cow::Borrowed)
            .or_else(|| parameter.default.map(|value| literal_text(value).into())),
    }
}

fn literal_text(value: ConstantValue) -> String {
    match value {
        ConstantValue::Null => "null".into(),
        ConstantValue::Bool(value) => value.to_string(),
        ConstantValue::Int(value) => value.to_string(),
        ConstantValue::Float(value) => phera_value::float_repr(value),
        ConstantValue::String(value) => format!("{value:?}"),
        ConstantValue::EmptyArray => "[]".into(),
    }
}
