//! Closed-world answers for the code generator: what a name means, where a
//! property lives, and which bodies a method call can reach.
//!
//! Everything here follows from `ProgramFacts` and PHP's lookup rules. When
//! the facts do not settle a question the answer is `None`, and the generated
//! code asks the runtime.

use std::collections::{BTreeMap, BTreeSet};

use phera_bytecode::facts::{
    AotClassLayout, Assumptions, ClassBound, ClassFlags, ClassRef, DeclUniqueness,
    FunctionBuildFacts, FunctionRef, MethodFlags, PropFlags, SoundMask, SoundType, UnitRef,
};
use phera_bytecode::{
    CaptureKind, ClassKind, ClosureBinding, CompiledUnit, Function, FunctionId, Instruction as I,
    SymbolId, TypeId, TypeMask, Visibility,
};

use phera_vm::aot2::fallback_sites;

use super::classes::{Classes, Linked, Literal, PropertySlot, TraitCopy};
use super::guesses::Guesses;
use super::{Aot2Config, Aot2Program};

/// The most classes one inline class test may list for a target. Hot
/// polymorphic sites — a container's getters called on every subclass — list
/// them all in one arm rather than falling back to the runtime's lookup.
pub(super) const CLASSES_PER_ARM: usize = 16;
/// The most bodies one call goes to directly.
const ARMS: usize = 3;

/// Program-wide numbers for things each unit numbers from zero: the first
/// number of every unit, unit after unit, and the total behind them.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ProgramLayout {
    pub constants: Box<[u32]>,
    pub names: Box<[u32]>,
    pub symbols: Box<[u32]>,
    pub types: Box<[u32]>,
    /// `{main}` of a unit comes first, then `unit.functions`. The copies of
    /// trait methods follow the last unit's.
    pub functions: Box<[u32]>,
    /// The unit's [`fallback_sites`].
    pub sites: Box<[u32]>,
    /// The same for each copy of a trait method, after the units' own.
    pub copy_sites: Box<[u32]>,
}

impl ProgramLayout {
    /// The operands of files with a function among `used` get numbers, and
    /// the constants of `quoted` files, as no other code mentions any.
    /// `None`: all of them.
    pub(super) fn new(
        program: &Aot2Program<'_>,
        copies: &[TraitCopy],
        used: Option<(&BTreeSet<FunctionRef>, &BTreeSet<UnitRef>)>,
    ) -> Self {
        let (used, quoted) = used.unzip();
        let copy_unit = UnitRef(program.units.len() as u32);
        let units = used.map(|used| -> BTreeSet<UnitRef> {
            let source = |function: &FunctionRef| match function.unit == copy_unit {
                true => copies[function.function as usize].source.unit,
                false => function.unit,
            };
            used.iter().map(source).collect()
        });
        let is_used = |unit| units.as_ref().is_none_or(|units| units.contains(&unit));
        let is_quoted = |unit| quoted.is_some_and(|units| units.contains(&unit));
        let sums =
            |is_used: &dyn Fn(UnitRef) -> bool, count: fn(&CompiledUnit) -> usize| -> Box<[u32]> {
                let mut next = 0;
                let mut firsts = vec![0];
                for (index, unit) in (0..).zip(&program.units) {
                    if is_used(UnitRef(index)) {
                        next += count(unit.unit) as u32;
                    }
                    firsts.push(next);
                }
                firsts.into()
            };
        let sites = sums(&is_used, |unit| fallback_sites(unit).count());
        let mut next = sites[program.units.len()];
        let mut copy_sites = vec![next];
        for (function, copy) in (0..).zip(copies) {
            let unit = copy_unit;
            if used.is_none_or(|used| used.contains(&FunctionRef { unit, function })) {
                let home = program.units[copy.source.unit.0 as usize].unit;
                let own = fallback_sites(home).filter(|(at, _)| *at == copy.source.function);
                next += own.count() as u32;
            }
            copy_sites.push(next);
        }
        Self {
            constants: sums(&|unit| is_used(unit) || is_quoted(unit), |unit| {
                unit.constants.len()
            }),
            names: sums(&is_used, |unit| unit.names.len()),
            symbols: sums(&is_used, |unit| unit.symbols.len()),
            types: sums(&is_used, |unit| unit.types.len()),
            functions: sums(&|_| true, |unit| unit.functions.len() + 1),
            sites,
            copy_sites: copy_sites.into(),
        }
    }

