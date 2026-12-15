//! Check element and attribute values against the selected XSD types.
//!
//! ```php
//! $document->schemaValidateSource($schema); // e.g. rejects non-integer quantity
//! ```

mod attributes;
mod values;

use attributes::{invalid_attribute, metadata};
use values::xml_space;

use crate::tree::{Arena, Kind, NodeId};

use super::content::Mismatch;
use super::{Definition, QName, Rule, Schema, Validation, XSD, element_error, elements};

enum Type {
    Builtin(String),
    Declared(Rule),
}

impl Schema {
    pub(super) fn validate_element(
        &self,
        arena: &Arena,
        node: NodeId,
        element: Rule,
        state: &mut Validation<'_>,
    ) {
        if self.children(element).any(|rule| {
            matches!(
                self.node(rule).name.local.as_str(),
                "key" | "keyref" | "unique"
            )
        }) {
            state.diagnostics.push(element_error(
                arena,
                node,
                1871,
                "This schema uses unsupported identity constraints.",
            ));
            return;
        }
        let nilled = self.nilled(arena, node, element, state);
        let Some(ty) = self.type_of(element, "anyType") else {
            state.diagnostics.push(element_error(
                arena,
                node,
                1871,
                "The declared type was not found.",
            ));
            return;
        };
        if matches!(&ty, Type::Builtin(name) if name == "anyType") {
            return;
        }
        if let Type::Declared(rule) = ty
            && self.is(rule, "complexType")
        {
            self.validate_complex(arena, node, rule, nilled, state);
        } else {
            if !nilled {
                self.validate_text(arena, node, ty, state);
            }
            for &attribute in arena[node].attributes() {
                if !metadata(&arena[attribute].name) {
                    invalid_attribute(arena, node, &arena[attribute].name, state);
                }
            }
        }
    }

    fn type_of(&self, rule: Rule, default: &str) -> Option<Type> {
        if let Some(name) = self.attr(rule, "type") {
            return self.resolve_type(self.qname(rule, name));
        }
        self.children(rule)
            .find(|&child| self.is(child, "simpleType") || self.is(child, "complexType"))
            .map(Type::Declared)
            .or_else(|| Some(Type::Builtin(default.into())))
    }

    fn resolve_type(&self, name: QName) -> Option<Type> {
        if name.0 == XSD {
            Some(Type::Builtin(name.1))
        } else {
            self.named(Definition::Type, name).map(Type::Declared)
        }
    }

    fn nilled(
        &self,
        arena: &Arena,
        node: NodeId,
        element: Rule,
        state: &mut Validation<'_>,
    ) -> bool {
        let Some(attr) = arena[node]
            .attributes()
            .iter()
            .map(|&id| &arena[id])
            .find(|a| a.name.namespace.as_deref() == Some(super::XSI) && a.name.local == "nil")
        else {
            return false;
        };
        let nilled = match attr.value.trim_matches(xml_space) {
            "true" | "1" => true,
            "false" | "0" => false,
            _ => {
                let element = super::label(&arena[node].name);
                let name = super::label(&attr.name);
                state.diagnostics.push(super::issue(
                    1824,
                    arena[node].line,
                    format!(
                        "Element '{element}', attribute '{name}': '{}' is not a valid value of the atomic type 'xs:boolean'.",
                        attr.value
                    ),
                ));
                return false;
            }
        };
        if !matches!(self.attr(element, "nillable"), Some("true" | "1")) {
            state.diagnostics.push(element_error(
                arena,
                node,
                1847,
                "The element is not 'nillable'.",
            ));
            return false;
        }
        if nilled
            && arena.children(node).any(|id| {
                matches!(
                    arena[id].kind,
                    Kind::Element | Kind::Text | Kind::Cdata | Kind::EntityReference
                )
            })
        {
            state.diagnostics.push(element_error(
                arena,
                node,
                1848,
                "Neither character nor element content is allowed because the element is 'nilled'.",
            ));
        }
        nilled
    }

