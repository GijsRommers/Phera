//! Function entries by request-local number, resolved to AOT keys at teardown.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::rc::Rc;
use std::sync::{Arc, Mutex};

use foldhash::HashMap;

use crate::code_table::FunctionIndex;

/// What a function did while the profile was recorded.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Work {
    /// How often it was called.
    pub calls: u64,
    /// How many of its instructions ran, which also tells how often its
    /// loops went round.
    pub steps: u64,
}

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
                    entry.work,
                    &entry.name,
                    &entry.unit,
                    entry.classes,
                );
            }
        }
    }
}

pub(crate) struct HotRecorder {
    pub(crate) worker: Rc<HotProfileWorker>,
    pub(crate) counts: Vec<Work>,
    /// The class of every method that came from a trait.
    pub(crate) classes: HashMap<u32, String>,
}

impl HotRecorder {
    pub(crate) fn new(worker: Rc<HotProfileWorker>) -> Self {
        Self {
            worker,
            counts: Vec::new(),
            classes: HashMap::default(),
        }
    }

    pub(crate) fn of(&mut self, function: FunctionIndex) -> &mut Work {
        let index = function.index();
        if self.counts.len() <= index {
            self.counts.resize(index + 1, Work::default());
        }
        &mut self.counts[index]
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
    pub work: Work,
    pub name: String,
    pub unit: String,
    /// For a trait's method, how often it was called in each class that has
    /// it from the trait.
    pub classes: BTreeMap<String, u64>,
}

impl HotProfile {
    pub(crate) fn add(
        &mut self,
        source_hash: [u8; 16],
        ordinal: u32,
        work: Work,
        name: &str,
        unit: &str,
        classes: impl IntoIterator<Item = (String, u64)>,
    ) {
        let entry = self
            .functions
            .entry((source_hash, ordinal))
            .or_insert_with(|| HotFunction {
                source_hash,
                ordinal,
                work: Work::default(),
                name: name.to_owned(),
                unit: unit.to_owned(),
                classes: BTreeMap::new(),
            });
        entry.work.calls += work.calls;
        entry.work.steps += work.steps;
        for (class, calls) in classes {
            *entry.classes.entry(class).or_default() += calls;
        }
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
        functions
            .sort_unstable_by_key(|f| (std::cmp::Reverse(f.work.calls), f.source_hash, f.ordinal));
        let total: u64 = functions.iter().map(|f| f.work.calls).sum();
        let threshold = (u128::from(total) * u128::from(percentage)).div_ceil(100);
        let mut covered = 0;
        functions.retain(|f| {
            let include = covered < threshold;
            covered += u128::from(f.work.calls);
            include
        });
        (total, functions)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn called(calls: u64) -> Work {
        Work { calls, steps: 0 }
    }

    #[test]
    fn workers_merge_and_coverage_keeps_the_smallest_sorted_prefix() {
        let sink = HotProfileSink::default();
        let first = sink.worker();
        first.collect(|profile| {
            profile.add([2; 16], 0, called(3), "{main}", "/z.php", None);
            profile.add([1; 16], 2, called(3), "third", "/a.php", None);
            profile.add([1; 16], 1, called(3), "second", "/a.php", None);
        });
        let second = sink.worker();
        second.collect(|profile| {
            profile.add([2; 16], 0, called(1), "{main}", "/b.php", None);
            profile.add([3; 16], 1, called(1), "fourth", "/c.php", None);
        });
        drop(first);
        drop(second);
        let full = sink.take();
        let mut trimmed = HotProfile::default();
        for entry in full.functions.values() {
            trimmed.add(
                entry.source_hash,
                entry.ordinal,
                entry.work,
                &entry.name,
                &entry.unit,
                None,
            );
        }
        let (total, entries) = full.into_coverage(100);
        assert_eq!(total, 11);
        assert_eq!(
            entries
                .iter()
                .map(|f| (f.source_hash[0], f.ordinal, f.work.calls))
                .collect::<Vec<_>>(),
            [(2, 0, 4), (1, 1, 3), (1, 2, 3), (3, 1, 1)]
        );
        assert_eq!(entries[0].unit, "/b.php");
        let (total, entries) = trimmed.into_coverage(50);
        assert_eq!(total, 11);
        assert_eq!(
            entries.iter().map(|f| f.work.calls).collect::<Vec<_>>(),
            [4, 3]
        );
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
        let classes = crate::Vm::new(Default::default()).classes;
        let first_main = code.load(&first);
        code.record_hot(first_main);
        code.rollback_to_snapshot(0, 0, &trait_names, (0, false), &classes, (0, false));
        let second_main = code.load(&second);
        assert_eq!(first_main, second_main);
        code.record_hot(second_main);
        code.record_hot(second_main);
        drop(code);

        let (total, entries) = sink.take().into_coverage(100);
        assert_eq!(total, 3);
        assert_eq!(
            (entries[0].unit.as_str(), entries[0].work.calls),
            ("second.php", 2)
        );
        assert_eq!(
            (entries[1].unit.as_str(), entries[1].work.calls),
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
        assert_eq!((entries[0].ordinal, entries[0].work.calls), (1, 2));
        assert_eq!((entries[1].ordinal, entries[1].work.calls), (0, 1));
        assert!(entries.iter().all(|entry| entry.work.steps > 0));
    }

    #[tokio::test]
    async fn a_method_of_a_trait_is_counted_by_class() {
        let source =
            "<?php trait T { function f() { echo 1; } } class A { use T; } class B { use T; }
            (new A)->f(); (new B)->f(); (new B)->f();";
        let unit = Arc::new(phera_compiler::compile(source, "traits.php").unwrap());
        let sink = HotProfileSink::default();
        let mut vm = crate::Vm::new(Arc::new(phera_extension_api::Registry::new()));
        vm.set_hot_profile(sink.worker());
        assert_eq!(vm.run(unit).await, 0);
        drop(vm);
        let (_, entries) = sink.take().into_coverage(100);
        assert_eq!(entries[0].work.calls, 3);
        let classes: Vec<_> = entries[0].classes.iter().collect();
        assert_eq!(classes, [(&"A".to_owned(), &1), (&"B".to_owned(), &2)]);
        assert!(entries[1].classes.is_empty());
    }
}