    /// A copy of a trait method is in the unit past the last.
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

/// What `strlen()` in a namespace means, when both `App\strlen` and `strlen`
/// could be meant. PHP decides where the call runs first, and keeps to it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Namespaced {
    /// Only one of them can exist while the call runs.
    Settled,
    /// The global one, as far as the program goes.
    Global,
    /// The program has both, and declares the namespace's own at some time.
    Either,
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
    /// Every class of the program it can be of is listed. Only one the build
    /// did not see is left over, and such a class has no number.
    pub known: bool,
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
    classes: Classes,
    /// The class a method runs in, and the method's flags.
    owners: BTreeMap<FunctionRef, (ClassRef, MethodFlags)>,
    /// What traits declare themselves: no class yet, so no body either.
    trait_methods: BTreeSet<FunctionRef>,
    /// The functions of closure expressions, with a bit for each variable
    /// they capture by reference.
    closures: BTreeMap<FunctionRef, u64>,
    /// By lowercase name of a method: the arguments one of them takes by
    /// reference.
    references: BTreeMap<String, u64>,
    /// The runtime's native table, by name.
    natives: BTreeMap<&'a str, u32>,
    /// The lowercase names of the runtime's functions.
    builtins: &'a BTreeSet<String>,
    /// A name of the program means the program's declaration.
    names: bool,
    /// The program declares every subclass of its classes.
    hierarchy: bool,
    pub guesses: Guesses,
}

/// The parameters by reference, a bit for each.
pub(super) fn references_of(f: &Function) -> u64 {
    let parameters = f.parameters.iter().take(64).enumerate();
    parameters.fold(0, |bits, (index, parameter)| {
        bits | u64::from(parameter.by_reference) << index
    })
}

/// The function a closure expression in `unit` makes objects of.
pub(super) fn closure_in(unit: UnitRef, function: FunctionId) -> FunctionRef {
    let function = 1 + function.index() as u32;
    FunctionRef { unit, function }
}

impl<'a> World<'a> {
    pub fn new(program: &'a Aot2Program<'a>, config: &'a Aot2Config) -> Self {
        let classes = Classes::link(program);
        let mut owners = BTreeMap::new();
        let mut trait_methods = BTreeSet::new();
        let kinds = program.facts.classes.iter().map(|class| class.kind);
        for ((index, kind), linked) in (0..).zip(kinds).zip(&classes.linked) {
            for method in &linked.methods {
                if kind == ClassKind::Trait {
                    trait_methods.insert(method.function);
                } else {
                    owners.insert(method.function, (ClassRef(index), method.flags));
                }
            }
        }
        // `use T { a as b; }` brought one twice, without a copy.
        for function in &trait_methods {
            owners.remove(function);
        }
        let mut closures = BTreeMap::new();
        // A closure is written behind the function around it.
        for (unit, code) in (0..).map(UnitRef).zip(&program.units) {
            let functions = std::iter::once(&code.unit.main).chain(&code.unit.functions);
            let numbered = (0..)
                .zip(functions)
                .map(|(function, f)| (FunctionRef { unit, function }, f));
            let mut around: Vec<_> = numbered.collect();
            while let Some((outer, f)) = around.pop() {
                for (at, op) in f.instructions.iter().enumerate() {
                    let I::MakeClosure {
                        function, binding, ..
                    } = *op
                    else {
                        continue;
                    };
                    let inner = closure_in(unit, function);
                    let owner = owners.get(&outer).copied().map(|(class, flags)| {
                        let is_static = binding == ClosureBinding::Static
                            || flags.contains(MethodFlags::STATIC);
                        let flags = if is_static {
                            MethodFlags::STATIC
                        } else {
                            MethodFlags::NONE
                        };
                        (class, flags)
                    });
                    let is_new = match owner {
                        Some(owner) => owners.insert(inner, owner) != Some(owner),
                        None => trait_methods.contains(&outer) && trait_methods.insert(inner),
                    };
                    let captures = f.instructions[..at].iter().rev();
                    let captures = captures.map_while(|op| match op {
                        I::Capture { kind, .. } => Some(*kind == CaptureKind::Reference),
                        _ => None,
                    });
                    // The last one comes first.
                    let captures = captures.fold((0u64, 0), |(bits, count), is_reference| {
                        (bits << 1 | u64::from(is_reference), count + 1)
                    });
                    debug_assert!(captures.1 <= 64);
                    closures.insert(inner, captures.0);
                    if is_new && let Some(f) = code.unit.functions.get(function.index()) {
                        around.push((inner, f));
                    }
                }
            }
        }
        let mut world = Self {
            layout: ProgramLayout::new(program, &classes.copies, None),
            natives: config
                .natives
                .iter()
                .enumerate()
                .map(|(id, native)| (native.name.as_str(), id as u32))
                .collect(),
            builtins: &config.builtins,
            classes,
            owners,
            trait_methods,
            closures,
            references: BTreeMap::new(),
            names: config.host_checks_names
                || program
                    .facts
                    .audit
                    .holds
                    .contains(Assumptions::SEALED_NAMES),
            hierarchy: program
                .facts
                .audit
                .holds
                .contains(Assumptions::SEALED_HIERARCHY),
            guesses: Guesses::default(),
            program,
        };
        let mut references = BTreeMap::new();
        for (function, name) in world.methods() {
            let bits = world
                .function(function)
                .map_or(0, |(_, f)| references_of(f));
            if bits != 0 {
                *references.entry(name.to_owned()).or_default() |= bits;
            }
        }
        world.references = references;
        world
    }

