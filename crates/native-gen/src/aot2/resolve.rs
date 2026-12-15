//! Closed-world answers for the code generator: what a name means, where a
//! property lives, and which bodies a method call can reach.
//!
//! Everything here follows from `ProgramFacts` and PHP's lookup rules. When
//! the facts do not settle a question the answer is `None`, and the generated
//! code asks the runtime.

use std::collections::{BTreeMap, BTreeSet};

use phera_bytecode::facts::{
    AotClassLayout, Assumptions, ClassBound, ClassFlags, ClassRef, DeclUniqueness, FunctionRef,
    MethodFlags, PropFlags, SoundMask, SoundType,
};
use phera_bytecode::{ClassKind, CompiledUnit, Function, SymbolId, TypeId, TypeMask};

use super::{Aot2Config, Aot2Program};

const SEALED: Assumptions = Assumptions::SEALED_NAMES.union(Assumptions::SEALED_HIERARCHY);

/// The most classes one inline class test may list for a target.
const CLASSES_PER_ARM: usize = 4;

/// Program-wide numbers for things each unit numbers from zero: the first
/// number of every unit, unit after unit.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ProgramLayout {
    pub constants: Box<[u32]>,
    pub names: Box<[u32]>,
    pub symbols: Box<[u32]>,
    pub types: Box<[u32]>,
    /// `{main}` of a unit comes first, then `unit.functions`.
    pub functions: Box<[u32]>,
}

impl ProgramLayout {
    fn new(program: &Aot2Program<'_>) -> Self {
        let sums = |count: fn(&CompiledUnit) -> usize| {
            let mut next = 0;
            program
                .units
                .iter()
                .map(|unit| {
                    let first = next;
                    next += count(unit.unit) as u32;
                    first
                })
                .collect()
        };
        Self {
            constants: sums(|unit| unit.constants.len()),
            names: sums(|unit| unit.names.len()),
            symbols: sums(|unit| unit.symbols.len()),
            types: sums(|unit| unit.types.len()),
            functions: sums(|unit| unit.functions.len() + 1),
        }
    }

    pub fn function_id(&self, function: FunctionRef) -> u32 {
        self.functions[function.unit.0 as usize] + function.function
    }
}

/// What an unqualified or qualified function name means.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Callee {
    /// The only declaration; `loaded` when it is known to exist at run time.
    Php {
        function: FunctionRef,
        loaded: bool,
    },
    /// A built-in function, by its lowercase name.
    Native(String),
    Unknown,
}

/// Classes that reach the same method body.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Arm {
    pub classes: Vec<ClassRef>,
    pub target: FunctionRef,
}

/// The bodies an instance method call can reach.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(super) struct MethodTargets {
    pub arms: Vec<Arm>,
    /// The receiver is proven to be of one of the listed classes.
    pub exhaustive: bool,
}

/// What `new` calls after it made the object.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Constructor {
    None,
    Body(FunctionRef),
    Unknown,
}

/// A declared property slot that is safe to address by number.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Slot {
    pub index: u32,
    pub flags: PropFlags,
    pub ty: SoundType,
    /// A new object has a value in it, so a missing one is rare.
    pub has_default: bool,
}

pub(super) struct World<'a> {
    pub program: &'a Aot2Program<'a>,
    pub layout: ProgramLayout,
    /// The class that declares a method, and the method's flags.
    owners: BTreeMap<FunctionRef, (ClassRef, MethodFlags)>,
    /// One body for every class that uses the trait, so it has no class.
    trait_methods: BTreeSet<FunctionRef>,
    /// The runtime's native table, by name.
    natives: BTreeMap<&'a str, u32>,
    sealed: bool,
}

impl<'a> World<'a> {
    pub fn new(program: &'a Aot2Program<'a>, config: &'a Aot2Config) -> Self {
        let mut owners = BTreeMap::new();
        let mut trait_methods = BTreeSet::new();
        for (index, class) in program.facts.classes.iter().enumerate() {
            if !is_unique(class) {
                continue;
            }
            let is_trait = class.kind == ClassKind::Trait;
            for method in &class.methods {
                if is_trait {
                    trait_methods.insert(method.function);
                    continue;
                }
                owners.insert(method.function, (ClassRef(index as u32), method.flags));
            }
        }
        Self {
            layout: ProgramLayout::new(program),
            natives: config
                .natives
                .iter()
                .enumerate()
                .map(|(id, native)| (native.name.as_str(), id as u32))
                .collect(),
            owners,
            trait_methods,
            sealed: program.facts.audit.holds.contains(SEALED),
            program,
        }
    }

