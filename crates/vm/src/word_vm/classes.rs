//! Linked classes: rows in one table, referred to by index.
//!
//! An object holds the number of its class and a flat row of property values.
//! Names are looked up here only the first time a place in the code meets a
//! class; after that its inline cache holds the class number and the slot or
//! function number.

use foldhash::HashMap;
use phera_bytecode::reflection::Attribute;
use phera_bytecode::{
    ClassDeclaration, ClassId, ClassKind, Initializer, SymbolId, TypeId, Visibility,
};

use super::array::WordArray;
use super::calls::Callee;
use super::frame::NONE;
use super::frameless::HostClass;
use super::heap::{Payload, WordObject};
use super::inheritance::narrows;
use super::properties::Found;
use super::val::WordVal;
use super::{Res, Unwind, WordVm};

#[derive(Clone, Debug)]
pub struct Property {
    pub name: WordVal,
    pub visibility: Visibility,
    /// Who may write it, when that is narrower: `public private(set)`.
    pub set_visibility: Visibility,
    pub declaring: u32,
    pub ty: Option<TypeId>,
    pub readonly: bool,
    pub is_final: bool,
}

#[derive(Clone, Copy, Debug)]
pub struct Method {
    pub name: WordVal,
    pub callee: Callee,
    pub visibility: Visibility,
    pub is_static: bool,
    pub is_abstract: bool,
    pub is_final: bool,
    pub declaring: u32,
    /// The class that declared it first. Every class below that one may call
    /// a `protected` method, whoever overrode it.
    pub root: u32,
}

/// The methods PHP calls by itself.
#[derive(Clone, Copy, Debug, Default)]
pub struct Magic {
    pub construct: Option<Method>,
    pub destruct: Option<Method>,
    pub get: Option<Method>,
    pub set: Option<Method>,
    pub isset: Option<Method>,
    pub unset: Option<Method>,
    pub call: Option<Method>,
    pub call_static: Option<Method>,
    pub to_string: Option<Method>,
    pub invoke: Option<Method>,
    pub clone: Option<Method>,
}

/// What a class is by itself or through a parent, one bit each.
pub mod is {
    pub const THROWABLE: u16 = 1;
    pub const ARRAY_ACCESS: u16 = 1 << 1;
    pub const ITERATOR: u16 = 1 << 2;
    pub const AGGREGATE: u16 = 1 << 3;
    pub const COUNTABLE: u16 = 1 << 4;
    pub const CLOSURE: u16 = 1 << 5;
    pub const HOST: u16 = 1 << 6;
    pub const INTERFACE: u16 = 1 << 7;
    pub const ABSTRACT: u16 = 1 << 8;
    pub const FINAL: u16 = 1 << 9;
    pub const DYNAMIC_PROPERTIES: u16 = 1 << 10;
    /// Declared by the program rather than built in.
    pub const USER: u16 = 1 << 11;
    /// Property defaults that are expressions still have to be evaluated.
    pub const UNRESOLVED_DEFAULTS: u16 = 1 << 12;
    /// `readonly class`
    pub const READONLY: u16 = 1 << 13;
    /// A built-in class of which this VM has only the common methods.
    pub const PARTIAL: u16 = 1 << 14;
}

pub struct WordClass {
    pub name: WordVal,
    pub display: String,
    pub parent: u32,
    /// The class itself and everything it extends or implements.
    pub supers: Vec<u32>,
    /// The interfaces in the order `class_implements` gives them.
    pub interfaces: Vec<u32>,
    pub flags: u16,
    /// Instance properties, in slot order.
    pub properties: Vec<Property>,
    pub slots: HashMap<WordVal, u32>,
    /// The values of a new object. An expression is `UNDEF` until then.
    pub defaults: Vec<WordVal>,
    pub initializers: Vec<(u32, u32)>,
    pub methods: HashMap<WordVal, Method>,
    /// The keys of `methods` in declaration order.
    pub method_order: Vec<WordVal>,
    pub constants: HashMap<WordVal, u32>,
    /// A constant of the parent and one of an interface have one name.
    ambiguous_constants: bool,
    pub statics: HashMap<WordVal, u32>,
    pub magic: Magic,
    pub declaration: Option<ClassId>,
}

impl WordClass {
    pub fn is(&self, flag: u16) -> bool {
        self.flags & flag != 0
    }
}

pub struct ClassConstant {
    pub declaring: u32,
    pub visibility: Visibility,
    pub is_final: bool,
    pub ty: Option<TypeId>,
    pub value: ConstantState,
}

#[derive(Clone, Copy, PartialEq)]
pub enum ConstantState {
    /// Computed by this function of the program when it is first read.
    Pending(u32),
    Computing,
    Value(WordVal),
}

pub struct StaticProperty {
    /// The reference cell that holds the value, shared with subclasses.
    pub cell: WordVal,
    pub name: WordVal,
    pub declaring: u32,
    pub visibility: Visibility,
    pub is_final: bool,
    pub ty: Option<TypeId>,
    /// The expression that still has to run.
    pub pending: Option<u32>,
}

/// The built-in classes every program has: name, parent, interfaces.
const BUILT_IN: &[(&str, &str, &[&str])] = &[
    ("stdClass", "", &[]),
    ("Closure", "", &[]),
    ("Exception", "", &["Throwable"]),
    ("Error", "", &["Throwable"]),
    ("ErrorException", "Exception", &[]),
    ("CompileError", "Error", &[]),
    ("ParseError", "CompileError", &[]),
    ("TypeError", "Error", &[]),
    ("ArgumentCountError", "TypeError", &[]),
    ("ValueError", "Error", &[]),
    ("ArithmeticError", "Error", &[]),
    ("DivisionByZeroError", "ArithmeticError", &[]),
    ("AssertionError", "Error", &[]),
    ("UnhandledMatchError", "Error", &[]),
    ("LogicException", "Exception", &[]),
    ("BadFunctionCallException", "LogicException", &[]),
    ("BadMethodCallException", "BadFunctionCallException", &[]),
    ("DomainException", "LogicException", &[]),
    ("InvalidArgumentException", "LogicException", &[]),
    ("LengthException", "LogicException", &[]),
    ("OutOfRangeException", "LogicException", &[]),
    ("RuntimeException", "Exception", &[]),
    ("OutOfBoundsException", "RuntimeException", &[]),
    ("OverflowException", "RuntimeException", &[]),
    ("RangeException", "RuntimeException", &[]),
    ("UnderflowException", "RuntimeException", &[]),
    ("UnexpectedValueException", "RuntimeException", &[]),
    ("JsonException", "Exception", &[]),
    (
        "ArrayIterator",
        "",
        &["Iterator", "ArrayAccess", "Countable"],
    ),
];

