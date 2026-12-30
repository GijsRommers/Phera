//! Expand namespace names and attributes before invoking an element handler.
//!
//! ```php
//! xml_parse(xml_parser_create_ns(null, '|'), '<a:r xmlns:a="urn:feed"/>', true);
//! ```

use std::borrow::Cow;

use phera_extension_api::{ArrayKey, PhpArray, Value};
use quick_xml::events::BytesStart;

use super::{Events, Handler, Open, Parser, Position};
use phera_ext_dom::xml;

impl Parser {
    pub(super) fn open(
        &mut self,
        tag: &BytesStart<'_>,
        position: Position,
        events: &mut Events,
    ) -> Result<(), i64> {
        if self.elements.is_empty() {
            if self.root {
                return Err(5);
            }
            self.root = true;
        }
        if self.elements.len() >= if self.options.huge { 65_536 } else { 2_048 } {
            return Err(1);
        }
        let name = tag.name();
        let name = name.as_ref();
        let name_limit = if self.options.huge {
            10_000_000
        } else {
            50_000
        };
        if name.len() > name_limit || !xml::valid_name(name) {
            return Err(68);
        }
        let qualified = name.to_owned();
        let mut attributes = Vec::new();
        let mut namespaces = Vec::new();
        for attribute in tag.attributes() {
            let attribute = attribute.map_err(|error| match error {
                quick_xml::events::attributes::AttrError::Duplicated(..) => 42i64,
                _ => 73,
            })?;
            let name = attribute.key.as_ref().to_owned();
            let value = self
                .entities
                .attribute(&attribute.value)
                .map_err(|error| error.code)?;
            let declaration = if name == "xmlns" {
                Some("")
            } else {
                name.strip_prefix("xmlns:")
            };
            if self.namespace_separator.is_some()
                && let Some(prefix) = declaration
            {
                let previous = self.namespaces.insert(prefix.to_owned(), value.clone());
                namespaces.push((prefix.to_owned(), previous));
                if events.wants(Handler::Namespace) {
                    let prefix = if prefix.is_empty() {
                        Value::Bool(false)
                    } else {
                        self.encode(prefix)
                    };
                    events.emit(Handler::Namespace, [prefix, self.encode(&value)], position);
                }
            } else {
                attributes.push((name, value));
            }
        }
        if let Some(defaults) = self.attribute_defaults.get(&qualified) {
            for (name, value) in defaults {
                if name != "xmlns"
                    && !name.starts_with("xmlns:")
                    && !attributes.iter().any(|(explicit, _)| explicit == name)
                {
                    let value = self.entities.attribute(value).map_err(|error| error.code)?;
                    attributes.push((name.clone(), value));
                }
            }
        }
        if events.wants(Handler::Start) {
            let mut values = PhpArray::new();
            for (key, value) in attributes {
                let name = self.scoped(&key, true);
                values.insert(
                    ArrayKey::str(self.options.target.encode(&name)),
                    self.encode(&value),
                );
            }
            events.emit(
                Handler::Start,
                [
                    self.encode(&self.scoped(&qualified, false)),
                    Value::from(values),
                ],
                position,
            );
        }
        self.elements.push(Open {
            qualified,
            namespaces,
        });
        Ok(())
    }

    pub(super) fn close(&mut self, qualified: &str, events: &mut Events) -> Result<(), i64> {
        let element = self.elements.pop().ok_or(76i64)?;
        if element.qualified != qualified {
            return Err(76);
        }
        if events.wants(Handler::End) {
            // The namespace is still in scope, but the caller can have changed
            // case folding or the tag offset since the start event.
            let name = self.scoped(qualified, false);
            events.emit(Handler::End, [self.encode(&name)], self.cursor);
        }
        for (prefix, previous) in element.namespaces.into_iter().rev() {
            if let Some(previous) = previous {
                self.namespaces.insert(prefix, previous);
            } else {
                self.namespaces.remove(&prefix);
            }
        }
        Ok(())
    }

    fn scoped<'a>(&self, name: &'a str, attribute: bool) -> Cow<'a, str> {
        let mut rendered = Cow::Borrowed(name);
        if let Some(separator) = &self.namespace_separator {
            let (prefix, local) = name.split_once(':').unwrap_or(("", name));
            if !(attribute && prefix.is_empty())
                && let Some(uri) = self.namespaces.get(prefix).filter(|uri| !uri.is_empty())
            {
                rendered = Cow::Owned(format!("{uri}{separator}{local}"));
            }
        }
        if self.options.case_fold {
            rendered.to_mut().make_ascii_uppercase();
        }
        if attribute || self.options.skip_tag_start == 0 {
            rendered
        } else {
            Cow::Owned(rendered.chars().skip(self.options.skip_tag_start).collect())
        }
    }
}
