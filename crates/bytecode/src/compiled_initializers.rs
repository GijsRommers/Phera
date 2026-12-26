//! `#[Column(length: self::MAX)]`: the argument is compiled when reflection
//! first reads it, once for all the requests that use the file.

use std::sync::{Arc, OnceLock};

use crate::{CompiledUnit, Constant, ConstantKey};

/// The code of one deferred declaration expression.
#[derive(Debug)]
pub struct CompiledInitializer {
    pub unit: Arc<CompiledUnit>,
    /// The same expression, if a request can have its value without running
    /// that code.
    pub value: Option<InitializerValue>,
}

/// An expression of literals and class constants, such as
/// `['GET', Method::POST]` or `Attribute::TARGET_CLASS | Attribute::IS_REPEATABLE`.
#[derive(Debug)]
pub enum InitializerValue {
    Literal(Constant),
    ClassConstant { class: String, name: String },
    BitwiseOr(Box<[InitializerValue; 2]>),
    Array(Vec<(ConstantKey, InitializerValue)>),
}

/// The code of a file's [`reflection_initializers`], each made on its first
/// read. It depends on nothing but the file's source and on whether the
/// class around the expression is a trait, so every request can share it.
///
/// [`reflection_initializers`]: CompiledUnit::reflection_initializers
#[derive(Debug, Clone)]
pub struct CompiledInitializers {
    /// Two for each expression: outside a trait, then in one.
    slots: Box<[OnceLock<Arc<CompiledInitializer>>]>,
}

impl CompiledInitializers {
    pub(crate) fn new(count: usize) -> Self {
        Self {
            slots: (0..count * 2).map(|_| OnceLock::new()).collect(),
        }
    }

    pub fn get(&self, index: usize, in_trait: bool) -> Option<&Arc<CompiledInitializer>> {
        self.slots.get(index * 2 + usize::from(in_trait))?.get()
    }

    /// Keeps `compiled`, or answers what another thread kept first.
    pub fn keep(
        &self,
        index: usize,
        in_trait: bool,
        compiled: Arc<CompiledInitializer>,
    ) -> Arc<CompiledInitializer> {
        match self.slots.get(index * 2 + usize::from(in_trait)) {
            Some(slot) => slot.get_or_init(|| compiled).clone(),
            None => compiled,
        }
    }
}

/// What is compiled so far says nothing about the file.
impl PartialEq for CompiledInitializers {
    fn eq(&self, other: &Self) -> bool {
        self.slots.len() == other.slots.len()
    }
}

impl Eq for CompiledInitializers {}