const INTERFACES: &[(&str, &[&str])] = &[
    ("Traversable", &[]),
    ("Iterator", &["Traversable"]),
    ("IteratorAggregate", &["Traversable"]),
    ("ArrayAccess", &[]),
    ("Countable", &[]),
    ("Stringable", &[]),
    ("JsonSerializable", &[]),
    ("Throwable", &["Stringable"]),
];

/// The slots every exception has, in PHP's order.
pub mod exception_slot {
    pub const MESSAGE: usize = 0;
    pub const STRING: usize = 1;
    pub const CODE: usize = 2;
    pub const FILE: usize = 3;
    pub const LINE: usize = 4;
    pub const TRACE: usize = 5;
    pub const PREVIOUS: usize = 6;
}

impl<'p> WordVm<'p> {
    pub(super) fn declare_built_in_classes(&mut self) {
        for (name, parents) in INTERFACES {
            self.declare_native(name, None, parents, true, &[]);
        }
        for (name, parent, interfaces) in BUILT_IN {
            let parent = (!parent.is_empty()).then_some(*parent);
            let id = self.declare_native(name, parent, interfaces, false, &[]);
            if matches!(*name, "Exception" | "Error") {
                let slots: [(&str, Visibility, WordVal); 7] = [
                    ("message", Visibility::Protected, WordVal::EMPTY_STR),
                    ("string", Visibility::Private, WordVal::EMPTY_STR),
                    ("code", Visibility::Protected, WordVal::small(0)),
                    ("file", Visibility::Protected, WordVal::EMPTY_STR),
                    ("line", Visibility::Protected, WordVal::small(0)),
                    ("trace", Visibility::Private, WordVal::EMPTY_ARR),
                    ("previous", Visibility::Private, WordVal::NULL),
                ];
                for (name, visibility, default) in slots {
                    let name = self.heap.strings.intern(name.as_bytes());
                    self.add_property(id, name, visibility, default);
                }
            }
            if *name == "ErrorException" {
                let name = self.heap.strings.intern(b"severity");
                self.add_property(id, name, Visibility::Protected, WordVal::small(1));
            }
            if *name == "stdClass" {
                self.classes[id as usize].flags |= is::DYNAMIC_PROPERTIES;
            }
        }
        self.add_native_methods();
        for class in self.program.host.classes() {
            self.declare_host_class(&class);
        }
        self.built_in_classes = self.classes.len();
    }

    fn declare_host_class(&mut self, class: &HostClass) {
        let HostClass {
            name,
            parent,
            interfaces,
            is_interface,
            properties,
            constants,
            ref methods,
        } = *class;
        let id = self.declare_native(name, parent, interfaces, is_interface, methods);
        for property in properties {
            let property = self.heap.strings.intern(property.as_bytes());
            self.add_property(id, property, Visibility::Public, WordVal::UNDEF);
        }
        for (name, value) in constants {
            let name = self.heap.strings.intern(name.as_bytes());
            // A constant of an extension is a scalar, which always converts.
            let value = self.from_value(&value.to_value()).unwrap_or(WordVal::NULL);
            self.class_constants.push(ClassConstant {
                declaring: id,
                visibility: Visibility::Public,
                is_final: false,
                ty: None,
                value: ConstantState::Value(value),
            });
            let index = self.class_constants.len() as u32 - 1;
            self.classes[id as usize].constants.insert(name, index);
        }
        // An exception of an extension has the slots every exception has.
        if !is_interface && !self.classes[id as usize].is(is::THROWABLE) {
            self.classes[id as usize].flags |= is::HOST;
        }
    }

    fn add_property(&mut self, id: u32, name: WordVal, visibility: Visibility, default: WordVal) {
        let class = &mut self.classes[id as usize];
        class.slots.insert(name, class.properties.len() as u32);
        class.defaults.push(default);
        class.properties.push(Property {
            name,
            visibility,
            set_visibility: visibility,
            declaring: id,
            ty: None,
            readonly: false,
            is_final: false,
        });
    }

    fn declare_native(
        &mut self,
        name: &str,
        parent: Option<&str>,
        interfaces: &[&str],
        is_interface: bool,
        methods: &[super::frameless::HostMethodEntry],
    ) -> u32 {
        let parent = parent.map_or(NONE, |parent| self.known_class(parent));
        let interfaces: Vec<u32> = interfaces
            .iter()
            .map(|name| self.known_class(name))
            .collect();
        let id = self.inherit(name, parent, &interfaces, is_interface);
        for &entry in methods {
            let name = self.heap.strings.intern(entry.name.as_bytes());
            let callee = Callee::Native(self.native_methods.len() as u32);
            self.native_methods.push(entry);
            self.add_method(
                id,
                Method {
                    name,
                    callee,
                    visibility: Visibility::Public,
                    is_static: entry.is_static,
                    is_abstract: false,
                    is_final: false,
                    declaring: id,
                    root: id,
                },
            );
        }
        id
    }

    /// A class of the table that has to be there.
    pub(super) fn known_class(&self, name: &str) -> u32 {
        let lower = name.to_ascii_lowercase();
        self.heap
            .strings
            .find_interned(lower.as_bytes())
            .and_then(|name| self.class_names.get(&name).copied())
            .unwrap_or_else(|| panic!("the built-in class {name} is declared first"))
    }

