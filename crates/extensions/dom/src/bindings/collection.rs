//! Node lists and named attribute maps are views of the current tree.
//!
//! ```php
//! $children = $root->childNodes;
//! $root->appendChild($document->createElement('new'));
//! echo $children->length;
//! ```

mod cursor;
mod dimensions;
mod registration;

pub(super) use registration::register;

use std::rc::Rc;

use phera_extension_api::{
    ArrayKey, Context, MethodEnv, NativeError, NativePropertyMutation, NativePropertyRead,
    NativeResult, Object, PhpArray, PropertyPurpose, Value, args,
};

use crate::tree::{Arena, Kind, NodeId};
use crate::xml::names::XMLNS;

use super::{Location, NodeHandle, This, location, native, receiver};

#[derive(Clone)]
enum Selection {
    Children,
    Elements,
    Attributes,
    Declarations(Kind),
    Snapshot(Rc<[NodeId]>),
    Located(Rc<[Location]>),
    Tags {
        namespace: Option<Option<String>>,
        name: String,
    },
}

#[derive(Clone)]
struct Collection {
    root: Location,
    document_handle: Option<NodeHandle>,
    selection: Selection,
    modern: bool,
    _pins: Vec<Rc<()>>,
}

impl Collection {
    fn root(&self) -> Location {
        self.document_handle
            .as_ref()
            .map_or_else(|| self.root.clone(), NodeHandle::current)
    }

    fn ids(&self, arena: &Arena) -> Vec<NodeId> {
        self.select(arena, Members)
    }

    /// Hands the selected nodes to `reader`, in order, without a list of them.
    fn select<R: Reader>(&self, arena: &Arena, reader: R) -> R::Output {
        let id = self.root.id;
        match &self.selection {
            Selection::Snapshot(nodes) => reader.read(nodes.iter().copied()),
            Selection::Located(nodes) => reader.read((0..nodes.len()).map(NodeId::from_index)),
            Selection::Children if arena[id].kind == Kind::EntityReference => reader.read(
                std::iter::successors(arena.reference_declaration(id), |&id| {
                    arena[id]
                        .next_sibling()
                        .filter(|&id| arena[id].kind == Kind::Entity)
                }),
            ),
            Selection::Children => reader.read(
                arena
                    .children(id)
                    .filter(|&id| arena[id].kind != Kind::Notation),
            ),
            Selection::Elements => reader.read(
                arena
                    .children(id)
                    .filter(|&id| arena[id].kind == Kind::Element),
            ),
            Selection::Declarations(kind) => {
                reader.read(arena.children(id).filter(|&id| arena[id].kind == *kind))
            }
            Selection::Attributes => {
                reader.read(arena[id].attributes().iter().copied().filter(|&id| {
                    self.modern || arena[id].name.namespace.as_deref() != Some(XMLNS)
                }))
            }
            Selection::Tags { namespace, name } => {
                reader.read(arena.content_descendants(id).filter(|&id| {
                    let node = &arena[id];
                    node.kind == Kind::Element
                        && match namespace {
                            None => name == "*" || node.name.local == *name,
                            Some(namespace) => {
                                (name == "*" || node.name.local == *name)
                                    && (namespace.as_deref() == Some("*")
                                        || node.name.namespace == *namespace)
                            }
                        }
                }))
            }
        }
    }

    fn wrap_node(&self, context: &mut dyn Context, id: Option<NodeId>) -> NativeResult {
        match self.member(id) {
            Some(node) => node.wrap(context),
            None => Ok(Value::Null),
        }
    }

    fn member(&self, id: Option<NodeId>) -> Option<Member> {
        if let Selection::Located(nodes) = &self.selection {
            return Some(Member {
                node: nodes.get(id?.index())?.clone(),
                or_declaration: true,
            });
        }
        let node = self.root().at(id?);
        let or_declaration = matches!(self.selection, Selection::Snapshot(_))
            && !node.shared.borrow().document.settings.modern;
        Some(Member {
            node,
            or_declaration,
        })
    }

    fn len(&self) -> usize {
        self.select(&self.root().shared.borrow().document.arena, Length)
    }

    fn at(&self, index: i64) -> Option<Member> {
        let index = usize::try_from(index).ok()?;
        self.member(self.select(&self.root().shared.borrow().document.arena, Nth(index)))
    }
}

