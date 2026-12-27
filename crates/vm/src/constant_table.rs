//! Resolve constant symbols once, invalidating fallbacks when PHP defines names.

use crate::code_table::FunctionIndex;
use std::{
    borrow::Cow,
    cell::OnceCell,
    rc::Rc,
    sync::{
        Arc,
        atomic::{AtomicU64, Ordering},
    },
};

use foldhash::{HashMap, HashMapExt};
use phera_bytecode::{CompiledUnit, SymbolId};
use phera_extension_api::{NativeError, Registry};
use phera_value::Value;

/// The name a constant is stored under. PHP folds the case of its namespace,
/// not of the constant itself: `App\LIMIT` is `APP\LIMIT` but not
/// `App\Limit`.
#[inline]
fn stored_name(name: &str) -> Cow<'_, str> {
    match name.rfind('\\') {
        Some(end) if name[..end].bytes().any(|byte| byte.is_ascii_uppercase()) => {
            let (namespace, constant) = name.split_at(end);
            Cow::Owned(namespace.to_ascii_lowercase() + constant)
        }
        _ => Cow::Borrowed(name),
    }
}

/// A bytecode constant reference belongs to a particular immutable unit.
#[derive(Hash, PartialEq, Eq)]
struct ConstantSite {
    unit: usize,
    symbol: u32,
}

/// Retaining the code prevents pointer reuse from confusing cache identities.
struct ResolvedConstant {
    _unit: Arc<CompiledUnit>,
    value: Value,
}

#[derive(Clone)]
pub(crate) struct GlobalConstant {
    pub(crate) value: Value,
    pub(crate) deprecated: Option<Rc<str>>,
}

/// Request constants and the resolved values of bytecode symbols.
pub(crate) struct ConstantTable {
    native: Rc<NativeConstants>,
    values: Rc<HashMap<String, GlobalConstant>>,
    user_order: Rc<Vec<String>>,
    origins: Rc<HashMap<String, ConstantOrigin>>,
    /// Whether any of `values` is in a namespace, which few requests have.
    has_namespaced: bool,
    resolved: HashMap<ConstantSite, ResolvedConstant>,
    /// Names this table's contents: a new number at every definition, never
    /// used by another table, so a value read at one epoch is still the
    /// value of the same name while the epoch is unchanged (see
    /// [`crate::unit_caches::CachedConstant`]). A fork's copy has the same
    /// contents and keeps the number.
    epoch: u64,
}

/// The source of every epoch of every constant table in the process.
static NEXT_EPOCH: AtomicU64 = AtomicU64::new(1);

fn next_epoch() -> u64 {
    NEXT_EPOCH.fetch_add(1, Ordering::Relaxed)
}

pub(crate) struct NativeConstants {
    registry: Arc<Registry>,
    values: OnceCell<HashMap<String, GlobalConstant>>,
}

impl NativeConstants {
    pub(crate) fn new(registry: Arc<Registry>) -> Self {
        Self {
            registry,
            values: OnceCell::new(),
        }
    }

    fn get(&self, name: &str) -> Option<&GlobalConstant> {
        self.values
            .get_or_init(|| native_constants(&self.registry))
            .get(name)
    }

    #[cfg(test)]
    pub(crate) fn is_initialized(&self) -> bool {
        self.values.get().is_some()
    }
}

fn native_constants(registry: &Registry) -> HashMap<String, GlobalConstant> {
    let mut values: HashMap<_, _> = registry
        .constant_entries()
        .map(|(name, value, deprecated)| {
            (
                stored_name(name).into_owned(),
                GlobalConstant {
                    value: value.to_value(),
                    deprecated: deprecated.map(Rc::from),
                },
            )
        })
        .collect();
    for (name, number) in [
        ("EXTR_OVERWRITE", 0),
        ("EXTR_SKIP", 1),
        ("EXTR_PREFIX_SAME", 2),
        ("EXTR_PREFIX_ALL", 3),
        ("EXTR_PREFIX_INVALID", 4),
        ("EXTR_PREFIX_IF_EXISTS", 5),
        ("EXTR_IF_EXISTS", 6),
        ("EXTR_REFS", 256),
    ]
    .into_iter()
    .chain(crate::output_buffer::CONSTANTS.iter().copied())
    {
        values.entry(name.into()).or_insert(GlobalConstant {
            value: Value::Int(number),
            deprecated: None,
        });
    }
    values
}

impl ConstantTable {
    pub(crate) fn native_definitions(&self) -> Rc<NativeConstants> {
        self.native.clone()
    }

    pub(crate) fn new(native: Rc<NativeConstants>) -> Self {
        Self {
            native,
            values: Rc::new(HashMap::new()),
            user_order: Rc::new(Vec::new()),
            origins: Rc::new(HashMap::new()),
            has_namespaced: false,
            resolved: HashMap::new(),
            epoch: next_epoch(),
        }
    }

    /// Changes whenever a constant is defined.
    #[inline]
    pub(crate) fn epoch(&self) -> u64 {
        self.epoch
    }

    pub(crate) fn get(&self, name: &str) -> Option<&GlobalConstant> {
        let name = &*stored_name(name);
        self.values.get(name).or_else(|| self.native.get(name))
    }

