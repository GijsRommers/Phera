//! The classes of the program as the VM links them.
//!
//! ```php
//! trait Casts { private array $casts = []; function cast($v) { ... } }
//! class Model { public $id; use Casts; }      // slots: id, \0Model\0casts
//! class Post extends Model { public $text; }  // then: text
//! ```
//!
//! A subclass keeps its parent's slots, a redeclaration keeps the parent's
//! place, and what a trait declares belongs to the class that uses it. The VM
//! compares the slots with its own when it loads a class.
//!
//! A trait method runs with the using class as `self`, so it gets a *copy*
//! per class: `Model::cast` above is a function of its own, with the
//! instructions of `Casts::cast`. Copies are numbered after every function
//! of the program, as a unit of their own.

use std::collections::BTreeMap;

use phera_bytecode::facts::{
    ClassRef, DeclUniqueness, FunctionRef, MethodFlags, PropFlags, UnitRef,
};
use phera_bytecode::{
    ClassDeclaration, ClassKind, CompiledUnit, Instruction as I, TraitAdaptation, TypeId, TypeMask,
    Visibility,
};

use super::Aot2Program;

/// A method of a class itself: declared there or taken from a trait.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Method {
    /// Lowercase.
    pub name: Box<str>,
    /// For a trait method its copy for this class, or, inside another trait,
    /// the original.
    pub function: FunctionRef,
    pub flags: MethodFlags,
}

/// One instance property.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct PropertySlot {
    /// The storage key: `name`, `\0*\0name` or `\0Class\0name`.
    pub key: Box<[u8]>,
    pub declaring: ClassRef,
    pub flags: PropFlags,
    /// The unit its type is written in, and the type.
    pub ty: (u32, Option<TypeId>),
    /// A new object has a value in it.
    pub has_default: bool,
}

impl PropertySlot {
    pub fn name(&self) -> &[u8] {
        let after = self.key.iter().rposition(|&byte| byte == 0);
        &self.key[after.map_or(0, |at| at + 1)..]
    }
}

#[derive(Debug, Clone, Default)]
pub(super) struct Linked {
    /// Sorted by name.
    pub methods: Vec<Method>,
    /// `methods` is complete: every trait it uses is known.
    pub is_complete: bool,
    /// The class extends something outside the program.
    pub foreign_parent: bool,
    /// `None` when they are not known, or one has hooks.
    pub slots: Option<Vec<PropertySlot>>,
    /// The constants a name can reach, unless a trait or an ancestor that
    /// is not known might bring another one of that name.
    pub constants: BTreeMap<Box<str>, ClassConstant>,
}

/// A constant of a class.
#[derive(Debug, Clone, Copy)]
pub(super) struct ClassConstant {
    /// Where it is declared.
    pub class: ClassRef,
    pub visibility: Visibility,
    /// What it is a name for, if it is no expression.
    pub literal: Option<Literal>,
}

/// The instruction that loads a literal, in code of this file.
#[derive(Debug, Clone, Copy)]
pub(super) struct Literal {
    pub unit: UnitRef,
    pub load: I,
}

impl Linked {
    pub fn method(&self, name: &str) -> Option<&Method> {
        let found = self.methods.binary_search_by(|m| m.name.as_ref().cmp(name));
        found.ok().map(|index| &self.methods[index])
    }
}

/// A trait method in a class that uses the trait.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct TraitCopy {
    pub source: FunctionRef,
    pub class: ClassRef,
}

/// By dense class number. A class that is declared more than once, or not in
/// the program, has an empty row.
#[derive(Debug, Default)]
pub(super) struct Classes {
    pub linked: Vec<Linked>,
    pub copies: Vec<TraitCopy>,
}

/// What linking one class needs from the declaration.
#[derive(Clone, Copy)]
struct Declared<'a> {
    unit: u32,
    code: &'a CompiledUnit,
    class: &'a ClassDeclaration,
}

struct Linker<'a> {
    program: &'a Aot2Program<'a>,
    declared: Vec<Option<Declared<'a>>>,
    done: Vec<Option<Linked>>,
    copies: Vec<TraitCopy>,
}

