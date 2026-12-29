//! Resolve DOM virtual properties against the live node tree.
//!
//! ```php
//! $text->nodeValue = 'updated';
//! echo $document->documentElement->textContent;
//! ```

pub(super) mod view;
mod write;

use phera_extension_api::{
    Context, MethodEnv, NativeError, NativePropertyAccess, NativePropertyRead, NativeResult,
    Object, PhpArray, Value,
};

use crate::tree::{Arena, Kind, NodeId};

use super::{DomState, Location, attributes, collection, location, text_value};

pub(super) const ACCESS: NativePropertyAccess = NativePropertyAccess {
    read,
    mutate: write::mutate,
    string_property: Some(write::string_property),
    is_element: None,
};

fn read(
    context: &mut dyn Context,
    object: &Object,
    name: &str,
    mode: NativePropertyRead,
) -> Result<Option<Value>, NativeError> {
    let location = match location(object) {
        Ok(location) => location,
        Err(_)
            if !known(uninitialized_kind(object), name)
                || matches!(
                    mode,
                    NativePropertyRead::Isset
                        | NativePropertyRead::Quiet
                        | NativePropertyRead::Exists
                ) =>
        {
            return Ok(None);
        }
        Err(error) => return Err(error),
    };
    let kind = location.shared.borrow().document.arena[location.id].kind;
    if !known(kind, name) {
        return Ok(None);
    }
    if matches!(mode, NativePropertyRead::Exists) {
        return Ok(Some(Value::Null));
    }
    if kind == Kind::Entity && matches!(name, "actualEncoding" | "encoding" | "version") {
        context.deprecated(format!("Property DOMEntity::${name} is deprecated"));
        return Ok(Some(Value::Null));
    }
    if kind == Kind::Document && name == "config" {
        context.deprecated("Property DOMDocument::$config is deprecated".into());
    }
    value(context, &location, name).map(Some)
}

fn uninitialized_kind(object: &Object) -> Kind {
    [
        ("DOMDocument", Kind::Document),
        ("DOMElement", Kind::Element),
        ("DOMAttr", Kind::Attribute),
        ("DOMCharacterData", Kind::Text),
        ("DOMProcessingInstruction", Kind::ProcessingInstruction),
        ("DOMDocumentType", Kind::Doctype),
        ("DOMDocumentFragment", Kind::Fragment),
        ("DOMEntity", Kind::Entity),
        ("DOMNotation", Kind::Notation),
    ]
    .into_iter()
    .find_map(|(class, kind)| object.class.is_instance_of(class).then_some(kind))
    .unwrap_or(Kind::EntityReference)
}

pub(super) fn known(kind: Kind, name: &str) -> bool {
    match name {
        "nodeName" | "nodeValue" | "nodeType" | "parentNode" | "parentElement" | "childNodes"
        | "firstChild" | "lastChild" | "previousSibling" | "nextSibling" | "attributes"
        | "isConnected" | "ownerDocument" | "namespaceURI" | "prefix" | "localName" | "baseURI"
        | "textContent" => true,
        "doctype"
        | "implementation"
        | "documentElement"
        | "actualEncoding"
        | "encoding"
        | "xmlEncoding"
        | "standalone"
        | "xmlStandalone"
        | "version"
        | "xmlVersion"
        | "strictErrorChecking"
        | "documentURI"
        | "config"
        | "formatOutput"
        | "validateOnParse"
        | "resolveExternals"
        | "preserveWhiteSpace"
        | "recover"
        | "substituteEntities" => {
            kind == Kind::Document
                || (kind == Kind::Entity
                    && matches!(name, "actualEncoding" | "encoding" | "version"))
        }
        "firstElementChild" | "lastElementChild" | "childElementCount" => {
            matches!(kind, Kind::Document | Kind::Element | Kind::Fragment)
        }
        "previousElementSibling" | "nextElementSibling" => {
            matches!(
                kind,
                Kind::Element | Kind::Text | Kind::Cdata | Kind::Comment
            )
        }
        "tagName" | "className" | "id" => kind == Kind::Element,
        "name" => matches!(kind, Kind::Attribute | Kind::Doctype),
        "value" | "specified" | "ownerElement" => kind == Kind::Attribute,
        "schemaTypeInfo" => matches!(kind, Kind::Attribute | Kind::Element),
        "data" => matches!(
            kind,
            Kind::Text | Kind::Cdata | Kind::Comment | Kind::ProcessingInstruction
        ),
        "length" => matches!(kind, Kind::Text | Kind::Cdata | Kind::Comment),
        "wholeText" => matches!(kind, Kind::Text | Kind::Cdata),
        "target" => kind == Kind::ProcessingInstruction,
        "publicId" | "systemId" => matches!(kind, Kind::Doctype | Kind::Entity | Kind::Notation),
        "notationName" => kind == Kind::Entity,
        "internalSubset" | "entities" | "notations" => kind == Kind::Doctype,
        _ => false,
    }
}