    /// Starts a class as a copy of what it inherits.
    fn inherit(&mut self, name: &str, parent: u32, interfaces: &[u32], interface: bool) -> u32 {
        let id = self.classes.len() as u32;
        let word = self.heap.strings.intern(name.as_bytes());
        let lower = self
            .heap
            .strings
            .intern(name.to_ascii_lowercase().as_bytes());
        let mut class = WordClass {
            name: word,
            // The name of an anonymous class goes on with a null byte and
            // the place it was declared; messages stop before that.
            display: name.split('\0').next().unwrap_or(name).to_owned(),
            parent,
            supers: vec![id],
            interfaces: Vec::new(),
            flags: if interface { is::INTERFACE } else { 0 },
            properties: Vec::new(),
            slots: HashMap::default(),
            defaults: Vec::new(),
            initializers: Vec::new(),
            methods: HashMap::default(),
            method_order: Vec::new(),
            constants: HashMap::default(),
            ambiguous_constants: false,
            statics: HashMap::default(),
            magic: Magic::default(),
            declaration: None,
        };
        if let Some(base) = self.classes.get(parent as usize) {
            class.supers.extend(&base.supers);
            class.interfaces.clone_from(&base.interfaces);
            class.flags |=
                base.flags & !(is::ABSTRACT | is::FINAL | is::USER | is::INTERFACE | is::READONLY);
            class.properties.clone_from(&base.properties);
            class.slots.clone_from(&base.slots);
            class.defaults.clone_from(&base.defaults);
            class.initializers.clone_from(&base.initializers);
            class.methods.clone_from(&base.methods);
            class.constants.clone_from(&base.constants);
            class.statics.clone_from(&base.statics);
            class.magic = base.magic;
        }
        for &default in &class.defaults {
            self.heap.own(default);
        }
        // The interfaces that are named come before those they extend, which
        // PHP adds from the last to the first.
        let extended = interfaces
            .iter()
            .flat_map(|&id| self.classes[id as usize].interfaces.iter().rev());
        for &interface in interfaces.iter().chain(extended) {
            if !class.interfaces.contains(&interface) {
                class.interfaces.push(interface);
                class.supers.push(interface);
            }
        }
        for &interface in interfaces {
            let base = &self.classes[interface as usize];
            for (name, constant) in &base.constants {
                let inherited = class.constants.entry(*name).or_insert(*constant);
                class.ambiguous_constants |= *inherited != *constant;
            }
            class.flags |= base.flags & !(is::INTERFACE | is::ABSTRACT | is::USER);
        }
        class.flags |= match name {
            "Throwable" => is::THROWABLE,
            "ArrayAccess" => is::ARRAY_ACCESS,
            "Iterator" => is::ITERATOR,
            "IteratorAggregate" => is::AGGREGATE,
            "Countable" => is::COUNTABLE,
            "Closure" => is::CLOSURE | is::FINAL,
            "ArrayIterator" => is::PARTIAL,
            _ => 0,
        };
        self.classes.push(class);
        self.class_names.insert(lower, id);
        id
    }

    pub(super) fn add_method(&mut self, id: u32, method: Method) {
        let name = self.heap.strings.bytes(method.name).to_ascii_lowercase();
        let key = self.heap.strings.intern(&name);
        let class = &mut self.classes[id as usize];
        let slot = match name.as_slice() {
            b"__construct" => Some(&mut class.magic.construct),
            b"__destruct" => Some(&mut class.magic.destruct),
            b"__get" => Some(&mut class.magic.get),
            b"__set" => Some(&mut class.magic.set),
            b"__isset" => Some(&mut class.magic.isset),
            b"__unset" => Some(&mut class.magic.unset),
            b"__call" => Some(&mut class.magic.call),
            b"__callstatic" => Some(&mut class.magic.call_static),
            b"__tostring" => Some(&mut class.magic.to_string),
            b"__invoke" => Some(&mut class.magic.invoke),
            b"__clone" => Some(&mut class.magic.clone),
            _ => None,
        };
        if let Some(slot) = slot {
            *slot = Some(method);
        }
        class.methods.insert(key, method);
        class.method_order.retain(|&existing| existing != key);
        class.method_order.push(key);
    }

    /// Declares the classes PHP knows before the first line runs: those
    /// without interfaces whose parent is already there.
    pub(super) fn link_hoisted_classes(&mut self) -> Res {
        let program = self.program;
        for &class in &program.unit.hoisted_classes {
            let declaration = &program.unit.classes[class.index()];
            let parent = declaration.parent;
            if declaration.interfaces.is_empty()
                && parent.is_none_or(|parent| self.class_of_symbol(parent).is_some())
            {
                self.link_class(class)?;
            }
        }
        Ok(())
    }

    /// `class Order extends Model {}` where execution reaches it.
    pub(super) fn declare_class(&mut self, class: ClassId) -> Res {
        let program = self.program;
        let declaration = &program.unit.classes[class.index()];
        if self.linked_classes[class.index()] != NONE {
            // `function f() { class A {} }`, called twice.
            let early = program.unit.hoisted_classes.contains(&class);
            return match early || declaration.name.contains("@anonymous") {
                true => Ok(()),
                false => self.refuse_redeclaration(declaration),
            };
        }
        for &symbol in declaration.parent.iter().chain(&declaration.interfaces) {
            if self.class_of_symbol(symbol).is_none() {
                self.refuse_lacking_class(self.lower_symbols[symbol.index()])?;
                let name = &program.unit.symbols[symbol.index()].written;
                let kind = if declaration.parent == Some(symbol) {
                    "Class"
                } else {
                    "Interface"
                };
                return self.throw_error("Error", format!("{kind} \"{name}\" not found"));
            }
        }
        self.link_class(class)
    }