/// What to do with the nodes of a selection, each kind of which is an
/// iterator of another type.
trait Reader {
    type Output;
    fn read(self, nodes: impl Iterator<Item = NodeId>) -> Self::Output;
}

struct Members;
impl Reader for Members {
    type Output = Vec<NodeId>;
    fn read(self, nodes: impl Iterator<Item = NodeId>) -> Vec<NodeId> {
        nodes.collect()
    }
}

struct Length;
impl Reader for Length {
    type Output = usize;
    fn read(self, nodes: impl Iterator<Item = NodeId>) -> usize {
        nodes.count()
    }
}

struct Nth(usize);
impl Reader for Nth {
    type Output = Option<NodeId>;
    fn read(self, mut nodes: impl Iterator<Item = NodeId>) -> Option<NodeId> {
        nodes.nth(self.0)
    }
}

/// A node of a collection, which may be a namespace declaration that legacy
/// DOM shows as a `DOMNameSpaceNode`.
struct Member {
    node: Location,
    or_declaration: bool,
}

impl Member {
    fn wrap(self, context: &mut dyn Context) -> NativeResult {
        if self.or_declaration {
            super::namespace::wrap(context, self.node)
        } else {
            self.node.wrap(context)
        }
    }

    fn quiet_wrap(self, env: &mut dyn MethodEnv) -> Option<Value> {
        if self.or_declaration && super::namespace::is_declaration(&self.node) {
            return None;
        }
        self.node.quiet_wrap(env)
    }
}

pub(super) fn snapshot(
    context: &mut dyn Context,
    root: Location,
    nodes: Vec<NodeId>,
) -> NativeResult {
    wrap(
        context,
        root,
        Selection::Snapshot(nodes.into()),
        "DOMNodeList",
    )
}

pub(super) fn located(
    context: &mut dyn Context,
    root: Location,
    nodes: Vec<Location>,
) -> NativeResult {
    wrap(
        context,
        root,
        Selection::Located(nodes.into()),
        "DOMNodeList",
    )
}

pub(super) fn children(context: &mut dyn Context, root: Location) -> NativeResult {
    wrap(context, root, Selection::Children, "DOMNodeList")
}

pub(super) fn elements(context: &mut dyn Context, root: Location) -> NativeResult {
    wrap(context, root, Selection::Elements, "Dom\\HTMLCollection")
}

pub(super) fn attributes(context: &mut dyn Context, root: Location) -> NativeResult {
    wrap(context, root, Selection::Attributes, "DOMNamedNodeMap")
}

pub(super) fn declarations(context: &mut dyn Context, root: Location, kind: Kind) -> NativeResult {
    wrap(
        context,
        root,
        Selection::Declarations(kind),
        "DOMNamedNodeMap",
    )
}

fn wrap(
    context: &mut dyn Context,
    root: Location,
    selection: Selection,
    class: &str,
) -> NativeResult {
    let class = selection.class(&root, class);
    let value = context.create_object(class, PhpArray::new())?;
    if let Value::Object(object) = &value {
        fill(object, root, selection);
    }
    Ok(value)
}

impl Selection {
    /// The class of the collection; `legacy` in a legacy document.
    fn class<'a>(&self, root: &Location, legacy: &'a str) -> &'a str {
        if !root.shared.borrow().document.settings.modern {
            return legacy;
        }
        match self {
            Selection::Attributes => "Dom\\NamedNodeMap",
            Selection::Declarations(_) => "Dom\\DtdNamedNodeMap",
            Selection::Tags { .. } | Selection::Elements => "Dom\\HTMLCollection",
            _ => "Dom\\NodeList",
        }
    }
}

/// Makes a new object the collection of `selection`.
fn fill(object: &Object, root: Location, selection: Selection) {
    let modern = root.shared.borrow().document.settings.modern;
    let document_handle = if root.id == Arena::DOCUMENT
        && !matches!(selection, Selection::Snapshot(_) | Selection::Located(_))
    {
        root.shared
            .borrow()
            .wrappers
            .get(root.id)
            .and_then(|object| native(&object))
    } else {
        None
    };
    let pins = {
        let mut state = root.shared.borrow_mut();
        let mut pins = vec![state.pin(root.id)];
        if let Selection::Snapshot(nodes) = &selection {
            let arena = &state.document.arena;
            let owners: std::collections::HashSet<_> = nodes
                .iter()
                .filter(|&&id| arena[id].kind == Kind::Namespace)
                .filter_map(|&id| arena[id].parent())
                .collect();
            pins.extend(owners.into_iter().map(|id| state.pin(id)));
        }
        pins
    };
    *object.native.borrow_mut() = Some(Box::new(Collection {
        root,
        document_handle,
        selection,
        modern,
        _pins: pins,
    }));
}

