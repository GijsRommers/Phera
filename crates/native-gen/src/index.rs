//! Which generated body a call is expected to reach, across every file of a
//! build.
//!
//! ```php
//! // app/helpers.php
//! function enum_value($value) { ... }
//! // app/Models/Model.php
//! class Model {
//!     public function getKeyName() { return $this->primaryKey; }
//!     public function getQualifiedKeyName() {
//!         return $this->qualifyColumn($this->getKeyName());   // Model::getKeyName
//!     }
//! }
//! // app/Http/Controller.php
//! enum_value($status);                                       // helpers.php's body
//! ```
//!
//! The index names, for each call, the generated body it most likely
//! reaches: a function by its name when one file of the build defines it, a
//! method by the class of `$this`, `self::`, `parent::` or `new Foo` and its
//! ancestors, and otherwise a method by its name when only one class of the
//! build defines it. Generated code calls that body directly
//! (`super::u3::phera_aot_u3_f7`), so the optimizer sees the call and may
//! inline a small callee.
//!
//! The guess is never trusted: at run time the call checks that the frame
//! it pushed runs exactly that body (`NativeAotCtx::call_prepared_known`),
//! so a subclass's override, a late static binding, `__call`, a file
//! changed since the build or a function declared elsewhere take the
//! general way, with PHP's own rules.

use std::collections::HashMap;

use phera_bytecode::{CompiledUnit, Function, FunctionId, Instruction};

use crate::lower::rust_name;

/// One generated body: function `ordinal` of unit `unit`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BodyRef {
    pub unit: usize,
    pub ordinal: u32,
}

impl BodyRef {
    /// The Rust path of the body from the generated module of unit `from`.
    pub fn path_from(self, from: usize) -> String {
        let name = rust_name(self.unit, self.ordinal);
        if self.unit == from {
            name
        } else {
            format!("super::u{}::{name}", self.unit)
        }
    }
}

/// One unit of the build with the ordinals of its generated bodies.
pub struct IndexedUnit<'a> {
    pub unit_index: usize,
    pub unit: &'a CompiledUnit,
    /// Ordinals with a generated body, ascending.
    pub compiled: &'a [u32],
}

/// A class of the build: its parent, its traits and its compiled methods.
#[derive(Debug, Default)]
struct ClassEntry {
    parent: Option<String>,
    traits: Vec<String>,
    /// Lowercase method name to its body (`None`: declared, not compiled).
    methods: HashMap<String, Option<BodyRef>>,
}

/// A name that one declaration of the build gives a body, or several.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Unique<T> {
    One(T),
    Several,
}

impl<T: Copy + PartialEq> Unique<T> {
    /// Records that `key` names `value` too.
    fn add(map: &mut HashMap<String, Self>, key: String, value: T) {
        map.entry(key)
            .and_modify(|found| {
                if *found != Self::One(value) {
                    *found = Self::Several;
                }
            })
            .or_insert(Self::One(value));
    }

    fn one(self) -> Option<T> {
        match self {
            Self::One(value) => Some(value),
            Self::Several => None,
        }
    }
}

/// Every compiled function and method of a build, by name.
#[derive(Debug, Default)]
pub struct ProjectIndex {
    /// Lowercase qualified function name to its body.
    functions: HashMap<String, Unique<BodyRef>>,
    /// Lowercase qualified class name to the class (`Several` when files
    /// declare it more than once, as `if (!class_exists(...))` code does).
    classes: HashMap<String, Unique<usize>>,
    class_entries: Vec<ClassEntry>,
    /// Lowercase method name to the one compiled body of that name.
    methods_by_name: HashMap<String, Unique<BodyRef>>,
    /// `(unit, ordinal)` of a method to the lowercase name of its class.
    method_classes: HashMap<(usize, u32), String>,
}

/// How deep [`ProjectIndex::method`] looks through parents and traits.
const MAX_ANCESTORS: usize = 32;

