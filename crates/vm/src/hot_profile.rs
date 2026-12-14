//! Function entries by request-local number, resolved to AOT keys at teardown.

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::{Arc, Mutex};

use foldhash::HashMap;

use crate::code_table::FunctionIndex;

/// Process-wide result. Worker threads submit their totals when they exit.
#[derive(Clone, Default)]
pub struct HotProfileSink(Arc<Mutex<HotProfile>>);

impl HotProfileSink {
    pub fn worker(&self) -> Rc<HotProfileWorker> {
        Rc::new(HotProfileWorker {
            sink: self.clone(),
            profile: RefCell::default(),
        })
    }

    /// Take the results after the CLI VM or all server workers have finished.
    pub fn take(&self) -> HotProfile {
        std::mem::take(&mut *self.0.lock().unwrap())
    }
}

/// One worker's completed VM totals. PHP execution touches only VM-local counters.
pub struct HotProfileWorker {
    sink: HotProfileSink,
    profile: RefCell<HotProfile>,
}

impl Drop for HotProfileWorker {
    fn drop(&mut self) {
        let functions = std::mem::take(&mut self.profile.get_mut().functions);
        if !functions.is_empty() {
            let mut profile = self.sink.0.lock().unwrap();
            for entry in functions.into_values() {
                profile.add(
                    entry.source_hash,
                    entry.ordinal,
                    entry.calls,
                    entry.dynamic_ops,
                    &entry.name,
                    &entry.unit,
                );
            }
        }
    }
}

pub(crate) struct HotRecorder {
    pub(crate) worker: Rc<HotProfileWorker>,
    pub(crate) counts: Vec<u64>,
    pub(crate) ops: Vec<u64>,
}

impl HotRecorder {
    pub(crate) fn new(worker: Rc<HotProfileWorker>) -> Self {
        Self {
            worker,
            counts: Vec::new(),
            ops: Vec::new(),
        }
    }

    pub(crate) fn record(&mut self, function: FunctionIndex) {
        let index = function.index();
        if self.counts.len() <= index {
            self.counts.resize(index + 1, 0);
        }
        self.counts[index] += 1;
    }
}

impl HotProfileWorker {
    pub(crate) fn collect(&self, collect: impl FnOnce(&mut HotProfile)) {
        collect(&mut self.profile.borrow_mut());
    }
}

#[derive(Default)]
pub struct HotProfile {
    functions: HashMap<([u8; 16], u32), HotFunction>,
}

pub struct HotFunction {
    pub source_hash: [u8; 16],
    pub ordinal: u32,
    pub calls: u64,
    /// Bytecode fetches in the offline profiling loop, including loop iterations.
    pub dynamic_ops: u64,
    pub name: String,
    pub unit: String,
}

impl HotProfile {
    pub(crate) fn add(
        &mut self,
        source_hash: [u8; 16],
        ordinal: u32,
        calls: u64,
        dynamic_ops: u64,
        name: &str,
        unit: &str,
    ) {
        let entry = self
            .functions
            .entry((source_hash, ordinal))
            .or_insert_with(|| HotFunction {
                source_hash,
                ordinal,
                calls: 0,
                dynamic_ops: 0,
                name: name.to_owned(),
                unit: unit.to_owned(),
            });
        entry.calls += calls;
        entry.dynamic_ops += dynamic_ops;
        // Two files with identical bytes share a native body. Pick their
        // display metadata consistently regardless of worker completion order.
        if (unit, name) < (&entry.unit, &entry.name) {
            entry.unit = unit.to_owned();
            entry.name = name.to_owned();
        }
    }

