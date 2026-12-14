//! Index direct declarations and mark methods shadowed below their owner.
//! An unresolved trait import may introduce any override, so it blocks
//! devirtualization on its ancestors. Explicit static calls do not dispatch
//! to descendants and can still use their declared target.

use phera_bytecode::{ClassKind, CompiledUnit, FunctionId, Visibility};
use std::collections::{BTreeSet, HashMap};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) struct Body {
    pub unit: usize,
    pub function: FunctionId,
}

pub(super) struct Method {
    pub body: Body,
    pub is_static: bool,
    pub monomorphic: bool,
}

pub(super) struct Class {
    pub methods: HashMap<String, Method>,
    pub name: String,
}

pub(super) struct World {
    pub classes: Vec<Class>,
    pub owners: Vec<Vec<Option<usize>>>,
    pub names: HashMap<String, Option<usize>>,
    pub functions: HashMap<String, Option<Body>>,
}

impl World {
    pub fn build(
        units: &[CompiledUnit],
        native_classes: &BTreeSet<String>,
        native_functions: &BTreeSet<String>,
    ) -> Self {
        let mut classes = Vec::new();
        let mut names = HashMap::new();
        let mut functions = HashMap::new();
        let mut owners = Vec::new();
        let mut declarations = Vec::new();
        for (u, unit) in units.iter().enumerate() {
            let mut owner = vec![None; unit.functions.len()];
            for decl in &unit.classes {
                let id = classes.len();
                let name = decl.name.to_ascii_lowercase();
                let concrete = matches!(decl.kind, ClassKind::Class | ClassKind::Enum);
                let mut methods = HashMap::new();
                for m in &decl.methods {
                    if concrete && !m.is_static {
                        owner[m.function.index()] = Some(id);
                    }
                    if concrete && !m.is_abstract && m.visibility == Visibility::Public {
                        let body = Body {
                            unit: u,
                            function: m.function,
                        };
                        methods.insert(
                            unit.names[m.name.index()].to_ascii_lowercase(),
                            Method {
                                body,
                                is_static: m.is_static,
                                monomorphic: true,
                            },
                        );
                    }
                }
                if decl.kind != ClassKind::Anonymous {
                    let unique = (concrete && !native_classes.contains(&name)).then_some(id);
                    names
                        .entry(name.clone())
                        .and_modify(|slot| *slot = None)
                        .or_insert(unique);
                }
                declarations.push((unit, decl));
                classes.push(Class { methods, name });
            }
            let conditional = std::iter::once(&unit.main)
                .chain(&unit.functions)
                .flat_map(|f| f.instructions.iter())
                .filter_map(|inst| match *inst {
                    phera_bytecode::Instruction::DeclareFunction { function } => Some(function),
                    _ => None,
                });
            for function in unit.hoisted.iter().copied().chain(conditional) {
                let name = unit.functions[function.index()].name.to_ascii_lowercase();
                if !native_functions.contains(&name) {
                    functions
                        .entry(name)
                        .and_modify(|slot| *slot = None)
                        .or_insert(Some(Body { unit: u, function }));
                }
            }
            owners.push(owner);
        }
        for &(unit, decl) in &declarations {
            let mut parent = decl
                .parent
                .map(|p| unit.symbols[p.index()].name.to_ascii_lowercase());
            // Invalid inheritance cycles are diagnosed by PHP when linked.
            for _ in 0..classes.len() {
                let Some(Some(&id)) = parent
                    .as_ref()
                    .and_then(|n| names.get(n))
                    .map(Option::as_ref)
                else {
                    break;
                };
                let ancestor = &mut classes[id];
                if !decl.traits.is_empty()
                    || matches!(names.get(&decl.name.to_ascii_lowercase()), Some(None))
                {
                    for method in ancestor.methods.values_mut() {
                        method.monomorphic = false;
                    }
                } else {
                    for method in &decl.methods {
                        if let Some(m) = ancestor
                            .methods
                            .get_mut(&unit.names[method.name.index()].to_ascii_lowercase())
                        {
                            m.monomorphic = false;
                        }
                    }
                }
                let (u, d) = declarations[id];
                parent = d
                    .parent
                    .map(|p| u.symbols[p.index()].name.to_ascii_lowercase());
            }
        }
        Self {
            classes,
            owners,
            names,
            functions,
        }
    }
}