impl ProjectIndex {
    /// Indexes the generated bodies of `units`.
    pub fn build(units: &[IndexedUnit<'_>]) -> Self {
        let mut index = Self::default();
        for indexed in units {
            index.add_unit(indexed);
        }
        index
    }

    fn add_unit(&mut self, indexed: &IndexedUnit<'_>) {
        let unit = indexed.unit;
        let body = |id: FunctionId| {
            let ordinal = id.0 + 1;
            indexed
                .compiled
                .binary_search(&ordinal)
                .is_ok()
                .then_some(BodyRef {
                    unit: indexed.unit_index,
                    ordinal,
                })
        };

        let mut methods = vec![false; unit.functions.len()];
        for class in &unit.classes {
            let key = class.name.to_ascii_lowercase();
            let mut entry = ClassEntry {
                parent: class
                    .parent
                    .and_then(|parent| unit.symbols.get(parent.index()))
                    .map(|symbol| symbol.name.to_ascii_lowercase()),
                traits: class
                    .traits
                    .iter()
                    .flat_map(|used| used.names.iter())
                    .map(|name| name.trim_start_matches('\\').to_ascii_lowercase())
                    .collect(),
                methods: HashMap::new(),
            };
            for method in &class.methods {
                if let Some(slot) = methods.get_mut(method.function.index()) {
                    *slot = true;
                }
                let Some(name) = unit.names.get(method.name.index()) else {
                    continue;
                };
                let name = name.to_ascii_lowercase();
                // An abstract method is never what a call runs: its class
                // has no body for the name, and a subclass's method is.
                let found = if method.is_abstract {
                    None
                } else {
                    body(method.function)
                };
                if let Some(found) = found {
                    Unique::add(&mut self.methods_by_name, name.clone(), found);
                    self.method_classes
                        .insert((found.unit, found.ordinal), key.clone());
                }
                entry.methods.insert(name, found);
            }
            let class_index = self.class_entries.len();
            self.class_entries.push(entry);
            Unique::add(&mut self.classes, key, class_index);
        }

        for (local, function) in unit.functions.iter().enumerate() {
            if methods[local] || !is_named_function(function) {
                continue;
            }
            if let Some(found) = body(FunctionId(local as u32)) {
                let key = function.name.trim_start_matches('\\').to_ascii_lowercase();
                Unique::add(&mut self.functions, key, found);
            }
        }
    }

    /// The body of the function a call by `name` (or, inside a namespace,
    /// by its global `fallback`) reaches.
    pub fn function(&self, name: &str, fallback: Option<&str>) -> Option<BodyRef> {
        let find = |name: &str| {
            self.functions
                .get(&name.trim_start_matches('\\').to_ascii_lowercase())
                .and_then(|found| found.one())
        };
        find(name).or_else(|| fallback.and_then(find))
    }

    /// The class of the compiled method `body`, lowercase.
    pub fn class_of(&self, body: BodyRef) -> Option<&str> {
        self.method_classes
            .get(&(body.unit, body.ordinal))
            .map(String::as_str)
    }

    /// The parent of class `class` (lowercase), if the build declares both.
    pub fn parent_of(&self, class: &str) -> Option<&str> {
        self.class(class)?.parent.as_deref()
    }

    fn class(&self, class: &str) -> Option<&ClassEntry> {
        let index = self.classes.get(class)?.one()?;
        self.class_entries.get(index)
    }

    /// The body that calling method `method` on an object of class `class`
    /// (both lowercase) reaches: the class's own method, a trait's, then an
    /// ancestor's. `None` when the build does not know the class, or the
    /// method found has no body.
    pub fn method(&self, class: &str, method: &str) -> Option<BodyRef> {
        let mut pending = vec![class.to_owned()];
        let mut visited = 0;
        while let Some(current) = pending.pop() {
            visited += 1;
            if visited > MAX_ANCESTORS {
                return None;
            }
            let entry = self.class(&current)?;
            if let Some(found) = entry.methods.get(method) {
                return *found;
            }
            // A trait's method comes before the parent's.
            if let Some(parent) = &entry.parent {
                pending.push(parent.clone());
            }
            for used in entry.traits.iter().rev() {
                pending.push(used.clone());
            }
        }
        None
    }

    /// The body of the method `method` (lowercase) when exactly one class
    /// of the build compiles a method of that name.
    pub fn method_by_name(&self, method: &str) -> Option<BodyRef> {
        self.methods_by_name
            .get(method)
            .and_then(|found| found.one())
    }
}

/// Whether `function` is a function declared by name (not a closure, an
/// initializer or top-level code).
fn is_named_function(function: &Function) -> bool {
    !function.name.is_empty() && !function.name.starts_with('{') && !function.name.contains("::")
}

/// Calls in one function and the body each one is expected to reach.
#[derive(Debug, Default)]
pub struct CallTargets {
    /// Instruction position of a `Call` or `CallMethod` to its expected body.
    targets: HashMap<u32, BodyRef>,
}

impl CallTargets {
    /// The expected body of the call at `ip`.
    pub fn at(&self, ip: u32) -> Option<BodyRef> {
        self.targets.get(&ip).copied()
    }