pub(super) fn tags(context: &mut dyn Context, this: This<'_>, arguments: &[Value]) -> NativeResult {
    let object = receiver(this)?;
    let name = path_parameter(
        object,
        "getElementsByTagName",
        arguments,
        0,
        "qualifiedName",
    )?;
    wrap(
        context,
        location(object)?,
        Selection::Tags {
            namespace: None,
            name,
        },
        "DOMNodeList",
    )
}

/// `getElementsByTagName` with a plain name.
pub(super) fn quiet_tags(
    env: &mut dyn MethodEnv,
    this: This<'_>,
    _: &str,
    arguments: &[Option<Value>],
) -> Option<Value> {
    let name = args::string(arguments, 0)?;
    let name = std::str::from_utf8(name.as_bytes())
        .ok()
        .filter(|name| !name.contains('\0'))?;
    let root = location(this?).ok()?;
    let selection = Selection::Tags {
        namespace: None,
        name: name.to_owned(),
    };
    quiet_wrap(env, root, selection, "DOMNodeList")
}

pub(super) fn quiet_children(env: &mut dyn MethodEnv, root: Location) -> Option<Value> {
    quiet_wrap(env, root, Selection::Children, "DOMNodeList")
}

pub(super) fn quiet_elements(env: &mut dyn MethodEnv, root: Location) -> Option<Value> {
    quiet_wrap(env, root, Selection::Elements, "Dom\\HTMLCollection")
}

pub(super) fn quiet_attributes(env: &mut dyn MethodEnv, root: Location) -> Option<Value> {
    quiet_wrap(env, root, Selection::Attributes, "DOMNamedNodeMap")
}

/// [`wrap`] at a call site; `None`, with nothing changed, when the class
/// needs more than an allocation.
fn quiet_wrap(
    env: &mut dyn MethodEnv,
    root: Location,
    selection: Selection,
    class: &str,
) -> Option<Value> {
    let object = env.allocate(selection.class(&root, class))?;
    fill(&object, root, selection);
    Some(Value::Object(object))
}

pub(super) fn tags_ns(
    context: &mut dyn Context,
    this: This<'_>,
    arguments: &[Value],
) -> NativeResult {
    let object = receiver(this)?;
    let namespace = path_parameter(object, "getElementsByTagNameNS", arguments, 0, "namespace")?;
    let namespace = (!namespace.is_empty()).then_some(namespace);
    let name = path_parameter(object, "getElementsByTagNameNS", arguments, 1, "localName")?;
    wrap(
        context,
        location(object)?,
        Selection::Tags {
            namespace: Some(namespace),
            name,
        },
        "DOMNodeList",
    )
}

fn path_parameter(
    object: &Object,
    method: &str,
    arguments: &[Value],
    index: usize,
    name: &str,
) -> Result<String, NativeError> {
    let bytes = args::bytes(arguments, index);
    if bytes.contains(&0) {
        let class = if object.class.is_instance_of("DOMDocument") {
            "DOMDocument"
        } else {
            "DOMElement"
        };
        return Err(NativeError::value_error(format!(
            "{class}::{method}(): Argument #{} (${name}) must not contain any null bytes",
            index + 1,
        )));
    }
    Ok(String::from_utf8_lossy(bytes).into_owned())
}

fn collection(object: &Object) -> Result<Collection, NativeError> {
    native(object).ok_or_else(uninitialized)
}

fn count(context: &mut dyn Context, this: This<'_>, _: &[Value]) -> NativeResult {
    Ok(Value::Int(count_hook(context, receiver(this)?)?))
}

fn count_hook(_: &mut dyn Context, object: &Object) -> Result<i64, NativeError> {
    length(object).ok_or_else(uninitialized)
}

fn length(object: &Object) -> Option<i64> {
    borrowed(object, |collection| collection.len() as i64)
}

fn direct_count(object: &Object, _: &[Option<Value>]) -> Option<Value> {
    length(object).map(Value::Int)
}

fn read_direct(object: &Object, name: &str) -> Option<Value> {
    (name == "length").then(|| length(object).map(Value::Int))?
}