    pub fn class(&self, class: ClassRef) -> &'a AotClassLayout {
        &self.program.facts.classes[class.0 as usize]
    }

    pub fn function(&self, function: FunctionRef) -> Option<(&'a CompiledUnit, &'a Function)> {
        let unit = self.program.units.get(function.unit.0 as usize)?.unit;
        match function.function.checked_sub(1) {
            None => Some((unit, &unit.main)),
            Some(index) => unit.functions.get(index as usize).map(|f| (unit, f)),
        }
    }

    pub fn owner(&self, function: FunctionRef) -> Option<(ClassRef, MethodFlags)> {
        self.owners.get(&function).copied()
    }

    pub fn is_trait_method(&self, function: FunctionRef) -> bool {
        self.trait_methods.contains(&function)
    }

    pub fn is_static(&self, function: FunctionRef) -> bool {
        self.owner(function)
            .is_some_and(|(_, flags)| flags.contains(MethodFlags::STATIC))
    }

    /// The one class `name` can mean at run time.
    pub fn named_class(&self, name: &str) -> Option<ClassRef> {
        if !self.sealed {
            return None;
        }
        let name = name.trim_start_matches('\\').to_ascii_lowercase();
        let classes = &self.program.facts.classes;
        let index = classes
            .binary_search_by(|class| class.name.as_ref().cmp(name.as_str()))
            .ok()?;
        is_unique(&classes[index]).then_some(ClassRef(index as u32))
    }

    /// Whether no class extends `class`.
    fn is_final(&self, class: ClassRef) -> bool {
        let flags = self.class(class).flags;
        self.sealed
            && (flags.contains(ClassFlags::FINAL) || flags.contains(ClassFlags::EFFECTIVELY_FINAL))
    }

    /// Objects of `class` or of a class below it.
    pub fn instance_type(&self, class: ClassRef) -> SoundType {
        if self.is_final(class) {
            SoundType::exact_class(class)
        } else {
            SoundType::within_class(class)
        }
    }

    /// `$this` in a method of `class`.
    pub fn this_type(&self, class: Option<ClassRef>) -> SoundType {
        match class {
            Some(class) if self.sealed => self.instance_type(class),
            _ => SoundType {
                mask: SoundMask::OBJECT,
                class: ClassBound::Any,
            },
        }
    }

    /// The class a name in a declared type of `scope` means, or one above it
    /// for `static`.
    pub fn type_class(&self, name: &str, scope: Option<ClassRef>) -> Option<ClassRef> {
        match name {
            "self" | "static" => scope,
            "parent" => self.class(scope?).parent,
            _ => self.named_class(name),
        }
    }

    /// The values a declared type admits; unknown when it has a part this
    /// cannot express (`callable`, an intersection). `scope` is the class it
    /// is written in.
    pub fn declared(
        &self,
        unit: &CompiledUnit,
        id: Option<TypeId>,
        scope: Option<ClassRef>,
    ) -> SoundType {
        let any = SoundType {
            mask: SoundMask(SoundMask::UNKNOWN.0 & !SoundMask::UNDEF.0),
            class: ClassBound::Any,
        };
        let Some(ty) = id.and_then(|id| unit.types.get(id.index())) else {
            return any;
        };
        if ty.mask.0 & !TypeMask::MIXED.0 != 0 {
            return any;
        }
        if ty.intersection {
            return SoundType {
                mask: SoundMask::OBJECT.union(SoundMask(ty.mask.0)),
                class: ClassBound::Any,
            };
        }
        let mut result = SoundType {
            mask: SoundMask(ty.mask.0),
            class: ClassBound::Any,
        };
        for name in &ty.classes {
            let class = unit
                .names
                .get(name.index())
                .and_then(|name| self.type_class(name, scope))
                .map_or(
                    SoundType {
                        mask: SoundMask::OBJECT,
                        class: ClassBound::Any,
                    },
                    |class| self.instance_type(class),
                );
            result = result.union(class);
        }
        if result.mask == SoundMask::NONE {
            any
        } else {
            result
        }
    }

    /// [`Self::declared`] for a type in the signature of `function`.
    pub fn declared_in(&self, function: FunctionRef, id: Option<TypeId>) -> SoundType {
        let unit = self.program.units[function.unit.0 as usize].unit;
        let scope = self.owner(function).map(|(class, _)| class);
        self.declared(unit, id, scope)
    }

    /// Whether `class` is certainly `base` or below it. The ancestors in the
    /// facts are exact only when every class on the way is declared once.
    pub fn derives(&self, class: ClassRef, base: ClassRef) -> bool {
        let certain = |at: ClassRef| is_unique(self.class(at));
        class == base
            || self.class(class).ancestors.contains(&base)
                && certain(class)
                && self
                    .class(class)
                    .ancestors
                    .iter()
                    .all(|&at| !self.class(at).ancestors.contains(&base) || certain(at))
    }

    pub fn callee(&self, unit: usize, symbol: SymbolId) -> Callee {
        let Some(symbol) = self.program.units[unit].unit.symbols.get(symbol.index()) else {
            return Callee::Unknown;
        };
        let find = |name: &str| {
            let functions = &self.program.facts.functions;
            functions
                .binary_search_by(|(declared, ..)| declared.as_ref().cmp(name))
                .ok()
                .map(|index| (&functions[index].1, functions[index].2))
        };
        for name in std::iter::once(&symbol.name).chain(&symbol.fallback) {
            let name = name.to_ascii_lowercase();
            match find(&name) {
                Some((
                    DeclUniqueness::Unique {
                        unit: home,
                        hoisted,
                    },
                    function,
                )) => {
                    return Callee::Php {
                        function,
                        loaded: *hoisted && home.0 as usize == unit,
                    };
                }
                Some((DeclUniqueness::Native, _)) => return Callee::Native(name),
                Some(_) => return Callee::Unknown,
                // No declaration anywhere: built in, or the next name.
                None if name.contains('\\') => {}
                None => return Callee::Native(name),
            }
            if !self.sealed {
                return Callee::Unknown;
            }
        }
        Callee::Unknown
    }

    /// What calling `name` on an object of exactly `class` runs, from code in
    /// `scope`.
    pub fn method(
        &self,
        class: ClassRef,
        name: &str,
        scope: Option<ClassRef>,
    ) -> Option<(FunctionRef, MethodFlags)> {
        let own = |class: ClassRef| {
            let layout = self.class(class);
            // Without this flag a trait may add or replace methods.
            if !layout.flags.contains(ClassFlags::LAYOUT_EXACT) {
                return None;
            }
            Some(
                layout
                    .methods
                    .binary_search_by(|method| method.name.as_ref().cmp(name))
                    .ok()
                    .map(|index| &layout.methods[index]),
            )
        };
        // A private method of the calling class wins over an override.
        if let Some(scope) = scope
            && (class == scope || self.class(class).ancestors.contains(&scope))
            && let Some(method) = own(scope)?
            && method.flags.contains(MethodFlags::PRIVATE)
        {
            return self
                .derives(class, scope)
                .then_some((method.function, method.flags));
        }
        let mut at = class;
        loop {
            if let Some(method) = own(at)? {
                let flags = method.flags;
                let visible = flags.contains(MethodFlags::PUBLIC)
                    || flags.contains(MethodFlags::PRIVATE) && scope == Some(at)
                    || flags.contains(MethodFlags::PROTECTED)
                        && scope.is_some_and(|s| self.derives(s, at) || self.derives(at, s));
                return (visible && !flags.contains(MethodFlags::ABSTRACT))
                    .then_some((method.function, flags));
            }
            at = self.class(at).parent?;
        }
    }

    /// A native's number in the runtime's table, by its lowercase name.
    pub fn native(&self, name: &str) -> Option<u32> {
        self.natives.get(name).copied()
    }

    pub fn constructor(&self, class: ClassRef, scope: Option<ClassRef>) -> Constructor {
        if let Some((function, _)) = self.method(class, "__construct", scope) {
            return Constructor::Body(function);
        }
        let mut at = Some(class);
        while let Some(class) = at {
            let layout = self.class(class);
            let declares = layout
                .methods
                .iter()
                .any(|method| method.name.as_ref() == "__construct");
            if declares || !layout.flags.contains(ClassFlags::LAYOUT_EXACT) {
                return Constructor::Unknown;
            }
            at = layout.parent;
        }
        Constructor::None
    }

    /// The bodies `$receiver->name()` can reach.
    pub fn method_targets(
        &self,
        receiver: SoundType,
        name: &str,
        scope: Option<ClassRef>,
    ) -> MethodTargets {
        if !self.sealed || !receiver.mask.intersects(SoundMask::OBJECT) {
            return MethodTargets::default();
        }
        let name = name.to_ascii_lowercase();
        let all;
        let (classes, bounded): (Vec<ClassRef>, bool) = match receiver.class {
            ClassBound::Exact(class) => (vec![class], true),
            ClassBound::Within(class) => {
                let below = self.program.facts.descendants_of(class);
                (
                    std::iter::once(class)
                        .chain(below.iter().copied())
                        .collect(),
                    true,
                )
            }
            // Nothing is known about the class. The method name still limits
            // it: test for the few classes that have such a method.
            ClassBound::Any => {
                all = self.program.facts.classes.len() as u32;
                ((0..all).map(ClassRef).collect(), false)
            }
        };
        let mut targets = MethodTargets {
            arms: Vec::new(),
            exhaustive: bounded && receiver.mask == SoundMask::OBJECT,
        };
        for class in classes {
            let layout = self.class(class);
            let instantiable = matches!(layout.kind, ClassKind::Class | ClassKind::Anonymous)
                && !layout.flags.contains(ClassFlags::ABSTRACT);
            if !instantiable {
                // An enum case is an object whose class this does not model.
                targets.exhaustive &= layout.kind != ClassKind::Enum;
                continue;
            }
            let found = is_unique(layout)
                .then(|| self.method(class, &name, scope))
                .flatten();
            match found {
                Some((target, flags)) if !flags.contains(MethodFlags::STATIC) => {
                    match targets.arms.iter_mut().find(|arm| arm.target == target) {
                        Some(arm) => arm.classes.push(class),
                        None => targets.arms.push(Arm {
                            classes: vec![class],
                            target,
                        }),
                    }
                }
                _ => targets.exhaustive = false,
            }
        }
        // One target needs no test, however many classes share it.
        if targets.exhaustive && targets.arms.len() == 1 {
            return targets;
        }
        if targets.arms.len() > 2
            || targets
                .arms
                .iter()
                .any(|arm| arm.classes.len() > CLASSES_PER_ARM)
        {
            return MethodTargets::default();
        }
        targets
    }

    /// Where `$object->name` is stored, read from code in `scope`.
    ///
    /// A subclass keeps its parent's slots at the same numbers, so the layout
    /// of `class` also serves objects below it, as long as none of them
    /// redeclares properties.
    pub fn property(&self, object: SoundType, name: &str, scope: Option<ClassRef>) -> Option<Slot> {
        if !self.sealed || object.mask != SoundMask::OBJECT {
            return None;
        }
        let (class, below) = match object.class {
            ClassBound::Exact(class) => (class, &[][..]),
            ClassBound::Within(class) => (class, self.program.facts.descendants_of(class)),
            ClassBound::Any => return None,
        };
        let exact = |class: &ClassRef| self.class(*class).flags.contains(ClassFlags::LAYOUT_EXACT);
        if !exact(&class) {
            return None;
        }
        let (index, slot) = self
            .class(class)
            .slots
            .iter()
            .enumerate()
            .find(|(_, slot)| slot.key.rsplit(|&byte| byte == 0).next() == Some(name.as_bytes()))?;
        let flags = slot.flags;
        let visible = flags.contains(PropFlags::PUBLIC)
            || scope == Some(slot.declaring)
            || flags.contains(PropFlags::PROTECTED)
                && scope.is_some_and(|scope| self.derives(scope, slot.declaring));
        let stable = flags.contains(PropFlags::PRIVATE) || below.iter().all(exact);
        (visible && stable && !flags.contains(PropFlags::HAS_HOOKS)).then_some(Slot {
            index: index as u32,
            flags,
            ty: slot.ty,
            has_default: self.has_default(slot.declaring, name),
        })
    }

    fn has_default(&self, class: ClassRef, name: &str) -> bool {
        let layout = self.class(class);
        let DeclUniqueness::Unique { unit, .. } = layout.decl else {
            return false;
        };
        let Some(unit) = self.program.units.get(unit.0 as usize) else {
            return false;
        };
        unit.unit
            .classes
            .iter()
            .filter(|class| class.name.eq_ignore_ascii_case(&layout.name))
            .flat_map(|class| &class.properties)
            .any(|property| {
                unit.unit
                    .names
                    .get(property.name.index())
                    .map(String::as_str)
                    == Some(name)
                    && (property.default.is_some() || property.ty.is_none())
            })
    }

    /// Whether every value of type `value` passes the declared type `id`
    /// unchanged. `false` also when the facts cannot tell.
    pub fn admits(
        &self,
        unit: &CompiledUnit,
        id: Option<TypeId>,
        scope: Option<ClassRef>,
        value: SoundType,
    ) -> bool {
        let Some(id) = id else { return true };
        let Some(ty) = unit.types.get(id.index()) else {
            return false;
        };
        let kinds = SoundMask(ty.mask.0 & TypeMask::MIXED.0);
        if kinds.contains(value.mask) {
            return true;
        }
        let objects = SoundMask(value.mask.0 & !kinds.0) == SoundMask::OBJECT;
        let (ClassBound::Exact(class) | ClassBound::Within(class)) = value.class else {
            return false;
        };
        let passes = |name: &phera_bytecode::NameId| {
            unit.names
                .get(name.index())
                // `static` can be any class below `self`.
                .filter(|name| *name != "static" || scope.is_some_and(|at| self.is_final(at)))
                .and_then(|name| self.type_class(name, scope))
                .is_some_and(|base| self.derives(class, base))
        };
        objects
            && !ty.classes.is_empty()
            && if ty.intersection {
                ty.classes.iter().all(passes)
            } else {
                ty.classes.iter().any(passes)
            }
    }
}

fn is_unique(class: &AotClassLayout) -> bool {
    matches!(class.decl, DeclUniqueness::Unique { .. })
}