fn value(context: &mut dyn Context, location: &Location, property: &str) -> NativeResult {
    match property {
        "childNodes" => return collection::children(context, location.clone()),
        "attributes"
            if location.shared.borrow().document.arena[location.id].kind == Kind::Element =>
        {
            return collection::attributes(context, location.clone());
        }
        "implementation" => return context.create_object("DOMImplementation", PhpArray::new()),
        "entities" => return collection::declarations(context, location.clone(), Kind::Entity),
        "notations" => return collection::declarations(context, location.clone(), Kind::Notation),
        _ => {}
    }
    let state = location.shared.borrow();
    if let Some(element) = related(&state, location.id, property) {
        drop(state);
        return location.wrap_optional(context, element);
    }
    Ok(own_value(&state, location.id, property))
}

/// `$node->nodeName`: a property that needs nothing but the node, for a
/// linked node (`$node->parentNode`) that already has its PHP object.
pub(super) fn read_direct(object: &Object, name: &str) -> Option<Value> {
    super::peek(object, |state, id| read_plain(state, id, name))
}

/// `$node->firstChild`: a linked node that has no PHP object yet, or a list
/// of nodes, each of which is new.
pub(super) fn make(env: &mut dyn MethodEnv, object: &Object, name: &str) -> Option<Value> {
    let node = super::peek_location(object)?;
    let kind = super::kind(&node);
    match name {
        "childNodes" => return collection::quiet_children(env, node),
        "attributes" if kind == Kind::Element => {
            return collection::quiet_attributes(env, node);
        }
        _ if !known(kind, name) => return None,
        _ => {}
    }
    let linked = related(&node.shared.borrow(), node.id, name)??;
    node.at(linked).quiet_wrap(env)
}

pub(super) fn read_plain(state: &DomState, id: NodeId, name: &str) -> Option<Value> {
    let kind = state.document.arena[id].kind;
    // These make an object or report something.
    let general = match name {
        "childNodes" | "implementation" | "entities" | "notations" | "config" => true,
        "attributes" => kind == Kind::Element,
        "actualEncoding" | "encoding" | "version" => kind == Kind::Entity,
        _ => false,
    };
    if general || !known(kind, name) {
        return None;
    }
    match related(state, id, name) {
        Some(Some(node)) => state.wrappers.get(node).map(Value::Object),
        Some(None) => Some(Value::Null),
        None => Some(own_value(state, id, name)),
    }
}