fn borrowed<R>(object: &Object, read: impl FnOnce(&Collection) -> R) -> Option<R> {
    let native = object.native.borrow();
    Some(read(native.as_ref()?.downcast_ref::<Collection>()?))
}

fn uninitialized() -> NativeError {
    NativeError::error("DOM collection is uninitialized")
}

fn item(context: &mut dyn Context, this: This<'_>, arguments: &[Value]) -> NativeResult {
    let object = receiver(this)?;
    let index = args::int(arguments, 0).unwrap_or_default();
    if !dimensions::valid_index(index) && dimensions::is_map(object) {
        return Err(NativeError::value_error(format!(
            "DOMNamedNodeMap::item(): Argument #1 ($index) {}",
            dimensions::INDEX_BOUNDS,
        )));
    }
    item_at(context, object, index)
}

fn item_at(context: &mut dyn Context, object: &Object, index: i64) -> NativeResult {
    match borrowed(object, |collection| collection.at(index)).flatten() {
        Some(node) => node.wrap(context),
        None => Ok(Value::Null),
    }
}

/// `$list->item(0)` whose node needs no more than an allocation.
fn quiet_item(
    env: &mut dyn MethodEnv,
    this: This<'_>,
    _: &str,
    arguments: &[Option<Value>],
) -> Option<Value> {
    let Some(Some(Value::Int(index))) = arguments.first() else {
        return None;
    };
    if !dimensions::valid_index(*index) {
        return None;
    }
    match borrowed(this?, |collection| collection.at(*index))? {
        Some(node) => node.quiet_wrap(env),
        None => Some(Value::Null),
    }
}

fn named(context: &mut dyn Context, this: This<'_>, arguments: &[Value]) -> NativeResult {
    let name = String::from_utf8_lossy(args::bytes(arguments, 0));
    named_item(context, receiver(this)?, &name)
}

fn named_item(context: &mut dyn Context, object: &Object, name: &str) -> NativeResult {
    let collection = collection(object)?;
    let id = {
        let root = collection.root();
        let state = root.shared.borrow();
        let arena = &state.document.arena;
        collection.ids(arena).into_iter().find(|&id| {
            if matches!(
                collection.selection,
                Selection::Elements | Selection::Tags { .. }
            ) {
                ["id", "name"].into_iter().any(|key| {
                    super::attributes::find(arena, id, Some(None), key)
                        .is_some_and(|attribute| arena[attribute].value == name)
                })
            } else if collection.modern {
                arena[id].name.is_qualified(name)
            } else {
                arena[id].name.local == name
            }
        })
    };
    collection.wrap_node(context, id)
}

fn named_ns(context: &mut dyn Context, this: This<'_>, arguments: &[Value]) -> NativeResult {
    let collection = collection(receiver(this)?)?;
    let namespace = args::string(arguments, 0)
        .filter(|value| !value.as_bytes().is_empty())
        .map(|value| String::from_utf8_lossy(value.as_bytes()));
    let name = String::from_utf8_lossy(args::bytes(arguments, 1));
    let id = {
        let root = collection.root();
        let state = root.shared.borrow();
        let arena = &state.document.arena;
        collection.ids(arena).into_iter().find(|&id| {
            arena[id].name.namespace.as_deref() == namespace.as_deref()
                && arena[id].name.local == name
        })
    };
    collection.wrap_node(context, id)
}

fn read(
    context: &mut dyn Context,
    object: &Object,
    name: &str,
    _: NativePropertyRead,
) -> Result<Option<Value>, NativeError> {
    if name == "length" {
        Ok(Some(Value::Int(count_hook(context, object)?)))
    } else {
        Ok(None)
    }
}

fn mutate(
    _: &mut dyn Context,
    object: &Object,
    name: &str,
    _: NativePropertyMutation<'_>,
) -> Result<bool, NativeError> {
    if name == "length" {
        return Err(NativeError::error(format!(
            "Cannot modify readonly property {}::$length",
            object.class.display_name()
        )));
    }
    Ok(false)
}

fn projection(
    context: &mut dyn Context,
    object: &Object,
    purpose: PropertyPurpose,
) -> Result<PhpArray, NativeError> {
    let mut table = object.to_array();
    if purpose == PropertyPurpose::Debug {
        table.insert(
            ArrayKey::str("length"),
            Value::Int(count_hook(context, object)?),
        );
    }
    Ok(table)
}