    fn link_class(&mut self, id: ClassId) -> Res {
        if self.linked_classes[id.index()] != NONE {
            return Ok(());
        }
        let program = self.program;
        let declaration: &'p ClassDeclaration = &program.unit.classes[id.index()];
        let resolve = |vm: &Self, symbol: SymbolId| vm.class_of_symbol(symbol).unwrap_or(NONE);
        let parent = declaration
            .parent
            .map_or(NONE, |parent| resolve(self, parent));
        let mut interfaces: Vec<u32> = declaration
            .interfaces
            .iter()
            .map(|&interface| resolve(self, interface))
            .collect();
        let stringable = self.known_class("Stringable");
        let converts = |method: &phera_bytecode::MethodDeclaration| {
            self.lower_names[method.name.index()] == self.words.to_string
        };
        if !interfaces.contains(&stringable) && declaration.methods.iter().any(converts) {
            // `__toString` is all it takes to be `Stringable`.
            interfaces.push(stringable);
        }
        self.check_relations(declaration, parent, &interfaces)?;
        let is_interface = declaration.kind == ClassKind::Interface;
        self.refuse_redeclaration(declaration)?;
        let class = self.inherit(&declaration.name, parent, &interfaces, is_interface);
        self.linked_classes[id.index()] = class;
        if self.classes[class as usize].ambiguous_constants {
            return self.unsupported("a constant from the parent and from an interface");
        }
        {
            let linked = &mut self.classes[class as usize];
            linked.declaration = Some(id);
            linked.flags |= is::USER;
            for (flag, set) in [
                (is::ABSTRACT, declaration.is_abstract),
                (is::FINAL, declaration.is_final),
                (
                    is::DYNAMIC_PROPERTIES,
                    declaration.allows_dynamic_properties,
                ),
                (is::READONLY, declaration.is_readonly),
            ] {
                if set {
                    linked.flags |= flag;
                }
            }
        }
        self.link_constants(class, declaration)?;
        self.link_properties(class, declaration)?;
        for method in &declaration.methods {
            let name = self.names[method.name.index()];
            let key = self.lower_names[method.name.index()];
            let function = method.function.0 + 1;
            self.function_scopes[function as usize] = class;
            let own = Method {
                name,
                callee: Callee::User(function),
                visibility: method.visibility,
                is_static: method.is_static,
                is_abstract: method.is_abstract || is_interface,
                is_final: method.is_final,
                declaring: class,
                root: self.classes[class as usize]
                    .methods
                    .get(&key)
                    .filter(|inherited| inherited.visibility != Visibility::Private)
                    .map_or(class, |inherited| inherited.root),
            };
            self.check_inherited(class, key, own)?;
            self.add_method(class, own);
        }
        self.finish_methods(class, declaration)
    }

    /// Two classes cannot have one name.
    fn refuse_redeclaration(&mut self, declaration: &ClassDeclaration) -> Res {
        let lower = declaration.name.to_ascii_lowercase();
        let known = self.heap.strings.find_interned(lower.as_bytes());
        let Some(&other) = known.and_then(|name| self.class_names.get(&name)) else {
            return Ok(());
        };
        let place = self.classes[other as usize]
            .declaration
            .map_or(String::new(), |other| {
                let line = self.program.unit.classes[other.index()].line;
                format!(
                    " (previously declared in {}:{line})",
                    self.program.unit.file
                )
            });
        let known = &self.classes[other as usize];
        let kind = if known.is(is::INTERFACE) {
            "interface"
        } else {
            "class"
        };
        let message = format!("Cannot redeclare {kind} {}{place}", known.display);
        self.fatal(message, declaration.line)
    }

    /// Checks a method against every one it replaces or implements.
    fn check_inherited(&mut self, class: u32, key: WordVal, own: Method) -> Res {
        let linked = &self.classes[class as usize];
        let from_parent = linked.methods.get(&key).copied();
        let mut inherited: Vec<Method> = linked
            .interfaces
            .iter()
            .filter_map(|&interface| self.classes[interface as usize].methods.get(&key).copied())
            .collect();
        inherited.extend(from_parent);
        // The parent's comes first, as in PHP, and a class that meets the
        // same declaration twice is told once.
        inherited.reverse();
        let mut seen = Vec::new();
        for method in inherited {
            if !seen.contains(&method.declaring) {
                seen.push(method.declaring);
                self.check_override(class, method, own)?;
            }
        }
        let overrides = !seen.is_empty()
            && from_parent.is_none_or(|method| method.visibility != Visibility::Private);
        self.check_override_attribute(own, overrides)
    }

    /// Whether a class may have this parent and these interfaces at all.
    fn check_relations(
        &mut self,
        declaration: &ClassDeclaration,
        parent: u32,
        interfaces: &[u32],
    ) -> Res {
        let name = phera_value::class_display_name(&declaration.name).to_owned();
        if let Some(base) = self.classes.get(parent as usize) {
            let problem = if base.is(is::FINAL) {
                format!("Class {name} cannot extend final class {}", base.display)
            } else if base.is(is::INTERFACE) {
                format!("Class {name} cannot extend interface {}", base.display)
            } else if base.is(is::READONLY) != declaration.is_readonly {
                let (child, inherited) = match declaration.is_readonly {
                    true => ("Readonly", "non-readonly"),
                    false => ("Non-readonly", "readonly"),
                };
                format!(
                    "{child} class {name} cannot extend {inherited} class {}",
                    base.display
                )
            } else if base.is(is::HOST) {
                return self.unsupported("classes that extend a class of an extension");
            } else {
                String::new()
            };
            if !problem.is_empty() {
                return self.fatal(problem, declaration.line);
            }
        }
        let mut constants: HashMap<WordVal, u32> = HashMap::default();
        for (at, &interface) in interfaces.iter().enumerate() {
            let linked = &self.classes[interface as usize];
            if !linked.is(is::INTERFACE) {
                let message = format!(
                    "{name} cannot implement {} - it is not an interface",
                    linked.display
                );
                return self.fatal(message, declaration.line);
            }
            if interfaces[..at].contains(&interface) {
                let message = format!(
                    "{} {name} cannot implement previously implemented interface {}",
                    declaration.kind.description(),
                    linked.display
                );
                return self.fatal(message, declaration.line);
            }
            for (&constant, &index) in &linked.constants {
                let own = self.class_constants[index as usize].declaring;
                let Some(other) = constants
                    .insert(constant, own)
                    .filter(|&other| other != own)
                else {
                    continue;
                };
                let redeclared =
                    |own: &phera_bytecode::ClassConstant| self.names[own.name.index()] == constant;
                if !declaration.constants.iter().any(redeclared) {
                    let constant = self.text(constant);
                    let message = format!(
                        "Class {name} inherits both {}::{constant} and {}::{constant}, which is ambiguous",
                        self.class_name(other),
                        self.class_name(own),
                    );
                    return self.fatal(message, declaration.line);
                }
            }
        }
        self.check_special_interfaces(declaration, &name, parent, interfaces)
    }