impl Classes {
    pub fn link(program: &Aot2Program<'_>) -> Self {
        let classes = &program.facts.classes;
        let mut declared = vec![None; classes.len()];
        for (unit, code) in (0..).zip(&program.units) {
            for (class, &ClassRef(id)) in code.unit.classes.iter().zip(&code.facts.classes) {
                let home = &classes[id as usize].decl;
                if matches!(home, DeclUniqueness::Unique { unit: at, .. } if at.0 == unit) {
                    declared[id as usize] = Some(Declared {
                        unit,
                        code: code.unit,
                        class,
                    });
                }
            }
        }
        let mut linker = Linker {
            program,
            done: vec![None; declared.len()],
            declared,
            copies: Vec::new(),
        };
        for class in 0..classes.len() as u32 {
            linker.link(ClassRef(class));
        }
        Self {
            linked: linker
                .done
                .into_iter()
                .map(Option::unwrap_or_default)
                .collect(),
            copies: linker.copies,
        }
    }

    pub fn class(&self, class: ClassRef) -> &Linked {
        &self.linked[class.0 as usize]
    }
}

impl Linker<'_> {
    fn link(&mut self, class: ClassRef) -> Linked {
        let index = class.0 as usize;
        if let Some(linked) = &self.done[index] {
            return linked.clone();
        }
        // What a class that inherits from itself finds.
        self.done[index] = Some(Linked::default());
        let Some(declared) = self.declared[index] else {
            return Linked::default();
        };
        let linked = self.link_declared(class, declared);
        self.done[index] = Some(linked.clone());
        linked
    }

    fn named(&self, name: &str) -> Option<ClassRef> {
        let name = name.trim_start_matches('\\').to_ascii_lowercase();
        let classes = &self.program.facts.classes;
        let found = classes.binary_search_by(|class| class.name.as_ref().cmp(name.as_str()));
        let index = found.ok()?;
        self.declared[index].map(|_| ClassRef(index as u32))
    }

    fn link_declared(&mut self, class: ClassRef, at: Declared<'_>) -> Linked {
        let parent = at
            .class
            .parent
            .map(|symbol| self.named(&at.code.symbols[symbol.index()].name));
        let traits: Vec<Option<ClassRef>> = at
            .class
            .traits
            .iter()
            .flat_map(|used| &used.names)
            .map(|name| self.named(name))
            .collect();
        let is_complete = traits.iter().all(Option::is_some);
        let traits: Vec<(ClassRef, Linked)> = traits
            .into_iter()
            .flatten()
            .map(|id| (id, self.link(id)))
            .collect();
        let is_complete = is_complete && traits.iter().all(|(_, used)| used.is_complete);
        let mut methods = own_methods(at);
        if is_complete {
            self.add_trait_methods(class, at, &traits, &mut methods);
        }
        methods.sort_by(|a, b| a.name.cmp(&b.name));
        let constants = self.constants(class, at, parent, &traits, is_complete);
        let inherited = match parent {
            None => Some(Vec::new()),
            Some(Some(parent)) => self.link(parent).slots,
            Some(None) => None,
        };
        Linked {
            methods,
            is_complete,
            foreign_parent: parent == Some(None),
            constants,
            slots: inherited
                .filter(|_| is_complete && at.class.kind != ClassKind::Enum)
                .and_then(|slots| property_slots(class, at, slots, &traits)),
        }
    }

    fn constants(
        &mut self,
        class: ClassRef,
        at: Declared<'_>,
        parent: Option<Option<ClassRef>>,
        traits: &[(ClassRef, Linked)],
        is_complete: bool,
    ) -> BTreeMap<Box<str>, ClassConstant> {
        let mut constants = BTreeMap::new();
        for constant in &at.class.constants {
            let found = ClassConstant {
                class,
                visibility: constant.visibility,
                literal: literal_of(at, constant),
            };
            constants.insert((*at.code.names[constant.name.index()]).into(), found);
        }
        if !is_complete {
            return constants;
        }
        for (name, constant) in traits.iter().flat_map(|(_, used)| &used.constants) {
            // The class that uses the trait declares it.
            let found = ClassConstant { class, ..*constant };
            constants.entry(name.clone()).or_insert(found);
        }
        let interfaces = at.class.interfaces.iter();
        let interfaces = interfaces.map(|symbol| self.named(&at.code.symbols[symbol.index()].name));
        for ancestor in parent.into_iter().chain(interfaces).collect::<Vec<_>>() {
            let Some(ancestor) = ancestor else {
                break;
            };
            for (name, constant) in self.link(ancestor).constants {
                if constant.visibility != Visibility::Private {
                    constants.entry(name).or_insert(constant);
                }
            }
        }
        constants
    }

    fn add_trait_methods(
        &mut self,
        class: ClassRef,
        at: Declared<'_>,
        traits: &[(ClassRef, Linked)],
        methods: &mut Vec<Method>,
    ) {
        let rules = Rules::new(self, at.class, traits);
        let own = methods.len();
        for &(provider, ref used) in traits {
            for method in &used.methods {
                let mut add = |name: &str, flags: MethodFlags| {
                    // A requirement; whatever meets it is a method already.
                    if flags.contains(MethodFlags::ABSTRACT)
                        || methods[..own].iter().any(|m| m.name.as_ref() == name)
                    {
                        return;
                    }
                    // Two traits can bring the same method of a third.
                    if methods.iter().all(|method| method.name.as_ref() != name) {
                        methods.push(Method {
                            name: name.into(),
                            function: method.function,
                            flags,
                        });
                    }
                };
                let mut flags = method.flags;
                for alias in rules.aliases(provider, &method.name) {
                    let changed = alias.apply(method.flags);
                    match &alias.name {
                        Some(name) => add(name, changed),
                        None => flags = alias.apply(flags),
                    }
                }
                if !rules.excludes(provider, &method.name) {
                    add(&method.name, flags);
                }
            }
        }
        if at.class.kind == ClassKind::Trait {
            return;
        }
        let mut uses: BTreeMap<FunctionRef, u32> = BTreeMap::new();
        for method in &methods[own..] {
            *uses.entry(method.function).or_default() += 1;
        }
        for method in &mut methods[own..] {
            // `use T { a as b; }` has two copies of one method, which the VM
            // cannot tell apart by their source.
            if uses[&method.function] == 1 {
                let copy = TraitCopy {
                    source: method.function,
                    class,
                };
                method.function = FunctionRef {
                    unit: phera_bytecode::facts::UnitRef(self.program.units.len() as u32),
                    function: self.copies.len() as u32,
                };
                self.copies.push(copy);
            }
        }
    }
}