    /// Return the untrimmed total and the smallest sorted prefix covering
    /// the requested whole percentage (100 includes every recorded body).
    pub fn into_coverage(self, percentage: u8) -> (u64, Vec<HotFunction>) {
        let mut functions: Vec<_> = self.functions.into_values().collect();
        functions.sort_unstable_by_key(|f| (std::cmp::Reverse(f.calls), f.source_hash, f.ordinal));
        let total: u64 = functions.iter().map(|f| f.calls).sum();
        let threshold = (u128::from(total) * u128::from(percentage)).div_ceil(100);
        let mut covered = 0;
        functions.retain(|f| {
            let include = covered < threshold;
            covered += u128::from(f.calls);
            include
        });
        (total, functions)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn workers_merge_and_coverage_keeps_the_smallest_sorted_prefix() {
        let sink = HotProfileSink::default();
        let first = sink.worker();
        first.collect(|profile| {
            profile.add([2; 16], 0, 3, 7, "{main}", "/z.php");
            profile.add([1; 16], 2, 3, 7, "third", "/a.php");
            profile.add([1; 16], 1, 3, 7, "second", "/a.php");
        });
        let second = sink.worker();
        second.collect(|profile| {
            profile.add([2; 16], 0, 1, 7, "{main}", "/b.php");
            profile.add([3; 16], 1, 1, 7, "fourth", "/c.php");
        });
        drop(first);
        drop(second);
        let full = sink.take();
        let mut trimmed = HotProfile::default();
        for entry in full.functions.values() {
            trimmed.add(
                entry.source_hash,
                entry.ordinal,
                entry.calls,
                entry.dynamic_ops,
                &entry.name,
                &entry.unit,
            );
        }
        let (total, entries) = full.into_coverage(100);
        assert_eq!(total, 11);
        assert_eq!(
            entries
                .iter()
                .map(|f| (f.source_hash[0], f.ordinal, f.calls))
                .collect::<Vec<_>>(),
            [(2, 0, 4), (1, 1, 3), (1, 2, 3), (3, 1, 1)]
        );
        assert_eq!(entries[0].unit, "/b.php");
        let (total, entries) = trimmed.into_coverage(50);
        assert_eq!(total, 11);
        assert_eq!(entries.iter().map(|f| f.calls).collect::<Vec<_>>(), [4, 3]);
    }

    #[test]
    fn recycling_resolves_counts_before_reusing_function_indices() {
        use crate::code_table::CodeTable;

        let sink = HotProfileSink::default();
        let mut code = CodeTable::default();
        code.set_hot_profile(sink.worker());
        let make_unit = |source, name| Arc::new(phera_compiler::compile(source, name).unwrap());
        let first = make_unit("<?php echo 1;", "first.php");
        let second = make_unit("<?php echo 2;", "second.php");
        let trait_names = code.trait_method_names();
        let first_main = code.load(&first);
        code.record_hot(first_main);
        code.rollback_to_snapshot(0, 0, &trait_names, false);
        let second_main = code.load(&second);
        assert_eq!(first_main, second_main);
        code.record_hot(second_main);
        code.record_hot(second_main);
        drop(code);

        let (total, entries) = sink.take().into_coverage(100);
        assert_eq!(total, 3);
        assert_eq!(
            (entries[0].unit.as_str(), entries[0].calls),
            ("second.php", 2)
        );
        assert_eq!(
            (entries[1].unit.as_str(), entries[1].calls),
            ("first.php", 1)
        );
    }

    #[tokio::test]
    async fn recording_keeps_interpreted_function_entries_with_native_registry() {
        use crate::native_aot::{
            CompiledBodyPair, CompiledExit, NativeAbi, NativeAotCtx, NativeAotRegistry,
        };

        fn compiled<const G: bool>(
            _: &mut NativeAotCtx<'_, '_, G>,
            _: usize,
            _: u32,
        ) -> CompiledExit {
            panic!("hot recording must enter interpreted PHP frames");
        }

        let unit = Arc::new(
            phera_compiler::compile("<?php function noop() {} noop(); noop();", "native.php")
                .unwrap(),
        );
        let hash = unit.source_hash.unwrap();
        let body = CompiledBodyPair::new(compiled::<false>, compiled::<true>);
        let native = NativeAotRegistry::new(NativeAbi {
            cli: [0; 16],
            web: [0; 16],
        })
        .with_fn(hash, 0, body)
        .with_fn(hash, 1, body);
        let sink = HotProfileSink::default();
        let mut vm = crate::Vm::new(Arc::new(phera_extension_api::Registry::new()));
        vm.set_native_registry(Arc::new(native));
        vm.set_hot_profile(sink.worker());
        assert_eq!(vm.run(unit).await, 0);
        drop(vm);
        let (total, entries) = sink.take().into_coverage(100);
        assert_eq!(total, 3);
        assert_eq!((entries[0].ordinal, entries[0].calls), (1, 2));
        assert_eq!((entries[1].ordinal, entries[1].calls), (0, 1));
    }
}