    /// `Throwable` and `Traversable` are only for PHP's own use.
    fn check_special_interfaces(
        &mut self,
        declaration: &ClassDeclaration,
        name: &str,
        parent: u32,
        interfaces: &[u32],
    ) -> Res {
        let all = interfaces
            .iter()
            .chain(Some(&parent).filter(|&&parent| parent != NONE))
            .fold(0, |flags, &class| {
                flags | self.classes[class as usize].flags
            });
        if declaration.kind == ClassKind::Interface {
            return Ok(());
        }
        let extends_throwable = self
            .classes
            .get(parent as usize)
            .is_some_and(|base| base.is(is::THROWABLE));
        if all & is::THROWABLE != 0 && !extends_throwable {
            let message = format!(
                "Class {name} cannot implement interface Throwable, extend Exception or Error instead"
            );
            return self.fatal(message, declaration.line);
        }
        if all & is::ITERATOR != 0 && all & is::AGGREGATE != 0 {
            let message = format!(
                "Class {name} cannot implement both Iterator and IteratorAggregate at the same time"
            );
            return self.fatal(message, declaration.line);
        }
        let traversable = self.known_class("Traversable");
        let is_traversable = |class: &u32| {
            *class == traversable
                || self.classes[*class as usize]
                    .interfaces
                    .contains(&traversable)
        };
        if all & (is::ITERATOR | is::AGGREGATE) == 0 && interfaces.iter().any(is_traversable) {
            return self.unsupported("a class that implements Traversable directly");
        }
        Ok(())
    }

    /// Orders the methods as PHP lists them, own ones first, and refuses a
    /// class that leaves one abstract.
    fn finish_methods(&mut self, class: u32, declaration: &ClassDeclaration) -> Res {
        let linked = &self.classes[class as usize];
        let mut missing = Vec::new();
        let mut inherited = Vec::new();
        for &super_class in &linked.supers[1..] {
            let base = &self.classes[super_class as usize];
            for &key in &base.method_order {
                let found = linked.methods.get(&key);
                if found.is_none_or(|method| method.is_abstract)
                    && !missing.iter().any(|&(_, name)| name == key)
                    && base.methods[&key].is_abstract
                {
                    missing.push((super_class, key));
                }
                if !linked.method_order.contains(&key) && !inherited.contains(&key) {
                    inherited.push(key);
                }
            }
        }
        let abstract_members = linked.is(is::INTERFACE) || linked.is(is::ABSTRACT);
        if !missing.is_empty() && !abstract_members {
            let names: Vec<String> = missing
                .iter()
                .take(3)
                .map(|&(owner, key)| {
                    let owner = &self.classes[owner as usize];
                    let method = &owner.methods[&key];
                    let declaring = &self.classes[method.declaring as usize].display;
                    format!("{declaring}::{}", self.text(method.name))
                })
                .collect();
            let count = missing.len();
            let plural = if count == 1 { "" } else { "s" };
            let names = names.join(", ") + if count > 3 { ", ..." } else { "" };
            let class = phera_value::class_display_name(&declaration.name);
            let message = match declaration.kind == ClassKind::Anonymous || declaration.is_final {
                true => format!(
                    "Class {class} must implement {count} abstract method{plural} ({names})"
                ),
                false => format!(
                    "Class {class} contains {count} abstract method{plural} and must therefore be \
                     declared abstract or implement the remaining method{plural} ({names})"
                ),
            };
            return self.fatal(message, declaration.line);
        }
        // An interface method nothing implements yet can still be called
        // through an abstract class, so it is in the table.
        for (owner, key) in missing {
            let method = self.classes[owner as usize].methods[&key];
            self.classes[class as usize]
                .methods
                .entry(key)
                .or_insert(method);
        }
        self.classes[class as usize].method_order.extend(inherited);
        Ok(())
    }

    fn link_constants(&mut self, class: u32, declaration: &ClassDeclaration) -> Res {
        // A private constant stays its class's own.
        let mut constants = std::mem::take(&mut self.classes[class as usize].constants);
        constants.retain(|_, &mut index| {
            self.class_constants[index as usize].visibility != Visibility::Private
        });
        self.classes[class as usize].constants = constants;
        for constant in &declaration.constants {
            let name = self.names[constant.name.index()];
            if let Some(&inherited) = self.classes[class as usize].constants.get(&name) {
                self.check_constant_override(
                    inherited,
                    constant,
                    &declaration.name,
                    declaration.line,
                )?;
            }
            let is_deprecated = |attribute: &Attribute| {
                attribute
                    .name
                    .trim_start_matches('\\')
                    .eq_ignore_ascii_case("deprecated")
            };
            if constant.metadata.attributes.iter().any(is_deprecated) {
                return self.unsupported("a deprecated class constant");
            }
            let function = constant.initializer.0 + 1;
            self.function_scopes[function as usize] = class;
            let index = self.class_constants.len() as u32;
            self.class_constants.push(ClassConstant {
                declaring: class,
                visibility: constant.visibility,
                is_final: constant.is_final,
                ty: constant.ty,
                value: ConstantState::Pending(function),
            });
            self.classes[class as usize].constants.insert(name, index);
        }
        Ok(())
    }

    fn check_constant_override(
        &mut self,
        inherited: u32,
        own: &phera_bytecode::ClassConstant,
        class: &str,
        line: u32,
    ) -> Res {
        let inherited = &self.class_constants[inherited as usize];
        let parent = self.class_name(inherited.declaring);
        let name = self.program.name(own.name);
        let problem = if narrows(inherited.visibility, own.visibility) {
            let access = visibility_name(inherited.visibility);
            let or_weaker = if inherited.visibility == Visibility::Public {
                ""
            } else {
                " or weaker"
            };
            format!(
                "Access level to {class}::{name} must be {access} (as in class {parent}){or_weaker}"
            )
        } else if inherited.is_final {
            format!("{class}::{name} cannot override final constant {parent}::{name}")
        } else if inherited.ty.is_some() {
            return self.unsupported("a class constant that overrides one with a type");
        } else {
            return Ok(());
        };
        self.fatal(problem, line)
    }