/// `const LIMIT = 10;`: reading it runs nothing and says nothing.
fn literal_of(at: Declared<'_>, constant: &phera_bytecode::ClassConstant) -> Option<Literal> {
    use phera_bytecode::Constant;
    let body = at.code.functions.get(constant.initializer.index())?;
    let [load, I::Return { src }] = body.instructions[..] else {
        return None;
    };
    let (dst, is_int) = match load {
        I::LoadInt { dst, .. } => (dst, true),
        I::LoadBool { dst, .. } | I::LoadNull { dst } => (dst, false),
        I::LoadConst { dst, constant, .. } => {
            let value = at.code.constants.get(constant.index())?;
            (dst, matches!(value, Constant::Int(_)))
        }
        _ => return None,
    };
    // `const float RATIO = 1;` is a float.
    let ty = constant.ty.and_then(|ty| at.code.types.get(ty.index()));
    let is_changed = is_int && ty.is_some_and(|ty| !ty.mask.intersects(TypeMask::INT));
    let is_plain = dst == src && !is_changed && constant.metadata.attributes.is_empty();
    let unit = UnitRef(at.unit);
    is_plain.then_some(Literal { unit, load })
}

fn own_methods(at: Declared<'_>) -> Vec<Method> {
    let methods = at.class.methods.iter();
    methods
        .map(|method| {
            let mut flags = visibility_flag(method.visibility);
            for (is_set, flag) in [
                (method.is_static, MethodFlags::STATIC),
                (method.is_abstract, MethodFlags::ABSTRACT),
                (method.is_final, MethodFlags::FINAL),
            ] {
                if is_set {
                    flags = flags.union(flag);
                }
            }
            Method {
                name: at.code.names[method.name.index()]
                    .to_ascii_lowercase()
                    .into(),
                function: FunctionRef {
                    unit: phera_bytecode::facts::UnitRef(at.unit),
                    function: method.function.0 + 1,
                },
                flags,
            }
        })
        .collect()
}

const fn visibility_flag(visibility: Visibility) -> MethodFlags {
    match visibility {
        Visibility::Public => MethodFlags::PUBLIC,
        Visibility::Protected => MethodFlags::PROTECTED,
        Visibility::Private => MethodFlags::PRIVATE,
    }
}

/// `use A, B { A::run insteadof B; B::run as protected other; }`
#[derive(Default)]
struct Rules {
    excluded: Vec<(ClassRef, String)>,
    aliases: Vec<Alias>,
}

struct Alias {
    provider: ClassRef,
    method: String,
    /// The lowercase second name, if it gives one.
    name: Option<String>,
    visibility: Option<Visibility>,
    is_final: bool,
}

impl Alias {
    fn apply(&self, flags: MethodFlags) -> MethodFlags {
        const VISIBILITY: u8 =
            MethodFlags::PUBLIC.0 | MethodFlags::PROTECTED.0 | MethodFlags::PRIVATE.0;
        let mut flags = flags;
        if let Some(visibility) = self.visibility {
            flags = MethodFlags(flags.0 & !VISIBILITY).union(visibility_flag(visibility));
        }
        if self.is_final {
            flags = flags.union(MethodFlags::FINAL);
        }
        flags
    }
}