    /// Pairs each `Call` of `function` with the instruction that prepared
    /// it, and each prepared call and `CallMethod` with the body it most
    /// likely reaches. `class` is the class of the method `function` is
    /// (lowercase), if it is one.
    pub fn find(
        index: &ProjectIndex,
        unit: &CompiledUnit,
        function: &Function,
        class: Option<&str>,
    ) -> Self {
        let name = |id: usize| unit.names.get(id).map(|name| name.to_ascii_lowercase());
        let symbol = |id: usize| unit.symbols.get(id);
        // Registers that hold `$this` somewhere in the function: a guess
        // about the receiver, checked at run time like every other.
        let this_registers: Vec<u16> = function
            .instructions
            .iter()
            .filter_map(|inst| match *inst {
                Instruction::FetchThis { dst } | Instruction::ThisOrNull { dst } => Some(dst.0),
                _ => None,
            })
            .collect();
        let named_class = |written: &str| -> Option<String> {
            let lower = written.trim_start_matches('\\').to_ascii_lowercase();
            match lower.as_str() {
                "self" | "static" => class.map(str::to_owned),
                "parent" => class
                    .and_then(|class| index.parent_of(class))
                    .map(str::to_owned),
                _ => Some(lower),
            }
        };
        let method_on = |receiver: u16, method: &str| -> Option<BodyRef> {
            if this_registers.contains(&receiver)
                && let Some(found) = class.and_then(|class| index.method(class, method))
            {
                return Some(found);
            }
            index.method_by_name(method)
        };

        let mut targets = HashMap::new();
        let mut prepared: Vec<Option<BodyRef>> = Vec::new();
        for (ip, inst) in function.instructions.iter().enumerate() {
            let ip = ip as u32;
            match *inst {
                Instruction::InitCall { function } => {
                    let found = symbol(function.index()).and_then(|symbol| {
                        index.function(&symbol.name, symbol.fallback.as_deref())
                    });
                    prepared.push(found);
                }
                Instruction::InitStaticCall { class, method, .. } => {
                    let found = symbol(class.index())
                        .and_then(|class| named_class(&class.name))
                        .zip(symbol(method.index()))
                        .and_then(|(class, method)| {
                            index.method(&class, &method.name.to_ascii_lowercase())
                        });
                    prepared.push(found);
                }
                Instruction::New { class } => {
                    let found = symbol(class.index())
                        .and_then(|class| named_class(&class.name))
                        .and_then(|class| index.method(&class, "__construct"));
                    prepared.push(found);
                }
                Instruction::InitMethodCall { receiver, method } => {
                    let found =
                        name(method.index()).and_then(|method| method_on(receiver.0, &method));
                    prepared.push(found);
                }
                Instruction::InitDynamicCall { .. }
                | Instruction::StaticCall { .. }
                | Instruction::NewDynamic { .. }
                | Instruction::DynamicMethodCall { .. }
                | Instruction::InitUserCallback { .. } => prepared.push(None),
                Instruction::Call { .. } => {
                    if let Some(Some(found)) = prepared.pop() {
                        targets.insert(ip, found);
                    }
                }
                Instruction::CallMethod { site, .. } => {
                    let found = function.method_sites.get(site.index()).and_then(|site| {
                        name(site.method.index())
                            .and_then(|method| method_on(site.receiver.0, &method))
                    });
                    if let Some(found) = found {
                        targets.insert(ip, found);
                    }
                }
                _ => {}
            }
        }
        Self { targets }
    }
}