    /// The property a parent lets its subclasses see under a name, and
    /// whether it is static.
    fn visible_property(&self, class: u32, name: WordVal) -> Option<(Property, bool)> {
        let linked = &self.classes[class as usize];
        let instance = linked
            .slots
            .get(&name)
            .map(|&slot| (linked.properties[slot as usize].clone(), false));
        let property = instance.or_else(|| {
            let property = &self.static_properties[*linked.statics.get(&name)? as usize];
            let property = Property {
                name,
                visibility: property.visibility,
                set_visibility: property.visibility,
                declaring: property.declaring,
                ty: property.ty,
                readonly: false,
                is_final: property.is_final,
            };
            Some((property, true))
        });
        property.filter(|(property, _)| property.visibility != Visibility::Private)
    }

    fn link_properties(&mut self, class: u32, declaration: &ClassDeclaration) -> Res {
        for property in &declaration.properties {
            let name = self.names[property.name.index()];
            let (value, pending) = match property.default {
                Some(Initializer::Literal(constant)) => {
                    (self.heap.own(self.constants[constant.index()]), None)
                }
                Some(Initializer::Function(function)) => {
                    self.function_scopes[function.index() + 1] = class;
                    (WordVal::UNDEF, Some(function.0 + 1))
                }
                // Without a default an untyped property is null, and a typed
                // one is not initialized.
                None if property.ty.is_none() => (WordVal::NULL, None),
                None => (WordVal::UNDEF, None),
            };
            let readonly = property.is_readonly || declaration.is_readonly;
            let linked = Property {
                name,
                visibility: property.visibility,
                set_visibility: property.set_visibility.unwrap_or(property.visibility),
                declaring: class,
                ty: property.ty,
                readonly,
                // Nobody else could write what `private(set)` protects.
                is_final: property.is_final
                    || property.set_visibility == Some(Visibility::Private)
                        && property.visibility != Visibility::Private,
            };
            if let Some((inherited, is_static)) = self.visible_property(class, name) {
                let statics = (is_static, property.is_static);
                self.check_property_override(&inherited, &linked, statics, declaration.line)?;
            }
            if property.is_static {
                if linked.set_visibility != linked.visibility {
                    self.drop_quietly(value);
                    return self.unsupported("a static property with a visibility for writing");
                }
                let cell = self.heap.reference(value);
                if let Some(ty) = property.ty {
                    self.note_reference_type(cell, ty);
                }
                self.classes[class as usize]
                    .statics
                    .insert(name, self.static_properties.len() as u32);
                self.static_properties.push(StaticProperty {
                    cell,
                    name,
                    declaring: class,
                    visibility: property.visibility,
                    is_final: property.is_final,
                    ty: property.ty,
                    pending,
                });
                continue;
            }
            let target = &mut self.classes[class as usize];
            // A property the parent does not hide from this class keeps its
            // slot, so code of the parent finds it in the same place.
            let replaced =
                target.slots.get(&name).copied().filter(|&slot| {
                    target.properties[slot as usize].visibility != Visibility::Private
                });
            let slot = replaced.unwrap_or(target.properties.len() as u32);
            let mut old = WordVal::UNDEF;
            if replaced.is_some() {
                target.properties[slot as usize] = linked;
                old = std::mem::replace(&mut target.defaults[slot as usize], value);
                target
                    .initializers
                    .retain(|&(initialized, _)| initialized != slot);
            } else {
                target.properties.push(linked);
                target.defaults.push(value);
            }
            target.slots.insert(name, slot);
            if let Some(function) = pending {
                target.initializers.push((slot, function));
                target.flags |= is::UNRESOLVED_DEFAULTS;
            }
            if self.heap.disown(old) {
                self.release_dead(old);
            }
        }
        Ok(())
    }

    /// The class a symbol names, if it is declared.
    pub(super) fn class_of_symbol(&self, symbol: SymbolId) -> Option<u32> {
        let class = self.symbol_classes[symbol.index()].get();
        if class != NONE {
            return Some(class);
        }
        let class = *self.class_names.get(&self.lower_symbols[symbol.index()])?;
        self.symbol_classes[symbol.index()].set(class);
        Some(class)
    }

    /// The class a symbol means in the running function, with `self`,
    /// `parent` and `static`.
    pub(super) fn resolve_class(&mut self, symbol: SymbolId) -> Res<u32> {
        if let Some(class) = self.class_of_symbol(symbol) {
            return Ok(class);
        }
        let name = self.lower_symbols[symbol.index()];
        if let Some(class) = self.relative_class(name)? {
            return Ok(class);
        }
        self.refuse_lacking_class(name)?;
        let written = &self.program.unit.symbols[symbol.index()].written;
        self.throw_error("Error", format!("Class \"{written}\" not found"))
    }

    /// `self`, `parent` and `static` by the lowercase word.
    pub(super) fn relative_class(&mut self, name: WordVal) -> Res<Option<u32>> {
        let (keyword, class) = if name == self.words.self_ {
            ("self", self.scope())
        } else if name == self.words.static_ {
            let frame = self.frame();
            let class = match frame.called_class {
                NONE => self.scope(),
                class => class,
            };
            ("static", class)
        } else if name == self.words.parent {
            let scope = self.scope();
            if scope != NONE && self.classes[scope as usize].parent == NONE {
                return self.throw_error(
                    "Error",
                    "Cannot access \"parent\" when current class scope has no parent".into(),
                );
            }
            let parent = self.classes.get(scope as usize).map_or(NONE, |c| c.parent);
            ("parent", parent)
        } else {
            return Ok(None);
        };
        if class == NONE {
            let message = format!("Cannot access \"{keyword}\" when no class scope is active");
            return self.throw_error("Error", message);
        }
        Ok(Some(class))
    }

    fn refuse_lacking_class(&mut self, lower: WordVal) -> Res {
        let name = self.heap.strings.bytes(lower).to_vec();
        self.refuse_lacking_class_named(&name)
    }

    /// Stops the run when an unknown lowercase name is a class PHP has and
    /// this host does not: any answer about it would be wrong.
    pub(super) fn refuse_lacking_class_named(&mut self, lower: &[u8]) -> Res {
        match std::str::from_utf8(lower) {
            Ok(name) if self.program.host.lacks_class(name) => {
                self.unsupported(&format!("the built-in class {name}"))
            }
            _ => Ok(()),
        }
    }