    pub fn class(&self, class: ClassRef) -> &'a AotClassLayout {
        &self.program.facts.classes[class.0 as usize]
    }

    /// How the VM links a class of the program.
    pub fn linked(&self, class: ClassRef) -> &Linked {
        self.classes.class(class)
    }

    /// Every method of a class, with its lowercase name there.
    pub fn methods(&self) -> impl Iterator<Item = (FunctionRef, &str)> {
        let linked = self.classes.linked.iter();
        let methods = linked.flat_map(|linked| &linked.methods);
        methods.map(|method| (method.function, &*method.name))
    }

    /// The type of the values a parameter of a compiled body holds.
    pub fn parameter_in(&self, function: FunctionRef, f: &Function, index: usize) -> SoundType {
        self.guesses
            .parameter(function, index)
            .unwrap_or_else(|| self.declared_parameter(function, f, index))
    }

    /// What a parameter declares; the captured values of a closure follow
    /// its parameters.
    pub fn declared_parameter(
        &self,
        function: FunctionRef,
        f: &Function,
        index: usize,
    ) -> SoundType {
        self.declared_in(function, f.parameters.get(index).and_then(|it| it.ty))
    }

    pub fn copies(&self) -> &[TraitCopy] {
        &self.classes.copies
    }

    /// Where the instructions of a function are written.
    pub fn source(&self, function: FunctionRef) -> FunctionRef {
        if (function.unit.0 as usize) < self.program.units.len() {
            return function;
        }
        self.classes.copies[function.function as usize].source
    }

    /// The facts of the instructions of a function.
    pub fn facts(&self, function: FunctionRef) -> Option<&'a FunctionBuildFacts> {
        let source = self.source(function);
        let facts = self.program.units.get(source.unit.0 as usize)?.facts;
        facts.functions.get(source.function as usize)
    }

    pub fn function(&self, function: FunctionRef) -> Option<(&'a CompiledUnit, &'a Function)> {
        let function = self.source(function);
        let unit = self.program.units.get(function.unit.0 as usize)?.unit;
        match function.function.checked_sub(1) {
            None => Some((unit, &unit.main)),
            Some(index) => unit.functions.get(index as usize).map(|f| (unit, f)),
        }
    }

    /// Whether `function` is the top-level code of a file.
    pub fn is_main(&self, function: FunctionRef) -> bool {
        function.function == 0 && (function.unit.0 as usize) < self.program.units.len()
    }

    /// Whether the variables of the script's top-level code are only ever
    /// named there, so that a body may keep them to itself: no function
    /// binds a global or reads `$GLOBALS`, and no code runs that the build
    /// did not see.
    pub fn owns_its_globals(&self) -> bool {
        use phera_bytecode::{Instruction as I, PathBase};
        let holds = self.program.facts.audit.holds;
        let sealed = holds.contains(Assumptions::SEALED_NAMES)
            && holds.contains(Assumptions::SEALED_HIERARCHY);
        let mut functions = self
            .program
            .units
            .iter()
            .flat_map(|unit| std::iter::once(&unit.unit.main).chain(&unit.unit.functions));
        let mut names = self
            .program
            .units
            .iter()
            .flat_map(|unit| &unit.unit.symbols);
        let shares = |op: &I| match op {
            I::BindGlobal { .. } | I::BindDynamicGlobal { .. } | I::Eval { .. } => true,
            I::Include { .. } => !sealed,
            _ => false,
        };
        !functions.any(|f| {
            f.instructions.iter().any(shares)
                || f.paths
                    .iter()
                    .any(|path| matches!(path.base, PathBase::Globals | PathBase::GlobalNamed { .. }))
        })
            // Without a function of its own it includes files.
            && !names.any(|name| {
                let name = name.name.trim_start_matches('\\');
                name.to_ascii_lowercase().starts_with("spl_autoload")
            })
    }

    pub fn owner(&self, function: FunctionRef) -> Option<(ClassRef, MethodFlags)> {
        self.owners.get(&function).copied()
    }

    pub fn is_trait_method(&self, function: FunctionRef) -> bool {
        self.trait_methods.contains(&function)
    }

    pub fn is_closure(&self, function: FunctionRef) -> bool {
        self.closures.contains_key(&function)
    }

    /// Which of the values `f` is called with are references: a bit for each
    /// parameter, and behind them for each captured variable.
    pub fn references(&self, function: FunctionRef, f: &Function) -> u64 {
        let captured = self.closures.get(&function).copied().unwrap_or(0);
        let count = f.parameters.len() as u32;
        let captured = captured.checked_shl(count).unwrap_or(0);
        captured | references_of(f)
    }

    /// The arguments some method of this lowercase name takes by reference.
    pub fn references_named(&self, name: &str) -> u64 {
        self.references.get(name).copied().unwrap_or(0)
    }

    pub fn is_static(&self, function: FunctionRef) -> bool {
        self.owner(function)
            .is_some_and(|(_, flags)| flags.contains(MethodFlags::STATIC))
    }

    /// The one class `name` can mean at run time.
    pub fn named_class(&self, name: &str) -> Option<ClassRef> {
        if !self.names {
            return None;
        }
        let name = name.trim_start_matches('\\').to_ascii_lowercase();
        let classes = &self.program.facts.classes;
        let index = classes
            .binary_search_by(|class| class.name.as_ref().cmp(name.as_str()))
            .ok()?;
        is_unique(&classes[index]).then_some(ClassRef(index as u32))
    }

    /// The literal that `$class::$name` stands for in code of
    /// `scope`, once the class is there.
    pub fn literal_constant(
        &self,
        class: ClassRef,
        name: &str,
        scope: Option<ClassRef>,
    ) -> Option<Literal> {
        let constant = self.linked(class).constants.get(name)?;
        let is_visible = match constant.visibility {
            Visibility::Public => true,
            Visibility::Protected => scope.is_some_and(|scope| self.derives(scope, constant.class)),
            Visibility::Private => scope == Some(constant.class),
        };
        // `T::NAME` of a trait is an error.
        (is_visible && self.class(class).kind != ClassKind::Trait)
            .then_some(constant.literal)
            .flatten()
    }

    /// Whether no class extends `class`.
    fn is_final(&self, class: ClassRef) -> bool {
        let flags = self.class(class).flags;
        self.names
            && (flags.contains(ClassFlags::FINAL)
                || self.hierarchy && flags.contains(ClassFlags::EFFECTIVELY_FINAL))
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
            Some(class) if self.names => self.instance_type(class),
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
            result = self.either(result, class);
        }
        if result.mask == SoundMask::NONE {
            any
        } else {
            result
        }
    }

    /// [`Self::declared`] for a type in the signature of `function`.
    pub fn declared_in(&self, function: FunctionRef, id: Option<TypeId>) -> SoundType {
        let unit = self.program.units[self.source(function).unit.0 as usize].unit;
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

    /// A value of either type. Objects of two classes are ones of the class or
    /// interface both derive from, the nearest parent first.
    pub fn either(&self, a: SoundType, b: SoundType) -> SoundType {
        let joined = a.union(b);
        let bound = |ty: SoundType| match ty.class {
            ClassBound::Exact(class) | ClassBound::Within(class)
                if ty.mask.intersects(SoundMask::OBJECT) =>
            {
                Some(class)
            }
            _ => None,
        };
        if joined.class != ClassBound::Any {
            return joined;
        }
        let (Some(one), Some(other)) = (bound(a), bound(b)) else {
            return joined;
        };
        let above = &self.class(one).ancestors;
        let shared = std::iter::successors(Some(one), |&class| self.class(class).parent)
            .take(above.len() + 1)
            .chain(std::iter::once(other))
            .chain(above.iter().copied())
            .find(|&class| self.derives(one, class) && self.derives(other, class));
        SoundType {
            mask: joined.mask,
            class: shared.map_or(ClassBound::Any, ClassBound::Within),
        }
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
            if !self.names {
                return Callee::Unknown;
            }
        }
        Callee::Unknown
    }

    /// What an unqualified name in a namespace can come to mean.
    pub fn namespaced(&self, unit: usize, symbol: SymbolId) -> Namespaced {
        let symbol = self.program.units[unit].unit.symbols.get(symbol.index());
        let Some((name, fallback)) =
            symbol.and_then(|symbol| Some((&symbol.name, symbol.fallback.as_ref()?)))
        else {
            return Namespaced::Settled;
        };
        let find = |name: &str| {
            let name = name.trim_start_matches('\\').to_ascii_lowercase();
            let functions = &self.program.facts.functions;
            let found = functions.binary_search_by(|(declared, ..)| declared.as_ref().cmp(&name));
            (found.ok().map(|index| &functions[index].1), name)
        };
        match find(name).0 {
            None => Namespaced::Global,
            Some(DeclUniqueness::Unique {
                unit: home,
                hoisted: true,
            }) if home.0 as usize == unit => Namespaced::Settled,
            Some(_) => match find(fallback) {
                (None, name) if !self.builtins.contains(&name) => Namespaced::Settled,
                _ => Namespaced::Either,
            },
        }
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
            let linked = self.linked(class);
            // Without this a trait may add or replace methods.
            linked.is_complete.then(|| linked.method(name))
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
            let linked = self.linked(class);
            if !linked.is_complete
                || linked.foreign_parent
                || linked.method("__construct").is_some()
            {
                return Constructor::Unknown;
            }
            at = self.class(class).parent;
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
        if !self.names || !receiver.mask.intersects(SoundMask::OBJECT) {
            return MethodTargets::default();
        }
        let name = name.to_ascii_lowercase();
        let all;
        let (classes, bounded): (Vec<ClassRef>, bool) = match receiver.class {
            ClassBound::Exact(class) => (vec![class], true),
            ClassBound::Within(class) => {
                let found = self.method(class, &name, scope);
                if let Some((target, flags)) = found
                    && !flags.contains(MethodFlags::STATIC)
                    && (flags.contains(MethodFlags::FINAL) || flags.contains(MethodFlags::PRIVATE))
                {
                    // No subclass, known or not, has another one.
                    return MethodTargets {
                        arms: vec![Arm {
                            classes: vec![class],
                            target,
                        }],
                        exhaustive: receiver.mask == SoundMask::OBJECT,
                        known: true,
                    };
                }
                let below = self.program.facts.descendants_of(class);
                (
                    std::iter::once(class)
                        .chain(below.iter().copied())
                        .collect(),
                    self.hierarchy || self.is_final(class),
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
            known: true,
        };
        for class in classes {
            let layout = self.class(class);
            let instantiable = matches!(layout.kind, ClassKind::Class | ClassKind::Anonymous)
                && !layout.flags.contains(ClassFlags::ABSTRACT);
            if !instantiable {
                // An enum case is an object whose class this does not model.
                targets.known &= layout.kind != ClassKind::Enum;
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
                _ => targets.known = false,
            }
        }
        targets.known &= !targets.arms.is_empty();
        targets.exhaustive &= targets.known;
        // One target needs no test, however many classes share it.
        if targets.exhaustive && targets.arms.len() == 1 {
            return targets;
        }
        // Where the list is complete, the last arm is for all other classes.
        targets.arms.sort_by_key(|arm| arm.classes.len());
        let tested = targets.arms.len() - usize::from(targets.known);
        if tested + usize::from(!targets.known) > ARMS
            || targets.arms[..tested]
                .iter()
                .any(|arm| arm.classes.len() > CLASSES_PER_ARM)
        {
            return MethodTargets::default();
        }
        targets
    }

    /// What a method called on such an object answers, whichever class below
    /// the known one it is of: an override may narrow the declared type, but
    /// never widen it. PHP checks that before the first such object exists.
    pub fn promised(
        &self,
        receiver: SoundType,
        name: &str,
        scope: Option<ClassRef>,
    ) -> Option<SoundType> {
        let (ClassBound::Exact(class) | ClassBound::Within(class)) = receiver.class else {
            return None;
        };
        if !self.names || receiver.mask != SoundMask::OBJECT {
            return None;
        }
        let name = name.to_ascii_lowercase();
        // A private method of the calling class is no override of this one.
        let hides = |scope| {
            let linked = self.linked(scope);
            !linked.is_complete || linked.method(&name).is_some_and(|m| is_private(m.flags))
        };
        if scope.is_some_and(hides) {
            return None;
        }
        let above = self.class(class).ancestors.iter().copied();
        std::iter::once(class)
            .chain(above.filter(|&at| self.derives(class, at)))
            .filter_map(|at| self.linked(at).method(&name))
            .find_map(|method| {
                let id = self.function(method.function)?.1.return_type?;
                (method.flags.contains(MethodFlags::PUBLIC)
                    && !method.flags.contains(MethodFlags::STATIC))
                .then(|| self.declared_in(method.function, Some(id)))
            })
    }

    /// The static method `static::name()` reaches in code of `scope`, when it
    /// is the same for every class of the program that can be the called one.
    pub fn late_static_target(&self, name: &str, scope: ClassRef) -> Option<FunctionRef> {
        let name = name.to_ascii_lowercase();
        let below = self.program.facts.descendants_of(scope);
        let mut found = None;
        for class in std::iter::once(scope).chain(below.iter().copied()) {
            let layout = self.class(class);
            if !self.names || !is_unique(layout) || layout.kind == ClassKind::Trait {
                return None;
            }
            let (target, flags) = self.method(class, &name, Some(scope))?;
            // A private one of a subclass is an error, which the interpreter
            // reports.
            if !flags.contains(MethodFlags::STATIC)
                || flags.contains(MethodFlags::PRIVATE)
                || found.is_some_and(|found| found != target)
            {
                return None;
            }
            found = Some(target);
        }
        found
    }

    /// Where `$object->name` is stored, read from code in `scope`.
    ///
    /// A subclass keeps its parent's slots at the same numbers, so the layout
    /// of `class` also serves objects below it.
    pub fn property(&self, object: SoundType, name: &str, scope: Option<ClassRef>) -> Option<Slot> {
        if !self.names || object.mask != SoundMask::OBJECT {
            return None;
        }
        let (class, below) = match object.class {
            ClassBound::Exact(class) => (class, &[][..]),
            ClassBound::Within(class) => (class, self.program.facts.descendants_of(class)),
            ClassBound::Any => return None,
        };
        let slots = self.linked(class).slots.as_deref()?;
        let is_private = |slot: &PropertySlot| slot.flags.contains(PropFlags::PRIVATE);
        let find = |wanted: &dyn Fn(&PropertySlot) -> bool| {
            let mut slots = slots.iter();
            slots.position(|slot| slot.name() == name.as_bytes() && wanted(slot))
        };
        // The calling class's own private property hides every other.
        let index = find(&|slot| is_private(slot) && Some(slot.declaring) == scope)
            .or_else(|| find(&|slot| !is_private(slot)))?;
        let slot = &slots[index];
        let visible = !slot.flags.contains(PropFlags::PROTECTED)
            || scope.is_some_and(|scope| {
                self.derives(scope, slot.declaring) || self.derives(slot.declaring, scope)
            });
        // A subclass may redeclare it, though not with another type.
        let kept = PropFlags::TYPED
            .union(PropFlags::READONLY)
            .union(PropFlags::SET_RESTRICTED);
        let is_same = |class: &ClassRef| {
            let other = self.linked(*class).slots.as_ref();
            other.is_some_and(|slots| slots[index].flags.0 & kept.0 == slot.flags.0 & kept.0)
        };
        let stable = is_private(slot) || below.iter().all(is_same);
        let (unit, ty) = slot.ty;
        let unit = self.program.units[unit as usize].unit;
        (visible && stable).then(|| Slot {
            index: index as u32,
            flags: slot.flags,
            ty: self.declared(unit, ty, Some(slot.declaring)),
            has_default: slot.has_default,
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

fn is_private(flags: MethodFlags) -> bool {
    flags.contains(MethodFlags::PRIVATE)
}

fn is_unique(class: &AotClassLayout) -> bool {
    matches!(class.decl, DeclUniqueness::Unique { .. })
}