    // Follow extensions from the derived type to the base, then match base particles first.
    fn complex_owners(&self, mut rule: Rule) -> Option<Vec<Rule>> {
        let mut owners = Vec::new();
        for _ in 0..64 {
            let Some(content) = self
                .children(rule)
                .find(|&child| self.is(child, "complexContent"))
            else {
                owners.push(rule);
                owners.reverse();
                return Some(owners);
            };
            let extension = self
                .children(content)
                .find(|&child| self.is(child, "extension"))?;
            owners.push(extension);
            rule = self.named(
                Definition::Type,
                self.qname(extension, self.attr(extension, "base")?),
            )?;
        }
        None
    }

    fn validate_complex(
        &self,
        arena: &Arena,
        node: NodeId,
        rule: Rule,
        nilled: bool,
        state: &mut Validation<'_>,
    ) {
        if let Some(content) = self
            .children(rule)
            .find(|&child| self.is(child, "simpleContent"))
        {
            let Some(extension) = self
                .children(content)
                .find(|&child| self.is(child, "extension"))
            else {
                state.diagnostics.push(element_error(
                    arena,
                    node,
                    1871,
                    "This simple content derivation is unsupported.",
                ));
                return;
            };
            let ty = self
                .attr(extension, "base")
                .and_then(|base| self.resolve_type(self.qname(extension, base)));
            if let Some(ty) = ty {
                if !nilled {
                    self.validate_text(arena, node, ty, state);
                }
            } else {
                state.diagnostics.push(element_error(
                    arena,
                    node,
                    1871,
                    "The base type was not found.",
                ));
            }
            self.validate_attributes(arena, node, &[extension], state);
        } else {
            let Some(owners) = self.complex_owners(rule) else {
                state.diagnostics.push(element_error(
                    arena,
                    node,
                    1871,
                    "Complex content derivation is unsupported.",
                ));
                return;
            };
            self.validate_attributes(arena, node, &owners, state);
            if nilled {
                return;
            }
            if !matches!(self.attr(rule, "mixed"), Some("true" | "1"))
                && arena.children(node).any(|child| {
                    matches!(
                        arena[child].kind,
                        Kind::Text | Kind::Cdata | Kind::EntityReference
                    ) && !arena[child].value.chars().all(xml_space)
                })
            {
                state.diagnostics.push(element_error(arena, node, 1843,
                    "Character content other than whitespace is not allowed because the content type is 'element-only'."));
            }
            let rules: Vec<_> = owners
                .iter()
                .flat_map(|&owner| self.children(owner))
                .filter(|&part| self.is_particle(part))
                .collect();
            match self.match_content(arena, node, &rules, state.work) {
                Ok(children) => state.pending.extend(children),
                Err(Mismatch::Unexpected(child)) => state.diagnostics.push(element_error(
                    arena,
                    child,
                    1871,
                    "This element is not expected.",
                )),
                Err(Mismatch::Missing) => state.diagnostics.push(element_error(
                    arena,
                    node,
                    1871,
                    "Missing child element(s).",
                )),
                Err(Mismatch::Unsupported) => state.diagnostics.push(element_error(
                    arena,
                    node,
                    1871,
                    "This schema content model is unsupported.",
                )),
                Err(Mismatch::Limit) => state.diagnostics.push(element_error(
                    arena,
                    node,
                    1871,
                    "Schema validation limit exceeded.",
                )),
            }
        }
    }

    fn validate_text(&self, arena: &Arena, node: NodeId, ty: Type, state: &mut Validation<'_>) {
        if elements(arena, node).next().is_some() {
            state.diagnostics.push(element_error(
                arena,
                node,
                1828,
                "Element content is not allowed, because the type definition is simple.",
            ));
            return;
        }
        let mut text = String::new();
        for child in arena.children(node) {
            if matches!(
                arena[child].kind,
                Kind::Text | Kind::Cdata | Kind::EntityReference
            ) {
                text.push_str(&arena[child].value);
            }
        }
        let builtin = match &ty {
            Type::Builtin(name) => Some(name.clone()),
            Type::Declared(_) => None,
        };
        if !self.valid_value(ty, &text) {
            let declared = builtin.map_or_else(
                || "the declared type".to_owned(),
                |name| format!("the atomic type 'xs:{name}'"),
            );
            state.diagnostics.push(element_error(
                arena,
                node,
                1824,
                &format!("'{text}' is not a valid value of {declared}."),
            ));
        }
    }
}