    /// Whether this request defines any of these names, as `stored_name`
    /// spells them.
    #[inline]
    pub(crate) fn defines_any(&self, names: &[Rc<str>]) -> bool {
        self.has_namespaced && names.iter().any(|name| self.values.contains_key(&**name))
    }

    /// Adds to `sources` what makes `definition` one of PHP's own constants.
    /// `false` for a constant of this request, or one that is reported.
    pub(crate) fn read_native(
        &self,
        definition: &phera_bytecode::Symbol,
        sources: &mut crate::classes::shared_values::Sources,
    ) -> bool {
        let is_native = |name: &str| {
            let name = &*stored_name(name);
            !self.values.contains_key(name)
                && self
                    .native
                    .get(name)
                    .is_some_and(|constant| constant.deprecated.is_none())
        };
        if is_native(&definition.name) {
            return true;
        }
        // `E_ALL` in a namespace that has no such constant.
        if self.contains_key(&definition.name)
            || !definition.fallback.as_deref().is_some_and(is_native)
        {
            return false;
        }
        sources.add_undefined(&stored_name(&definition.name));
        true
    }

    pub(crate) fn user_names(&self) -> impl Iterator<Item = &str> {
        self.user_order.iter().map(String::as_str)
    }

    pub(crate) fn contains_key(&self, name: &str) -> bool {
        self.get(name).is_some()
    }

    /// A new namespace constant can replace an earlier global fallback.
    pub(crate) fn insert(
        &mut self,
        name: String,
        value: Value,
        origin: Option<ConstantOrigin>,
        deprecated: Option<String>,
    ) {
        self.resolved.clear();
        self.epoch = next_epoch();
        let stored = stored_name(&name).into_owned();
        self.has_namespaced |= stored.contains('\\');
        Rc::make_mut(&mut self.user_order).push(name);
        if let Some(origin) = origin {
            Rc::make_mut(&mut self.origins).insert(stored.clone(), origin);
        }
        Rc::make_mut(&mut self.values).insert(
            stored,
            GlobalConstant {
                value,
                deprecated: deprecated.map(Rc::from),
            },
        );
    }

    pub(crate) fn origin(&self, name: &str) -> Option<ConstantOrigin> {
        self.origins.get(&*stored_name(name)).copied()
    }

    /// Failed fetches are never cached: a later define must remain observable.
    pub(crate) fn fetch(
        &mut self,
        unit: Arc<CompiledUnit>,
        symbol: SymbolId,
    ) -> Result<GlobalConstant, NativeError> {
        let site = ConstantSite {
            unit: Arc::as_ptr(&unit) as usize,
            symbol: symbol.0,
        };
        if let Some(resolved) = self.resolved.get(&site) {
            return Ok(GlobalConstant {
                value: resolved.value.clone(),
                deprecated: None,
            });
        }
        let definition = unit
            .symbols
            .get(symbol.index())
            .ok_or_else(|| internal_error!("constant symbol"))?;
        let value = self
            .get(&definition.name)
            .or_else(|| definition.fallback.as_ref().and_then(|name| self.get(name)))
            .cloned()
            .ok_or_else(|| {
                crate::unsupported_items::omitted_item(
                    phera_source::deprecations::ItemKind::Constant,
                    definition.fallback.as_deref().unwrap_or(&definition.name),
                )
                .unwrap_or_else(|| {
                    NativeError::error(format!("Undefined constant \"{}\"", definition.name))
                })
            })?;
        // PHP raises the notice on every read, even at the same bytecode site.
        if value.deprecated.is_none() {
            self.resolved.insert(
                site,
                ResolvedConstant {
                    _unit: unit,
                    value: value.value.clone(),
                },
            );
        }
        Ok(value)
    }
}

/// Constants introduced by `define()` have a file but no declaration attributes.
#[derive(Clone, Copy)]
pub(crate) enum ConstantOrigin {
    Declaration(FunctionIndex),
    Define(FunctionIndex),
}

impl crate::snapshot::ForkCopy for GlobalConstant {
    fn fork_copy(&self, fork: &mut phera_value::Fork<'_>) -> Self {
        GlobalConstant {
            value: fork.value(&self.value),
            deprecated: self.deprecated.clone(),
        }
    }
}

/// A constant can hold an object (an enum case); the fork's is its copy.
/// When every user constant is trivially shareable (scalars, strings, pure
/// arrays), share the whole table copy-on-write in O(1).
impl crate::snapshot::ForkCopy for ConstantTable {
    fn fork_copy(&self, fork: &mut phera_value::Fork<'_>) -> Self {
        let values = if self
            .values
            .values()
            .all(|constant| fork.is_trivially_shared(&constant.value))
        {
            self.values.clone()
        } else {
            Rc::new(self.values.fork_copy(fork))
        };
        ConstantTable {
            native: self.native.clone(),
            values,
            user_order: self.user_order.clone(),
            origins: self.origins.clone(),
            has_namespaced: self.has_namespaced,
            resolved: Default::default(),
            epoch: self.epoch,
        }
    }
}
