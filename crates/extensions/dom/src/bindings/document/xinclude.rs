//! Expand local XML and text resources in the existing DOM arena.

use phera_extension_api::value::Shared;
use std::path::{Path, PathBuf};

use phera_extension_api::{Context, LocalFuture, NativeResult, Object, Value, args};
use url::Url;

use super::super::{libxml, this_node};
use super::io::xml_options;
use crate::document::ParseError;
use crate::schema::{attr, loader};
use crate::tree::{Arena, Kind, Name, Node, NodeId};
use crate::xml::{self, names::XML};

const FUNCTION: &str = "DOMDocument::xinclude";
const XI: &str = "http://www.w3.org/2001/XInclude";

fn is_xi(node: &Node, local: &str) -> bool {
    node.kind == Kind::Element
        && node.name.namespace.as_deref() == Some(XI)
        && node.name.local == local
}

struct Include {
    id: NodeId,
    href: String,
    parse: String,
    directory: PathBuf,
    depth: usize,
}

// Visit fallback children only if the corresponding resource failed.
fn collect(arena: &Arena, root: NodeId, directory: &Path, depth: usize, work: &mut Vec<Include>) {
    let mut pending = vec![root];
    while let Some(id) = pending.pop() {
        if is_xi(&arena[id], "include") {
            work.push(Include {
                id,
                href: attr(arena, id, "href").unwrap_or_default().into(),
                parse: attr(arena, id, "parse").unwrap_or("xml").into(),
                directory: directory.to_owned(),
                depth,
            });
        } else {
            pending.extend(
                arena
                    .children(id)
                    .filter(|&child| arena[child].kind == Kind::Element),
            );
        }
    }
}

pub(super) fn run(
    context: &mut dyn Context,
    this: Option<Shared<Object>>,
    arguments: Vec<Value>,
) -> LocalFuture<'_, NativeResult> {
    Box::pin(async move {
        let target = this_node(this.as_ref())?;
        let flags = args::int(&arguments, 0).unwrap_or_default();
        let mut work = Vec::new();
        let mut ancestors = Vec::new();
        let mut directory = std::env::current_dir().unwrap_or_default();
        {
            let state = target.shared.borrow();
            let document = &state.document;
            let arena = &document.arena;
            let Some(root) = arena
                .children(Arena::DOCUMENT)
                .find(|&id| arena[id].kind == Kind::Element)
            else {
                return Ok(Value::Int(-1));
            };
            if let Some(uri) = &document.settings.uri
                && let Some(path) = loader::local_path(&directory, uri)
            {
                directory = path;
                if !uri.ends_with('/') {
                    ancestors.push(directory.clone());
                    directory.pop();
                }
            }
            collect(arena, root, &directory, ancestors.len(), &mut work);
        }
        if work.is_empty() {
            return Ok(Value::Bool(false));
        }
        let count = work.len();
        let mut failed = false;
        let mut remaining = 8 * 1024 * 1024;
        while let Some(item) = work.pop() {
            ancestors.truncate(item.depth);
            let path = loader::reference_path(&item.directory, &item.href);
            let name = path
                .as_ref()
                .map_or_else(|| item.href.clone(), |p| p.display().to_string());
            let mut error = None;
            let mut text = None;
            let mut xml = None;
            if !matches!(item.parse.as_str(), "xml" | "text") {
                error = Some((1601, format!("invalid value {} for 'parse'", item.parse)));
            } else if item.depth >= 40
                || (item.parse == "xml"
                    && path.as_ref().is_some_and(|path| ancestors.contains(path)))
            {
                error = Some((1600, format!("detected a recursion in {name}")));
            } else if let Some(path) = &path {
                match loader::read(path, remaining).await {
                    Ok(bytes) if bytes.len() <= remaining => {
                        remaining -= bytes.len();
                        if item.parse == "text" {
                            text = String::from_utf8(bytes).ok();
                        } else {
                            let parsed =
                                xml::parse(&bytes, xml_options(flags, &Default::default()));
                            libxml::publish(context, FUNCTION, &name, parsed.diagnostics, flags);
                            xml = parsed.document;
                        }
                    }
                    _ => libxml::file_failure(context, FUNCTION, &name),
                }
            }
            let mut state = target.shared.borrow_mut();
            let arena = &mut state.document.arena;
            let Some(parent) = arena[item.id].parent() else {
                continue;
            };
            if let Some(value) = text {
                let child = arena.allocate(Node::new(Kind::Text, Name::new("#text"), value));
                arena
                    .insert(parent, child, Some(item.id))
                    .expect("fresh text");
            } else if let (Some(document), Some(path)) = (xml, path) {
                ancestors.push(path.clone());
                let dir = path.parent().unwrap_or(&item.directory);
                for id in document.arena.children(Arena::DOCUMENT) {
                    if document.arena[id].kind == Kind::Doctype {
                        continue;
                    }
                    let child = arena.import(&document.arena, id, true);
                    if arena[child].kind == Kind::Element {
                        fix_base(arena, child, &item, &path);
                        collect(arena, child, dir, item.depth + 1, &mut work);
                    }
                    arena
                        .insert(parent, child, Some(item.id))
                        .expect("fresh import");
                }
            } else if error.is_none()
                && let Some(fallback) = arena
                    .children(item.id)
                    .find(|&id| is_xi(&arena[id], "fallback"))
            {
                collect(arena, fallback, &item.directory, item.depth, &mut work);
                while let Some(child) = arena[fallback].first_child() {
                    arena
                        .insert(parent, child, Some(item.id))
                        .expect("move fallback child");
                }
            } else {
                let (code, message) = error.unwrap_or_else(|| {
                    (
                        1604,
                        format!("could not load {name}, and no fallback was found"),
                    )
                });
                let line = arena[item.id].line;
                drop(state);
                libxml::publish_schema(
                    context,
                    FUNCTION,
                    "",
                    vec![ParseError {
                        code,
                        message: format!("{message}\n"),
                        line,
                        column: 0,
                        level: 2,
                        file: String::new(),
                    }],
                );
                failed = true;
                continue;
            }
            arena.detach(item.id);
        }
        Ok(Value::Int(if failed { -1 } else { count as i64 }))
    })
}

fn fix_base(arena: &mut Arena, child: NodeId, item: &Include, path: &Path) {
    if arena[child]
        .attributes()
        .iter()
        .any(|&id| arena[id].name.qualified() == "xml:base")
    {
        return;
    }
    let base = if item.href.starts_with("file:") {
        item.href.clone()
    } else if path.parent() == Some(&item.directory) {
        return;
    } else if let (Ok(from), Ok(to)) = (
        Url::from_directory_path(&item.directory),
        Url::from_file_path(path),
    ) {
        from.make_relative(&to).unwrap_or(item.href.clone())
    } else {
        return;
    };
    let name = Name {
        local: "base".into(),
        prefix: Some("xml".into()),
        namespace: Some(XML.into()),
    };
    let attribute = arena.attribute(Node::new(Kind::Attribute, name, base), true);
    arena
        .set_attribute(child, attribute, None)
        .expect("element");
}
