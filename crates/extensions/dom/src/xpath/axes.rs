//! Traverse XPath axes in their predicate evaluation order.
//!
//! ```php
//! $xpath->query('preceding-sibling::*[1]', $node);
//! ```

use crate::tree::{Arena, Kind, NodeId};
use crate::xml::names::XMLNS;

use super::{Axis, Error, Eval, Step, Test};

impl Eval<'_> {
    pub(super) fn axis(&self, context: NodeId, step: &Step) -> Result<Vec<NodeId>, Error> {
        let arena = self.arena;
        let mut candidates: Vec<_> = match step.axis {
            Axis::Child if matches!(arena[context].kind, Kind::Doctype | Kind::Entity) => {
                Vec::new()
            }
            Axis::Child => arena.children(context).collect(),
            Axis::Descendant => arena.content_descendants(context).collect(),
            Axis::DescendantOrSelf => std::iter::once(context)
                .chain(arena.content_descendants(context))
                .collect(),
            Axis::Parent => arena[context].parent().into_iter().collect(),
            Axis::Ancestor => arena.ancestors(context).collect(),
            Axis::AncestorOrSelf => std::iter::once(context)
                .chain(arena.ancestors(context))
                .collect(),
            Axis::FollowingSibling => following_siblings(arena, context).collect(),
            Axis::PrecedingSibling => preceding_siblings(arena, context).collect(),
            Axis::Attribute => arena[context]
                .attributes()
                .iter()
                .copied()
                .filter(|&id| arena[id].name.namespace.as_deref() != Some(XMLNS))
                .collect(),
            Axis::Namespace => arena.xpath_namespaces(context).to_vec(),
            Axis::SelfNode => vec![context],
            Axis::Following => side(arena, context, false),
            Axis::Preceding => side(arena, context, true),
        };
        let principal = match step.axis {
            Axis::Attribute => Kind::Attribute,
            Axis::Namespace => Kind::Namespace,
            _ => Kind::Element,
        };
        let qualified = match &step.test {
            Test::Named(name) => {
                let (namespace, name) = match name.split_once(':') {
                    Some((prefix, local)) => {
                        let uri = self.namespaces.get(prefix).ok_or(Error::Prefix)?;
                        (Some(uri.as_str()), local)
                    }
                    None => (None, name.as_str()),
                };
                Some((namespace, name))
            }
            _ => None,
        };
        candidates.retain(|&id| {
            let node = &arena[id];
            if node
                .parent()
                .is_some_and(|id| arena[id].kind == Kind::Entity)
            {
                return false;
            }
            match &step.test {
                Test::Node => !matches!(node.kind, Kind::Doctype | Kind::Entity | Kind::Notation),
                Test::Any => node.kind == principal,
                Test::Named(_) => qualified.is_some_and(|(namespace, local)| {
                    node.kind == principal
                        && node.name.namespace.as_deref() == namespace
                        && (local == "*" || node.name.local == local)
                }),
                Test::Text => matches!(node.kind, Kind::Text | Kind::Cdata),
                Test::Comment => node.kind == Kind::Comment,
                Test::ProcessingInstruction(target) => {
                    node.kind == Kind::ProcessingInstruction
                        && target
                            .as_ref()
                            .is_none_or(|target| *target == node.name.local)
                }
            }
        });
        Ok(candidates)
    }
}

fn following_siblings(arena: &Arena, context: NodeId) -> impl Iterator<Item = NodeId> + '_ {
    std::iter::successors(arena[context].next_sibling(), |&id| {
        arena[id].next_sibling()
    })
}

fn preceding_siblings(arena: &Arena, context: NodeId) -> impl Iterator<Item = NodeId> + '_ {
    std::iter::successors(arena[context].previous_sibling(), |&id| {
        arena[id].previous_sibling()
    })
}

fn side(arena: &Arena, context: NodeId, reverse: bool) -> Vec<NodeId> {
    let mut output = Vec::new();
    if !reverse
        && matches!(arena[context].kind, Kind::Attribute | Kind::Namespace)
        && let Some(parent) = arena[context].parent()
    {
        output.extend(arena.content_descendants(parent));
    }
    for entry in std::iter::once(context).chain(arena.ancestors(context)) {
        if reverse {
            for sibling in preceding_siblings(arena, entry) {
                let start = output.len();
                output.push(sibling);
                output.extend(arena.content_descendants(sibling));
                output[start..].reverse();
            }
        } else {
            for sibling in following_siblings(arena, entry) {
                output.push(sibling);
                output.extend(arena.content_descendants(sibling));
            }
        }
    }
    output
}

pub(super) fn document_order(arena: &Arena, mut nodes: Vec<NodeId>) -> Vec<NodeId> {
    if nodes.len() < 2 {
        return nodes;
    }
    let mut wanted = NodeSet::new(arena);
    nodes.retain(|&id| wanted.insert(id));
    // Each tree is read once, however many of its nodes were selected.
    let mut read = NodeSet::new(arena);
    let mut trees: Vec<(NodeId, Vec<NodeId>)> = Vec::new();
    for &id in &nodes {
        if read.contains(id) {
            continue;
        }
        let root = arena.ancestors(id).last().unwrap_or(id);
        if let Some(known) = trees.iter().position(|&(tree, _)| tree == root) {
            // The text of an attribute is in no tree read here.
            let tree = trees.remove(known);
            trees.push(tree);
            continue;
        }
        let mut found = Vec::new();
        for node in std::iter::once(root).chain(arena.descendants(root)) {
            let attached = arena
                .xpath_namespaces(node)
                .iter()
                .chain(arena[node].attributes());
            for id in std::iter::once(node).chain(attached.copied()) {
                if read.insert(id) && wanted.remove(id) {
                    found.push(id);
                }
            }
        }
        trees.push((root, found));
    }
    let mut ordered: Vec<_> = trees.into_iter().flat_map(|(_, found)| found).collect();
    ordered.extend(nodes.into_iter().filter(|&id| wanted.contains(id)));
    ordered
}

/// A set of nodes of one arena, a bit for each.
struct NodeSet(Vec<u64>);

impl NodeSet {
    fn new(arena: &Arena) -> Self {
        Self(vec![0; arena.node_count().div_ceil(64)])
    }

    fn contains(&self, id: NodeId) -> bool {
        self.0[id.index() / 64] & (1 << (id.index() % 64)) != 0
    }

    /// Whether the node was not in the set before.
    fn insert(&mut self, id: NodeId) -> bool {
        let added = !self.contains(id);
        self.0[id.index() / 64] |= 1 << (id.index() % 64);
        added
    }

    /// Whether the node was in the set before.
    fn remove(&mut self, id: NodeId) -> bool {
        let removed = self.contains(id);
        self.0[id.index() / 64] &= !(1 << (id.index() % 64));
        removed
    }
}