    /// A class by a name known only now, as in `new $name`.
    pub(super) fn class_by_name(&mut self, name: WordVal) -> Res<u32> {
        let lower = self.heap.strings.bytes(name).to_ascii_lowercase();
        let lower = lower.strip_prefix(b"\\").unwrap_or(&lower);
        if let Some(word) = self.heap.strings.find_interned(lower) {
            if let Some(&class) = self.class_names.get(&word) {
                return Ok(class);
            }
            if let Some(class) = self.relative_class(word)? {
                return Ok(class);
            }
        }
        self.refuse_lacking_class_named(lower)?;
        let written = self.text(name);
        let written = written.strip_prefix('\\').unwrap_or(&written);
        let message = format!("Class \"{written}\" not found");
        self.throw_error("Error", message)
    }

    #[inline(always)]
    pub(super) fn is_subclass(&self, class: u32, of: u32) -> bool {
        class == of || self.classes[class as usize].supers.contains(&of)
    }

    /// Whether code in class `scope` may use a member `declaring` declares.
    pub(super) fn may_access(&self, visibility: Visibility, declaring: u32, scope: u32) -> bool {
        match visibility {
            Visibility::Public => true,
            Visibility::Private => scope == declaring,
            Visibility::Protected => {
                scope != NONE
                    && (self.is_subclass(scope, declaring) || self.is_subclass(declaring, scope))
            }
        }
    }

    pub(super) fn may_call(&self, method: &Method, scope: u32) -> bool {
        let declaring = match method.visibility {
            Visibility::Protected => method.root,
            _ => method.declaring,
        };
        self.may_access(method.visibility, declaring, scope)
    }

    /// A new object with its declared defaults. Its constructor has not run.
    pub(super) fn instantiate(&mut self, class: u32) -> Res<WordVal> {
        let linked = &self.classes[class as usize];
        if linked.flags & (is::INTERFACE | is::ABSTRACT | is::UNRESOLVED_DEFAULTS) != 0 {
            self.prepare_class(class)?;
        }
        let value = self.make_object(class);
        if self.classes[class as usize].is(is::THROWABLE) {
            self.record_origin(value);
        }
        Ok(value)
    }

    /// A new object of a class that was prepared for it.
    pub(super) fn make_object(&mut self, class: u32) -> WordVal {
        let linked = &self.classes[class as usize];
        let handle = self.heap.objects.alloc();
        let object = &mut self.heap.objects.data[handle as usize];
        object.class = class;
        object.flags = 0;
        object.slots.extend_from_slice(&linked.defaults);
        for &default in &linked.defaults {
            self.heap.own(default);
        }
        WordVal::object(handle, linked.magic.destruct.is_some())
    }

    #[cold]
    #[inline(never)]
    fn prepare_class(&mut self, class: u32) -> Res {
        let linked = &self.classes[class as usize];
        let kind = match linked.flags & (is::INTERFACE | is::ABSTRACT) {
            0 => None,
            flags if flags & is::INTERFACE != 0 => Some("interface"),
            _ => Some("abstract class"),
        };
        if let Some(kind) = kind {
            let message = format!("Cannot instantiate {kind} {}", linked.display);
            return self.throw_error("Error", message);
        }
        for (slot, function) in linked.initializers.clone() {
            let value = self.evaluate(function)?;
            let ty = self.classes[class as usize].properties[slot as usize].ty;
            let value = match ty {
                Some(ty) => self.coerce_property(value, ty, class, slot)?,
                None => value,
            };
            self.classes[class as usize].defaults[slot as usize] = value;
        }
        let linked = &mut self.classes[class as usize];
        linked.initializers.clear();
        linked.flags &= !is::UNRESOLVED_DEFAULTS;
        Ok(())
    }

    /// Runs an initializer function: a constant, a default, an attribute.
    pub(super) fn evaluate(&mut self, function: u32) -> Res<WordVal> {
        let scope = self.function_scopes[function as usize];
        self.call_sync(Callee::User(function), WordVal::UNDEF, scope, &[])
    }

    /// `Order::LIMIT`. The value stays the class's.
    pub(super) fn class_constant(&mut self, class: u32, name: WordVal) -> Res<WordVal> {
        let Some(&index) = self.classes[class as usize].constants.get(&name) else {
            let message = format!(
                "Undefined constant {}::{}",
                self.classes[class as usize].display,
                self.text(name)
            );
            return self.throw_error("Error", message);
        };
        let constant = &self.class_constants[index as usize];
        let (declaring, visibility) = (constant.declaring, constant.visibility);
        if visibility != Visibility::Public && !self.may_access(visibility, declaring, self.scope())
        {
            let message = format!(
                "Cannot access {} constant {}::{}",
                visibility_name(visibility),
                self.classes[class as usize].display,
                self.text(name)
            );
            return self.throw_error("Error", message);
        }
        match self.class_constants[index as usize].value {
            ConstantState::Value(value) => Ok(value),
            ConstantState::Computing => {
                let message = format!(
                    "Cannot declare self-referencing constant {}::{}",
                    self.classes[class as usize].display,
                    self.text(name)
                );
                self.throw_error("Error", message)
            }
            ConstantState::Pending(function) => {
                self.class_constants[index as usize].value = ConstantState::Computing;
                match self.evaluate_constant(index, function, name) {
                    Ok(value) => {
                        self.class_constants[index as usize].value = ConstantState::Value(value);
                        Ok(value)
                    }
                    Err(error) => {
                        self.class_constants[index as usize].value =
                            ConstantState::Pending(function);
                        Err(error)
                    }
                }
            }
        }
    }

    /// Runs the initializer of a class constant and checks its type.
    fn evaluate_constant(&mut self, index: u32, function: u32, name: WordVal) -> Res<WordVal> {
        let value = self.evaluate(function)?;
        let constant = &self.class_constants[index as usize];
        let (Some(ty), declaring) = (constant.ty, constant.declaring) else {
            return Ok(value);
        };
        let problem = match self.coerce_in(value, ty, true, declaring)? {
            Ok(value) => return Ok(value),
            Err(value) => value,
        };
        let message = format!(
            "Cannot assign {} to class constant {}::{} of type {}",
            self.type_name(problem),
            self.class_name(declaring),
            self.text(name),
            self.type_display(ty, declaring),
        );
        self.drop_quietly(problem);
        self.throw_error("TypeError", message)
    }

