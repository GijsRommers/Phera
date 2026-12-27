//! Values of constant expressions that are the same in every request.
//!
//! ```php
//! class TypeRegistry {
//!     private const MAP = [Types::ARRAY => ArrayType::class];  // the same for everyone
//!     const ORIGIN = new Point(0, 0);                          // an object of one request
//! }
//! ```
//!
//! The requests of a worker share a linked class, and most of its constant
//! expressions mean the same in all of them. The first request that needs
//! such a value keeps it with the class. What the expression read outside
//! its own class goes with it, as its [`Sources`]: a request uses the value
//! only if those names mean the same there. In any other request the
//! expression is evaluated as if nothing was kept, which autoloads and
//! reports what PHP would.
//!
//! A class that is declared stays so until the request ends, but a constant
//! can be defined at any time:
//!
//! ```php
//! namespace App;
//! class Limits { const MAX = PHP_INT_MAX; }
//! echo Limits::MAX;                  // PHP's constant
//! define('App\PHP_INT_MAX', 10);
//! echo Limits::MAX;                  // still the first value
//! ```
//!
//! So a value that is there because such a name did not exist is copied to
//! the request's own state when the request first reads it.

use std::cell::{Cell, OnceCell};
use std::rc::{Rc, Weak};

use phera_value::memory::{self, ActiveGuard, BudgetSnapshot};
use phera_value::{PhpArray, Value};
use smallvec::SmallVec;

use super::class::ClassOrigin;
use super::{Class, ClassIndex, ClassTable};
use crate::constant_table::ConstantTable;

/// An expression that read more classes than this stays with its request:
/// every read of a kept value looks at all of them.
const MAX_CLASSES: usize = 4;

/// A value, and what it was made from. `None` for one that belongs to the
/// request: it holds an object, or was reported about.
pub(crate) struct Evaluated {
    pub(crate) value: Value,
    pub(crate) sources: Option<Sources>,
}

impl Evaluated {
    pub(crate) fn of_request(value: Value) -> Self {
        Self {
            value,
            sources: None,
        }
    }
}

/// What a constant expression read that another request may lack.
#[derive(Clone, Default)]
pub(crate) struct Sources {
    /// The classes whose constants it read. Numbers are given out again, so
    /// the class itself is remembered as well.
    classes: SmallVec<[(ClassIndex, Weak<Class>); 1]>,
    /// `App\E_ALL`, for an `E_ALL` in that namespace that meant PHP's.
    undefined: SmallVec<[Rc<str>; 0]>,
}

impl Sources {
    /// Adds a class whose constant was read by its own name.
    pub(crate) fn add_class(&mut self, class: &Class) {
        if class.origin != ClassOrigin::Native && !self.reads_class(class.index) {
            self.classes.push((class.index, class.identity.clone()));
        }
    }

    fn reads_class(&self, index: ClassIndex) -> bool {
        self.classes.iter().any(|(known, _)| *known == index)
    }

    /// Adds the name of a namespaced constant that does not exist.
    pub(crate) fn add_undefined(&mut self, name: &str) {
        if !self.undefined.iter().any(|known| **known == *name) {
            self.undefined.push(name.into());
        }
    }

    /// Adds what a constant read by an expression of class `scope` was made
    /// from. Whoever reads the expression has that class.
    fn add(&mut self, other: &Sources, scope: &str) {
        for (index, class) in &other.classes {
            let is_own = class.upgrade().is_some_and(|class| class.name == scope);
            if !is_own && !self.reads_class(*index) {
                self.classes.push((*index, class.clone()));
            }
        }
        for name in &other.undefined {
            self.add_undefined(name);
        }
    }

    fn hold(&self, classes: &ClassTable) -> bool {
        self.classes
            .iter()
            .all(|(index, class)| classes.declares(*index, class))
    }

    /// Whether what holds now does so until the request ends.
    #[inline]
    pub(crate) fn last(&self) -> bool {
        self.undefined.is_empty()
    }
}

/// Reads `other` into the sources of an expression of class `scope`, which
/// has none left once it read something of the request.
pub(crate) fn read_into(sources: &mut Option<Sources>, other: Option<&Sources>, scope: &str) {
    match (sources.as_mut(), other) {
        (Some(sources), Some(other)) => sources.add(other, scope),
        _ => *sources = None,
    }
}

struct Kept {
    value: Value,
    sources: Sources,
}

/// The value of one constant expression, once a request found it to be the
/// same for all.
#[derive(Default)]
pub(crate) struct SharedValue(OnceCell<Box<Kept>>);

impl SharedValue {
    /// The value, if it is the one that the request of `classes` has for the
    /// expression at any time.
    #[inline]
    pub(crate) fn get(&self, classes: &ClassTable) -> Option<&Value> {
        let kept = self.0.get()?;
        (kept.sources.last() && kept.sources.hold(classes)).then_some(&kept.value)
    }

    /// The value that evaluating the expression now would give, and what it
    /// was made from. Unless those sources [last](Sources::last), it is not
    /// what an earlier read in this request gave.
    pub(crate) fn evaluated_now(
        &self,
        classes: &ClassTable,
        constants: &ConstantTable,
    ) -> Option<(&Value, &Sources)> {
        let kept = self.0.get()?;
        (kept.sources.hold(classes) && !constants.defines_any(&kept.sources.undefined))
            .then_some((&kept.value, &kept.sources))
    }

    /// Keeps the value of an expression with these sources. `false` when the
    /// request has to remember it too.
    pub(crate) fn keep(&self, value: &Value, sources: Option<&Sources>) -> bool {
        let Some(sources) = sources.filter(|sources| sources.classes.len() <= MAX_CLASSES) else {
            return false;
        };
        // At its memory limit a request gets cut strings, right before it fails.
        if memory::is_exceeded() {
            return false;
        }
        let _uncharged = ActiveGuard::enter(Rc::new(Cell::new(BudgetSnapshot::UNTRACKED)));
        let kept = Kept {
            value: outliving(value),
            sources: sources.clone(),
        };
        self.0.set(Box::new(kept)).is_ok() && sources.last()
    }
}

/// `value` in arrays that belong to no request: an array holds on to the
/// memory budget of the request that made it.
fn outliving(value: &Value) -> Value {
    let Value::Array(array) = value else {
        return value.clone();
    };
    let mut copy = PhpArray::with_capacity(array.len());
    for (key, value) in array.iter() {
        copy.insert(key, outliving(value));
    }
    Value::from(copy)
}
