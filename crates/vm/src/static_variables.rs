//! Function static variables retain their reference identity between calls.

use phera_value::Value;

use crate::references::StaticKey;

/// Storage is separate from globals: a static belongs to one compiled function.
pub(crate) struct StaticVariables {
    /// The first slot of each initialized function, plus one. Most functions
    /// have no statics and need only the zero entry.
    starts: Vec<usize>,
    values: Vec<Option<Value>>,
}

impl StaticVariables {
    pub(crate) fn new() -> Self {
        Self {
            starts: Vec::new(),
            values: Vec::new(),
        }
    }

    pub(crate) fn get(&self, key: &StaticKey) -> Option<&Value> {
        let start = self.starts.get(key.function.index())?.checked_sub(1)?;
        self.values.get(start + usize::from(key.variable))?.as_ref()
    }

    /// The caller supplies a reference cell shared with the initializing local.
    pub(crate) fn insert(&mut self, key: StaticKey, count: usize, value: Value) {
        let function = key.function.index();
        if self.starts.len() <= function {
            self.starts.resize(function + 1, 0);
        }
        let start = &mut self.starts[function];
        if *start == 0 {
            *start = self.values.len() + 1;
            self.values.resize(self.values.len() + count, None);
        }
        self.values[*start - 1 + usize::from(key.variable)] = Some(value);
    }
}

impl crate::snapshot::ForkCopy for StaticVariables {
    fn fork_copy(&self, fork: &mut phera_value::Fork<'_>) -> Self {
        StaticVariables {
            starts: self.starts.clone(),
            values: self.values.fork_copy(fork),
        }
    }
}