/// A property that is not another node.
fn own_value(state: &DomState, id: NodeId, property: &str) -> Value {
    let arena = &state.document.arena;
    let settings = &state.document.settings;
    let node = &arena[id];
    match property {
        "nodeName" | "tagName" => match node.name.prefix {
            Some(_) => Value::from(node.name.qualified()),
            None => Value::from(node.name.local.as_str()),
        },
        "name" | "target" => Value::from(node.name.local.as_str()),
        "prefix" => Value::from(node.name.prefix.as_deref().unwrap_or_default()),
        "namespaceURI" => string(&node.name.namespace),
        "localName" if matches!(node.kind, Kind::Element | Kind::Attribute) => {
            Value::from(node.name.local.as_str())
        }
        "nodeType" => Value::Int(match node.kind {
            Kind::Element => 1,
            Kind::Attribute => 2,
            Kind::Namespace => 18,
            Kind::Text => 3,
            Kind::Cdata => 4,
            Kind::EntityReference => 5,
            Kind::Entity => 17,
            Kind::Notation => 12,
            Kind::ProcessingInstruction => 7,
            Kind::Comment => 8,
            Kind::Document if settings.html => 13,
            Kind::Document => 9,
            Kind::Doctype => 10,
            Kind::Fragment => 11,
        }),
        "nodeValue"
            if matches!(
                node.kind,
                Kind::Document
                    | Kind::Doctype
                    | Kind::Fragment
                    | Kind::Entity
                    | Kind::EntityReference
                    | Kind::Notation
            ) =>
        {
            Value::Null
        }
        "nodeValue" | "textContent" => text_value(arena, id),
        "data" | "value" => Value::from(node.value.as_str()),
        "length" => Value::Int(node.value.chars().count() as i64),
        "wholeText" => Value::from(whole_text(arena, id)),
        "specified" => Value::Bool(true),
        "id" | "className" => {
            let name = if property == "id" { "id" } else { "class" };
            Value::from(
                attributes::find(arena, id, None, name).map_or("", |id| arena[id].value.as_str()),
            )
        }
        "isConnected" => Value::Bool(
            node.kind == Kind::Document
                || arena.ancestors(id).any(|parent| parent == Arena::DOCUMENT),
        ),
        "baseURI" | "documentURI" => string(&settings.uri),
        "encoding" | "xmlEncoding" | "actualEncoding" => string(&settings.encoding),
        "version" | "xmlVersion" => string(&settings.version),
        "standalone" | "xmlStandalone" => Value::Bool(settings.standalone.unwrap_or_default()),
        "strictErrorChecking" => Value::Bool(settings.strict),
        "formatOutput" => Value::Bool(settings.format),
        "validateOnParse" => Value::Bool(settings.validate_on_parse),
        "resolveExternals" => Value::Bool(settings.resolve_externals),
        "preserveWhiteSpace" => Value::Bool(settings.preserve_whitespace),
        "recover" => Value::Bool(settings.recover),
        "substituteEntities" => Value::Bool(settings.substitute_entities),
        "childElementCount" => Value::Int(elements(arena, id).count() as i64),
        "publicId" | "systemId" | "notationName" if node.dtd_entry.is_some() => {
            let entry = node.dtd_entry.as_deref();
            let field = entry.and_then(|entry| match property {
                "publicId" => entry.public_id.as_deref(),
                "systemId" => entry.system_id.as_deref(),
                _ => entry.notation.as_deref(),
            });
            match field {
                Some(value) => Value::from(value),
                None if node.kind == Kind::Notation => Value::from(""),
                None => Value::Null,
            }
        }
        "publicId" => Value::from(
            node.doctype
                .as_ref()
                .map_or("", |doctype| &doctype.public_id),
        ),
        "systemId" => Value::from(
            node.doctype
                .as_ref()
                .map_or("", |doctype| &doctype.system_id),
        ),
        "internalSubset" => node
            .doctype
            .as_ref()
            .map_or(Value::Null, |doctype| string(&doctype.internal_subset)),
        _ => Value::Null,
    }
}

fn related(state: &DomState, id: NodeId, property: &str) -> Option<Option<NodeId>> {
    let arena = &state.document.arena;
    let node = &arena[id];
    Some(match property {
        "parentNode" if node.kind == Kind::Notation => None,
        "parentNode" => node.parent(),
        "ownerElement" | "parentElement" => {
            node.parent().filter(|&id| arena[id].kind == Kind::Element)
        }
        "ownerDocument" => (!matches!(node.kind, Kind::Document | Kind::Notation) && state.owned)
            .then_some(Arena::DOCUMENT),
        "firstChild" | "lastChild" if node.kind == Kind::EntityReference => {
            arena.reference_declaration(id)
        }
        "firstChild" => node.first_child(),
        "lastChild" => node.last_child(),
        "firstElementChild" | "documentElement" => elements(arena, id).next(),
        "lastElementChild" => elements(arena, id).last(),
        "previousSibling" => node.previous_sibling(),
        "nextSibling" => node.next_sibling(),
        "previousElementSibling" => {
            std::iter::successors(node.previous_sibling(), |&id| arena[id].previous_sibling())
                .find(|&id| arena[id].kind == Kind::Element)
        }
        "nextElementSibling" => {
            std::iter::successors(node.next_sibling(), |&id| arena[id].next_sibling())
                .find(|&id| arena[id].kind == Kind::Element)
        }
        "doctype" => arena
            .children(id)
            .find(|&id| arena[id].kind == Kind::Doctype),
        _ => return None,
    })
}

fn elements(arena: &Arena, node: NodeId) -> impl Iterator<Item = NodeId> + '_ {
    arena
        .children(node)
        .filter(|&id| arena[id].kind == Kind::Element)
}

fn whole_text(arena: &Arena, node: NodeId) -> String {
    let is_text = |id: NodeId| matches!(arena[id].kind, Kind::Text | Kind::Cdata);
    let first = std::iter::successors(Some(node), |&id| arena[id].previous_sibling())
        .take_while(|&id| is_text(id))
        .last();
    let mut text = String::new();
    for id in
        std::iter::successors(first, |&id| arena[id].next_sibling()).take_while(|&id| is_text(id))
    {
        text.push_str(&arena[id].value);
    }
    text
}

fn string(value: &Option<String>) -> Value {
    value
        .as_ref()
        .map_or(Value::Null, |value| Value::from(value.as_str()))
}