impl Rules {
    fn new(linker: &Linker<'_>, class: &ClassDeclaration, traits: &[(ClassRef, Linked)]) -> Self {
        let mut rules = Self::default();
        for rule in class.traits.iter().flat_map(|used| &used.adaptations) {
            match rule {
                TraitAdaptation::Precedence {
                    method, instead_of, ..
                } => {
                    let others = instead_of.iter().filter_map(|name| linker.named(name));
                    rules
                        .excluded
                        .extend(others.map(|other| (other, method.to_ascii_lowercase())));
                }
                TraitAdaptation::Alias {
                    trait_name,
                    method,
                    alias,
                    visibility,
                    is_final,
                } => {
                    let method = method.to_ascii_lowercase();
                    let provider = match trait_name {
                        Some(name) => linker.named(name),
                        None => traits
                            .iter()
                            .find(|(_, used)| used.method(&method).is_some())
                            .map(|&(provider, _)| provider),
                    };
                    rules.aliases.extend(provider.map(|provider| Alias {
                        provider,
                        method,
                        name: alias.as_ref().map(|name| name.to_ascii_lowercase()),
                        visibility: *visibility,
                        is_final: *is_final,
                    }));
                }
            }
        }
        rules
    }

    fn excludes(&self, provider: ClassRef, method: &str) -> bool {
        let mut excluded = self.excluded.iter();
        excluded.any(|(from, name)| *from == provider && name == method)
    }

    fn aliases<'a>(
        &'a self,
        provider: ClassRef,
        method: &'a str,
    ) -> impl Iterator<Item = &'a Alias> {
        let aliases = self.aliases.iter();
        aliases.filter(move |alias| alias.provider == provider && alias.method == method)
    }
}

fn storage_key(visibility: Visibility, class: &str, name: &str) -> Box<[u8]> {
    match visibility {
        Visibility::Public => name.as_bytes().into(),
        Visibility::Protected => format!("\0*\0{name}").into_bytes().into(),
        Visibility::Private => format!("\0{class}\0{name}").into_bytes().into(),
    }
}

fn property_slots(
    class: ClassRef,
    at: Declared<'_>,
    mut slots: Vec<PropertySlot>,
    traits: &[(ClassRef, Linked)],
) -> Option<Vec<PropertySlot>> {
    let is_private = |slot: &PropertySlot| slot.flags.contains(PropFlags::PRIVATE);
    for property in at.class.properties.iter().filter(|p| !p.is_static) {
        if property.hooks.is_some() || slots.len() >= usize::from(u16::MAX) {
            return None;
        }
        let name = at.code.names.get(property.name.index())?;
        let mut flags = match property.visibility {
            Visibility::Public => PropFlags::PUBLIC,
            Visibility::Protected => PropFlags::PROTECTED,
            Visibility::Private => PropFlags::PRIVATE,
        };
        for (is_set, flag) in [
            (property.ty.is_some(), PropFlags::TYPED),
            (
                property.is_readonly || at.class.is_readonly,
                PropFlags::READONLY,
            ),
            (property.set_visibility.is_some(), PropFlags::SET_RESTRICTED),
        ] {
            if is_set {
                flags = flags.union(flag);
            }
        }
        let slot = PropertySlot {
            key: storage_key(property.visibility, &at.class.name, name),
            declaring: class,
            flags,
            ty: (at.unit, property.ty),
            has_default: property.default.is_some() || property.ty.is_none(),
        };
        let inherited = slots.iter_mut().find(|other| {
            other.key == slot.key
                || other.name() == name.as_bytes() && !is_private(other) && !is_private(&slot)
        });
        match inherited {
            Some(inherited) => *inherited = slot,
            None => slots.push(slot),
        }
    }
    for (_, used) in traits {
        for property in used.slots.as_ref()? {
            let is_ours =
                |slot: &PropertySlot| slot.declaring == class && slot.name() == property.name();
            if slots.iter().any(is_ours) {
                continue;
            }
            let mut slot = property.clone();
            slot.declaring = class;
            if is_private(property) {
                let name = std::str::from_utf8(property.name()).ok()?;
                slot.key = storage_key(Visibility::Private, &at.class.name, name);
            }
            match slots.iter_mut().find(|other| other.key == slot.key) {
                Some(inherited) => *inherited = slot,
                None => slots.push(slot),
            }
        }
    }
    Some(slots)
}