    /// The reference cell of `Order::$count`. It stays the class's.
    pub(super) fn static_property(&mut self, class: u32, name: WordVal) -> Res<u32> {
        let name = self.interned_name(name);
        let Some(&index) = self.classes[class as usize].statics.get(&name) else {
            let message = format!(
                "Access to undeclared static property {}::${}",
                self.classes[class as usize].display,
                self.text(name)
            );
            return self.throw_error("Error", message);
        };
        let property = &self.static_properties[index as usize];
        let (visibility, declaring) = (property.visibility, property.declaring);
        if visibility != Visibility::Public && !self.may_access(visibility, declaring, self.scope())
        {
            let message = format!(
                "Cannot access {} property {}::${}",
                visibility_name(visibility),
                self.classes[class as usize].display,
                self.text(name)
            );
            return self.throw_error("Error", message);
        }
        if let Some(function) = self.static_properties[index as usize].pending.take() {
            let value = self.evaluate(function)?;
            let cell = self.static_properties[index as usize].cell;
            *self.heap.referent_mut(cell) = match self.static_properties[index as usize].ty {
                Some(ty) => self.coerce_member(value, ty, declaring, name)?,
                None => value,
            };
        }
        Ok(index)
    }

    /// The word a property name is in the class tables, or the name itself.
    pub(super) fn interned_name(&self, name: WordVal) -> WordVal {
        if !name.is_rc() {
            return name;
        }
        let bytes = self.heap.strings.bytes(name);
        self.heap.strings.find_interned(&bytes).unwrap_or(name)
    }

    /// `clone $object`.
    pub(super) fn clone_object(&mut self, value: WordVal) -> Res<WordVal> {
        let class = self.heap.object(value).class;
        if self.classes[class as usize].is(is::THROWABLE) {
            let message = format!(
                "Trying to clone an uncloneable object of class {}",
                self.classes[class as usize].display
            );
            return self.throw_error("Error", message);
        }
        let source = self.heap.object(value);
        let value_flags = source.flags;
        let slots = source.slots.clone();
        let mut dynamic = source.dynamic.clone();
        let payload = match &source.payload {
            Payload::None => Payload::None,
            Payload::Closure(closure) => Payload::Closure(closure.clone()),
            Payload::Array(array) => Payload::Array(*array),
            Payload::Host(_) => return self.unsupported("clone of a host object"),
        };
        let mut copied = slots;
        for slot in &mut copied {
            if slot.is_ref() && self.heap.count(*slot) == 1 {
                *slot = self.heap.referent(*slot);
            }
            self.heap.own(*slot);
        }
        if let Some(dynamic) = &mut dynamic {
            self.heap.own_elements(dynamic);
        }
        match &payload {
            Payload::Closure(closure) => {
                self.heap.own(closure.this);
                for &capture in &closure.captures {
                    self.heap.own(capture);
                }
            }
            Payload::Array(array) => {
                self.heap.own(*array);
            }
            _ => {}
        }
        let handle = self.heap.objects.alloc();
        self.heap.objects.data[handle as usize] = WordObject {
            class,
            flags: value_flags & super::heap::OBJECT_UNSET_TYPED,
            slots: copied,
            dynamic,
            payload,
        };
        let copy = WordVal::object(handle, value.has_destructor());
        if let Some(method) = self.classes[class as usize].magic.clone {
            self.heap.object_mut(copy).flags |= super::heap::OBJECT_CLONING;
            let result = self.call_sync(method.callee, copy, class, &[]);
            self.heap.object_mut(copy).flags &= !super::heap::OBJECT_CLONING;
            self.reinitialized.retain(|&(object, _)| object != handle);
            match result {
                Ok(result) => self.release(result)?,
                Err(error) => {
                    self.drop_quietly(copy);
                    return Err(error);
                }
            }
        }
        Ok(copy)
    }

    /// The properties the scope may see, in order: what `foreach` and
    /// `get_object_vars` give. Each value belongs to the result.
    pub(super) fn visible_properties(&mut self, object: WordVal, scope: u32) -> WordArray {
        let mut visible = WordArray::default();
        let class = self.heap.object(object).class;
        for slot in 0..self.heap.object(object).slots.len() {
            let property = &self.classes[class as usize].properties[slot];
            let (name, value) = (property.name, self.heap.object(object).slots[slot]);
            if value.is_undef()
                || self.find_property(class, name, scope) != Found::Slot(slot as u32)
            {
                continue;
            }
            let key = self.heap.strings.key(name);
            visible.has_refs |= value.is_ref();
            visible.insert_new(key, self.heap.own(value));
        }
        if let Some(mut dynamic) = self.heap.object(object).dynamic.clone() {
            visible.has_refs |= dynamic.has_refs;
            self.heap.own_elements(&mut dynamic);
            for (key, value) in dynamic.iter() {
                let hidden = key.as_string().is_some_and(|name| {
                    self.find_property(class, name, scope) != Found::Undeclared
                });
                if hidden {
                    self.drop_quietly(value);
                    if let Some(key) = key.owned() {
                        self.drop_quietly(key);
                    }
                } else {
                    visible.insert_new(key, value);
                }
            }
        }
        visible
    }

    pub(super) fn not_accessible<T>(&mut self, what: &str, class: u32, name: WordVal) -> Res<T> {
        let message = format!(
            "Cannot access {what} property {}::${}",
            self.classes[class as usize].display,
            self.text(name)
        );
        self.throw_error("Error", message)
    }

    /// Stops the program for something this engine does not implement.
    #[cold]
    #[inline(never)]
    pub(super) fn unsupported<T>(&mut self, feature: &str) -> Res<T> {
        self.unsupported_feature
            .get_or_insert_with(|| feature.to_owned());
        Err(Unwind::Unsupported)
    }
}

pub fn visibility_name(visibility: Visibility) -> &'static str {
    match visibility {
        Visibility::Public => "public",
        Visibility::Protected => "protected",
        Visibility::Private => "private",
    }
}
