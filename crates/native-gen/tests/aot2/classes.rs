//! The test machine's classes: the program's own, numbered as in its facts,
//! then the built-in throwables.

use std::collections::{BTreeMap, BTreeSet};

use phera_bytecode::facts::ProgramFacts;
use phera_bytecode::{ClassDeclaration, CompiledUnit, Initializer, SymbolId, TypeId};

/// Built-in classes and what they extend.
const BUILT_IN: &[(&str, &str)] = &[
    ("Throwable", ""),
    ("Exception", "throwable"),
    ("RuntimeException", "exception"),
    ("LogicException", "exception"),
    ("InvalidArgumentException", "logicexception"),
    ("Error", "throwable"),
    ("TypeError", "error"),
    ("ArithmeticError", "error"),
    ("DivisionByZeroError", "arithmeticerror"),
];

/// The slots of every throwable, in this order.
pub const MESSAGE: usize = 0;
pub const CODE: usize = 1;
pub const LINE: usize = 2;
pub const TRACE: usize = 3;

#[derive(Debug, Clone)]
pub struct Property {
    pub name: String,
    pub ty: Option<TypeId>,
    pub default: Option<Initializer>,
    pub readonly: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Method {
    /// The dense function number.
    pub function: u32,
    pub is_static: bool,
    pub is_abstract: bool,
}

#[derive(Debug, Clone, Default)]
pub struct Class {
    pub name: String,
    pub parent: Option<u32>,
    /// Itself, its parents and its interfaces, in lowercase.
    pub supers: BTreeSet<String>,
    pub slots: Vec<Property>,
    pub methods: BTreeMap<String, Method>,
    pub is_throwable: bool,
    /// Index in the unit, for a class of the program.
    pub declaration: Option<usize>,
}

impl Class {
    pub fn slot(&self, name: &str) -> Option<usize> {
        self.slots.iter().rposition(|slot| slot.name == name)
    }
}

pub fn name(unit: &CompiledUnit, symbol: SymbolId) -> &str {
    &unit.symbols[symbol.index()].name
}

/// Every class under its dense number, and the number of each class's first
/// unused one: the count.
pub fn link(unit: &CompiledUnit, facts: &ProgramFacts) -> Vec<Class> {
    let mut classes: Vec<Class> = facts
        .classes
        .iter()
        .map(|class| Class {
            name: class.name.to_string(),
            ..Class::default()
        })
        .collect();
    for (name, _) in BUILT_IN {
        if !classes
            .iter()
            .any(|class| class.name.eq_ignore_ascii_case(name))
        {
            classes.push(Class {
                name: (*name).to_owned(),
                ..Class::default()
            });
        }
    }
    let mut linked = BTreeSet::new();
    for index in 0..classes.len() {
        link_one(unit, &mut classes, &mut linked, index);
    }
    for (index, layout) in facts.classes.iter().enumerate() {
        if !layout
            .flags
            .contains(phera_bytecode::facts::ClassFlags::LAYOUT_EXACT)
        {
            continue;
        }
        let names: Vec<&str> = classes[index]
            .slots
            .iter()
            .map(|s| s.name.as_str())
            .collect();
        let facts: Vec<&str> = layout
            .slots
            .iter()
            .map(|slot| {
                let name = slot
                    .key
                    .rsplit(|&byte| byte == 0)
                    .next()
                    .unwrap_or_default();
                std::str::from_utf8(name).expect("a UTF-8 name")
            })
            .collect();
        assert_eq!(names, facts, "slots of {}", layout.name);
    }
    classes
}

fn link_one(
    unit: &CompiledUnit,
    classes: &mut [Class],
    linked: &mut BTreeSet<usize>,
    index: usize,
) {
    if !linked.insert(index) {
        return;
    }
    let lower = classes[index].name.to_ascii_lowercase();
    let declared = unit
        .classes
        .iter()
        .position(|class| class.name.eq_ignore_ascii_case(&lower));
    let (mut parents, parent) = match declared {
        Some(at) => {
            let class = &unit.classes[at];
            classes[index].name.clone_from(&class.name);
            let parent = class
                .parent
                .map(|parent| name(unit, parent).to_ascii_lowercase());
            let interfaces = class
                .interfaces
                .iter()
                .map(|&id| name(unit, id).to_ascii_lowercase());
            (interfaces.collect::<Vec<_>>(), parent)
        }
        None => {
            let built_in = BUILT_IN
                .iter()
                .find(|(name, _)| name.eq_ignore_ascii_case(&lower));
            let parent = built_in.map(|(_, parent)| (*parent).to_owned());
            (Vec::new(), parent.filter(|parent| !parent.is_empty()))
        }
    };
    parents.extend(parent.clone());
    let mut class = classes[index].clone();
    class.supers.insert(lower.clone());
    class.declaration = declared;
    for base in parents {
        class.supers.insert(base.clone());
        let Some(at) = classes
            .iter()
            .position(|class| class.name.eq_ignore_ascii_case(&base))
        else {
            continue;
        };
        link_one(unit, classes, linked, at);
        class.supers.extend(classes[at].supers.iter().cloned());
        if parent.as_ref() == Some(&base) {
            class.parent = Some(at as u32);
            class.slots.clone_from(&classes[at].slots);
            class.methods.clone_from(&classes[at].methods);
        }
    }
    class.is_throwable = class.supers.contains("throwable");
    if class.is_throwable && class.slots.is_empty() {
        class.slots = ["message", "code", "line", "trace"]
            .map(|name| Property {
                name: name.to_owned(),
                ty: None,
                default: None,
                readonly: false,
            })
            .into();
    }
    if let Some(at) = declared {
        add_members(unit, &unit.classes[at], &mut class);
    }
    classes[index] = class;
}

fn add_members(unit: &CompiledUnit, declaration: &ClassDeclaration, class: &mut Class) {
    for property in declaration.properties.iter().filter(|p| !p.is_static) {
        let slot = Property {
            name: unit.names[property.name.index()].clone(),
            ty: property.ty,
            default: property.default,
            readonly: property.is_readonly,
        };
        match class.slot(&slot.name) {
            Some(index) => class.slots[index] = slot,
            None => class.slots.push(slot),
        }
    }
    for method in &declaration.methods {
        class.methods.insert(
            unit.names[method.name.index()].to_ascii_lowercase(),
            Method {
                function: method.function.index() as u32 + 1,
                is_static: method.is_static,
                is_abstract: method.is_abstract,
            },
        );
    }
}
