//! The boot run, the kept state, and requests that continue from it.
//!
//! ```php
//! require __DIR__.'/../vendor/autoload.php';
//! $app = require __DIR__.'/../bootstrap/app.php';   // the boot run does this
//! Phera\snapshot();                                   // ... and stops here
//! $app->handleRequest(Request::capture());            // every request does this
//! ```
//!
//! The runtime runs the boot with [`Vm::boot`], without a request. If the
//! script calls `Phera\snapshot()`, the result is a [`Snapshot`]; every
//! request is then [`Snapshot::fork`] followed by [`Vm::resume`], which
//! continues after the call with `true` as its result. A boot that reaches
//! the end of the script without the call tells the runtime that this
//! application does not snapshot.

use phera_value::WeakValue;
use std::cell::{Cell, RefCell};
use std::pin::pin;
use std::rc::{Rc, Weak};
use std::sync::Arc;

use phera_bytecode::CompiledUnit;
use phera_value::{SnapshotLayout, Value};

use super::SnapshotMode;
use crate::Vm;
use crate::classes::{Class, ClassTable};
use crate::code_table::CodeTable;

/// Maximum number of warm `CodeTable`/`ClassTable::local` pairs kept per
/// snapshot so steady-state and burst requests (up to the 32-VM worker cap)
/// skip cloning thousands of `FunctionFacts` + atomic `Arc`s while bounding
/// idle memory.
const MAX_RECYCLED_TABLES: usize = 32;

type GraphSlot = Rc<Cell<Option<phera_value::PreparedGraph>>>;

/// The table pool can be refilled before the request drops its globals.
/// Keep a second handle until the VM drops its extension state and roots.
/// An overlapping checkout cannot reuse the slot and takes a fresh fork.
pub(super) struct GraphGuard(pub(super) GraphSlot);

impl Drop for GraphGuard {
    fn drop(&mut self) {
        let graph = self.0.take().and_then(phera_value::PreparedGraph::seal);
        self.0.set(graph);
    }
}

/// Immutable-world tables reused across clean forks of the same snapshot.
pub(crate) struct RecycledTables {
    pub(super) graph: Option<GraphSlot>,
    pub(crate) code: CodeTable,
    pub(crate) local_classes: Vec<Option<Rc<Class>>>,
}

/// Carried by a forked `Vm` so its teardown can roll back and return tables
/// back to the originating snapshot's recycle pool. Uses a `Weak` handle so a
/// replaced snapshot frees immediately with zero cycles.
pub(crate) struct CodeRecycle {
    plan: Option<Rc<phera_value::RecyclePlan>>,
    pub(super) graph: Option<GraphSlot>,
    pub(super) arrays: Vec<WeakValue<phera_value::PhpArray>>,
    pool: Weak<RefCell<Vec<RecycledTables>>>,
    units_len: usize,
    functions_len: usize,
    trait_names: Rc<Vec<(u32, Rc<str>)>>,
    declared_classes: usize,
    local_classes_len: usize,
    aliases_len: usize,
    user_functions: usize,
}

impl CodeRecycle {
    pub(crate) fn try_return(self, code: &mut CodeTable, classes: &mut ClassTable) {
        let Some(pool) = self.pool.upgrade() else {
            return;
        };
        let Ok(mut pool) = pool.try_borrow_mut() else {
            return;
        };
        if pool.len() >= MAX_RECYCLED_TABLES {
            return;
        }
        if code.units_len() < self.units_len
            || code.functions_len() < self.functions_len
            || classes.declared_len() < self.declared_classes
            || classes.local_len() < self.local_classes_len
        {
            return;
        }
        // A panic can leave a table half changed.
        if std::thread::panicking() {
            return;
        }
        let new_functions = code.names.user_len() != self.user_functions;
        let edited_file = code.rollback_to_snapshot(
            self.units_len,
            self.functions_len,
            &self.trait_names,
            (self.user_functions, new_functions),
            classes,
            (
                self.declared_classes,
                classes.aliases_len() != self.aliases_len,
            ),
        );
        if edited_file {
            // The old compile would live on in the tables that wait.
            for tables in pool.iter_mut() {
                tables
                    .code
                    .forget_files_aside(self.units_len, self.functions_len);
            }
        }
        let placeholder = code.detached();
        let recycled_code = std::mem::replace(code, placeholder);
        let local_classes =
            classes.rollback_local_for_recycle(self.declared_classes, self.local_classes_len);
        let graph = self.graph.and_then(|slot| {
            let ids = classes.ids_handle();
            let graph = self.plan?.collect(&mut classes.objects, ids, self.arrays)?;
            slot.set(Some(graph));
            Some(slot)
        });
        pool.push(RecycledTables {
            graph,
            code: recycled_code,
            local_classes,
        });
    }
}

/// The state of a booted application, kept by one worker thread.
pub struct Snapshot {
    pub(super) dependencies: super::dependencies::Dependencies,
    /// Never run again: it is only copied.
    pub(crate) frozen: Box<Vm>,
    /// Warm `CodeTable` and `ClassTable::local` tables returned by clean
    /// finished forks of this snapshot.
    pub(crate) recycled: Rc<RefCell<Vec<RecycledTables>>>,
    pub(crate) layout: SnapshotLayout,
}

impl Snapshot {
    pub(crate) fn new(mut frozen: Box<Vm>, layout: SnapshotLayout) -> Self {
        if cfg!(feature = "borrowed-output-calls") {
            frozen.code.link_string_arguments(
                &frozen.classes,
                &frozen.class_states,
                &frozen.enum_cases,
            );
        }
        Self {
            frozen,
            dependencies: Default::default(),
            recycled: Rc::new(RefCell::new(Vec::new())),
            layout,
        }
    }
}

/// How a boot run ended.
pub enum BootOutcome {
    /// The script called `Phera\snapshot()`.
    Snapshot(Box<Snapshot>),
    /// The script ended without calling it, with this exit status; what it
    /// printed is in [`Vm::output`].
    Finished(i32),
    /// The script called it, but the state could not be kept: the message
    /// of the `Phera\SnapshotException` it threw.
    Refused(String),
}

impl Vm {
    /// Registers how a fork gets the VM's own request state: all of it is
    /// caches, which a fork fills again.
    pub fn register_state_forks(registry: &mut phera_extension_api::Registry) {
        use phera_extension_api::fresh_state;
        registry.fork_state::<crate::reflection::AttributeCallSite>(fresh_state);
        registry.fork_state::<crate::reflection::initializers::InitializerCode>(fresh_state);
        registry.fork_state::<crate::serialization::property_index::PropertyCache>(fresh_state);
        registry.fork_state::<phera_extension_api::ProcessCancellation>(fresh_state);
        phera_extension_api::register_cycle_fork(registry);
        registry.fork_state::<crate::request_callbacks::ResourceFinalizers>(
            phera_extension_api::copy_state::<crate::request_callbacks::ResourceFinalizers>,
        );
    }

    /// Sets what `Phera\snapshot()` does: nothing on the command line, keep
    /// the state in a boot run.
    pub fn set_snapshot_mode(&mut self, mode: SnapshotMode) {
        self.snapshot.mode = mode;
    }

    /// Whether this VM is a fork of a snapshot: [`Vm::resume`] runs it.
    pub fn is_fork(&self) -> bool {
        self.snapshot.mode == SnapshotMode::Forked
    }

    /// Every file this VM included, the entry script first.
    pub fn included_files(&self) -> Vec<String> {
        self.include_state.files().cloned().collect()
    }

    /// Whether a classic request called `Phera\snapshot()`.
    pub fn snapshot_called(&self) -> bool {
        self.snapshot.called
    }

    /// Runs the script without a request, until it calls `Phera\snapshot()`
    /// or ends.
    pub async fn boot(&mut self, unit: Arc<CompiledUnit>) -> BootOutcome {
        self.snapshot.mode = SnapshotMode::Boot;
        let status = self.run(unit).await;
        if self.debugger.is_some() {
            self.finish_debugger().await;
        }
        match (self.snapshot.taken.take(), self.snapshot.refused.take()) {
            (Some(snapshot), _) => BootOutcome::Snapshot(snapshot),
            (None, Some(message)) => BootOutcome::Refused(message),
            (None, None) => BootOutcome::Finished(status),
        }
    }

    /// Runs an entry script and returns its top-level return value without
    /// running shutdown/teardown so the caller can inspect the returned object
    /// (such as a `Phera\Http\Router`) and freeze a [`Snapshot`] of the VM.
    pub async fn boot_returning(&mut self, unit: Arc<CompiledUnit>) -> Result<Value, (i32, bool)> {
        if let Err(error) = self.load_entry_unit(&unit) {
            self.unwind(error);
            let status = self.end_script(crate::request_end::ScriptEnd::Fatal).await;
            return Err((status, false));
        }
        match self.interpret(0).await {
            Ok(value) => Ok(value),
            Err(error) => {
                if matches!(
                    &error,
                    phera_extension_api::NativeError::Unwind(payload)
                        if payload.0.is::<crate::request_end::Exit>()
                ) {
                    return Err((self.status, true));
                }
                let mut error = self.materialize_error(error);
                if let Err(failure) = self.run_destructors().await {
                    error = self.materialize_error(failure);
                }
                let end = crate::request_end::ScriptEnd::of(&error);
                self.report_uncaught(error).await;
                let status = self.end_script(end).await;
                Err((status, false))
            }
        }
    }

    /// Freezes the current idle VM state into a [`Snapshot`] that can be
    /// forked into isolated persistent instances.
    pub fn freeze_snapshot(&self) -> Result<Snapshot, String> {
        let (frozen, layout) = self
            .fork_vm_for_snapshot()
            .map_err(|refusal| format!("{}: {}", refusal.class, refusal.reason))?;
        Ok(Snapshot::new(frozen, layout))
    }

    /// Invokes a PHP callable directly on this VM (used by persistent router
    /// workers to dispatch matched requests without re-running an entry script).
    pub async fn call_callable(
        &mut self,
        callable: &Value,
        arguments: Vec<Value>,
    ) -> phera_extension_api::NativeResult {
        <Self as phera_extension_api::Context>::call(self, callable, arguments).await
    }

    /// Continues a fork after `Phera\snapshot()` and runs the request to
    /// its end, as [`Vm::run`] does; returns the exit status.
    pub async fn resume(&mut self) -> i32 {
        if let Some(destination) = self.snapshot.resume {
            self.set(destination, Value::Bool(true));
        }
        let memory = self.call_stack.memory.budget();
        self.execution_time
            .clone()
            .track(memory, pin!(self.run_script_body()))
            .await
    }
}

impl Snapshot {
    /// The state a request starts from: a copy that shares nothing a
    /// script can change with the snapshot or with other requests.
    pub fn fork(&self) -> Result<Box<Vm>, String> {
        let mut recycled = self.recycled.borrow_mut().pop();
        // The guard is dropped after all request roots. Until then the slot
        // is shared and the graph inside it has not been sealed for reuse.
        let graph = self.layout.recycle.as_ref().map(|_| {
            recycled
                .as_mut()
                .and_then(|tables| tables.graph.take())
                .filter(|slot| Rc::strong_count(slot) == 1)
                .unwrap_or_default()
        });
        let recycle = CodeRecycle {
            plan: self.layout.recycle.clone(),
            graph,
            arrays: Vec::new(),
            pool: Rc::downgrade(&self.recycled),
            units_len: self.frozen.code.units_len(),
            functions_len: self.frozen.code.functions_len(),
            trait_names: self.frozen.code.trait_method_names(),
            declared_classes: self.frozen.classes.declared_len(),
            local_classes_len: self.frozen.classes.local_len(),
            aliases_len: self.frozen.classes.aliases_len(),
            user_functions: self.frozen.code.names.user_len(),
        };
        self.frozen
            .fork_vm_with(recycled, Some(&self.layout), Some(recycle))
            .map(|(vm, _)| vm)
            .map_err(|refusal| format!("{}: {}", refusal.class, refusal.reason))
    }

    /// The value of a global variable at the call.
    pub fn global(&self, name: &str) -> Option<Value> {
        self.frozen.global(name)
    }

    /// Every file the boot run included, the entry script first: when one
    /// of them changes, the snapshot is out of date.
    pub fn included_files(&self) -> Vec<String> {
        self.frozen.include_state.files().cloned().collect()
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use phera_extension_api::Registry;

    use super::*;

    #[tokio::test]
    async fn snapshot_recycles_clean_tables_and_isolates_pure_arrays() {
        let source = r#"<?php
            define('APP_CFG', ['env' => 'prod', 'nested' => ['a' => 1, 'b' => 2]]);
            class Boxed {
                public const TAG = ['v' => 7];
                public array $cfg;
                public function __construct() {
                    $this->cfg = ['nested' => ['x' => 10]];
                }
            }
            $box = new Boxed();
            Phera\snapshot();
            $box->cfg['nested']['x'] += 5;
            echo $box->cfg['nested']['x'], ':', APP_CFG['nested']['a'], ':', Boxed::TAG['v'];
        "#;
        let unit = Arc::new(phera_compiler::compile(source, "recycle-clean.php").unwrap());
        let mut boot = Vm::new(Arc::new(Registry::new()));
        let BootOutcome::Snapshot(snapshot) = boot.boot(unit).await else {
            panic!("expected snapshot");
        };
        assert_eq!(snapshot.recycled.borrow().len(), 0);

        let mut first = snapshot.fork().unwrap();
        assert_eq!(first.resume().await, 0);
        assert_eq!(first.output, b"15:1:7");
        first.recycle();
        drop(first);
        assert_eq!(snapshot.recycled.borrow().len(), 1);

        let mut second = snapshot.fork().unwrap();
        assert_eq!(snapshot.recycled.borrow().len(), 0);
        assert_eq!(second.resume().await, 0);
        assert_eq!(second.output, b"15:1:7");
        second.recycle();
        drop(second);
        assert_eq!(snapshot.recycled.borrow().len(), 1);
    }

    #[tokio::test]
    async fn recycled_forks_resolve_classes_and_static_paths_in_the_current_request() {
        let source = r#"<?php
            class Root {
                public static array $values = ['01' => ['x' => 'a']];
                public function read() {
                    if ($this instanceof Child) echo static::class, static::TAG;
                    echo self::$values['01']['x'];
                    self::$values['01']['x'] .= '!';
                }
            }
            Phera\snapshot();
            if (!empty($GLOBALS['FIRST'])) {
                class Child extends Root { const TAG = '1'; }
            } else {
                class Child extends Root { const TAG = '2'; }
            }
            $child = new Child;
            $child->read();
            $child->read();
        "#;
        let unit = Arc::new(phera_compiler::compile(source, "recycle-path.php").unwrap());
        let mut boot = Vm::new(Arc::new(Registry::new()));
        let BootOutcome::Snapshot(snapshot) = boot.boot(unit).await else {
            panic!("expected snapshot");
        };
        for (first, expected) in [(true, "Child1aChild1a!"), (false, "Child2aChild2a!")] {
            let mut fork = snapshot.fork().unwrap();
            fork.set_global("FIRST", Value::Bool(first));
            assert_eq!(fork.resume().await, 0);
            assert_eq!(fork.output, expected.as_bytes());
            fork.recycle();
        }
    }

    #[tokio::test]
    async fn dirty_fork_rolls_back_and_isolates_recycled_tables() {
        let source = r#"<?php
            class Base {}
            Phera\snapshot();
            if (!empty($GLOBALS['DECLARE_EXTRA'])) {
                class RequestOnly {}
            }
            echo class_exists('RequestOnly', false) ? 'yes' : 'no';
        "#;
        let unit = Arc::new(phera_compiler::compile(source, "recycle-dirty.php").unwrap());
        let mut boot = Vm::new(Arc::new(Registry::new()));
        let BootOutcome::Snapshot(snapshot) = boot.boot(unit).await else {
            panic!("expected snapshot");
        };

        let mut dirty = snapshot.fork().unwrap();
        dirty.set_global("DECLARE_EXTRA", Value::Bool(true));
        assert_eq!(dirty.resume().await, 0);
        assert_eq!(dirty.output, b"yes");
        dirty.recycle();
        drop(dirty);
        assert_eq!(snapshot.recycled.borrow().len(), 1);

        // Next fork reuses the rolled-back tables and must not see `RequestOnly`.
        let mut clean = snapshot.fork().unwrap();
        assert_eq!(snapshot.recycled.borrow().len(), 0);
        assert_eq!(clean.resume().await, 0);
        assert_eq!(clean.output, b"no");
    }

    #[tokio::test]
    async fn fast_numeric_writes_cannot_escape_a_prepared_fork() {
        let source = r#"<?php
            class Numbers { public int $n = 2; public float $f = 0.0; public int $unset; }
            $numbers = new Numbers;
            Phera\snapshot();
            echo $numbers->n;
        "#;
        let unit = Arc::new(phera_compiler::compile(source, "numbers.php").unwrap());
        let mut boot = Vm::new(Arc::new(Registry::new()));
        let BootOutcome::Snapshot(snapshot) = boot.boot(unit).await else {
            panic!("expected snapshot");
        };
        for change in 0..=4 {
            let mut vm = snapshot.fork().unwrap();
            let object = vm.classes.objects[0].upgrade().unwrap();
            assert_eq!(object.read_slot_int_fast(0), Some(2));
            assert_eq!(object.read_slot_copy_fast(1), (4, 0.0_f64.to_bits()));
            assert_eq!(object.read_slot_copy_fast(2), (0, 0));
            match change {
                0 => assert!(object.write_slot_int_fast(0, 3, false)),
                1 => assert!(object.write_slot_float_fast(1, -0.0, false)),
                2 => assert!(object.write_slot_int_fast(2, 4, true)),
                3 => assert_eq!(object.inc_dec_slot_int_fast(0, 1, false), Some(3)),
                _ => {}
            }
            drop(object);
            vm.recycle();
        }
    }

    #[tokio::test]
    async fn prepared_objects_are_exclusive_and_keep_their_edges() {
        let source = r#"<?php
            class Link { public ?Link $next = null; public int $n = 2; }
            $head = new Link;
            $head->next = new Link;
            $head->next->next = $head;
            $list = [$head, $head->next];
            Phera\snapshot();
            if (!empty($GLOBALS['CHANGE'])) ++$list[1]->n;
            echo $head->next === $list[1] && $list[1]->next === $head ? $head->next->n : 0;
        "#;
        let unit = Arc::new(phera_compiler::compile(source, "prepared.php").unwrap());
        let mut boot = Vm::new(Arc::new(Registry::new()));
        let BootOutcome::Snapshot(snapshot) = boot.boot(unit).await else {
            panic!("expected snapshot");
        };
        let mut first = snapshot.fork().unwrap();
        let pointer = first.classes.objects[0].as_ptr();
        assert_eq!(first.resume().await, 0);
        assert_eq!(first.output, b"2");
        first.recycle();
        drop(first);
        assert!(holds_graph(&snapshot));
        let mut second = snapshot.fork().unwrap();
        assert_eq!(pointer, second.classes.objects[0].as_ptr());
        let mut concurrent = snapshot.fork().unwrap();
        assert_ne!(pointer, concurrent.classes.objects[0].as_ptr());
        second.set_global("CHANGE", Value::Bool(true));
        assert_eq!(second.resume().await, 0);
        assert_eq!(second.output, b"3");
        second.recycle();
        drop(second);
        assert_eq!(concurrent.resume().await, 0);
        assert_eq!(concurrent.output, b"2");

        // A host can retain PHP values after the request. They must never
        // become handles on the next request, even through the same list.
        let escaped = concurrent.global("list").unwrap();
        concurrent.recycle();
        drop(concurrent);
        let mut third = snapshot.fork().unwrap();
        let Value::Array(list) = escaped else {
            panic!()
        };
        let Some(Value::Object(head)) = list.values().next() else {
            panic!()
        };
        assert_ne!(
            phera_value::Shared::as_ptr(head),
            third.classes.objects[0].as_ptr()
        );
        let weak = third.classes.objects[0].clone();
        assert_eq!(third.resume().await, 0);
        assert_eq!(third.output, b"2");
        third.recycle();
        drop(third);
        assert!(weak.upgrade().is_none());
        let fourth = snapshot.fork().unwrap();
        assert_ne!(weak.as_ptr(), fourth.classes.objects[0].as_ptr());
    }

    /// The snapshot of `source`, which `boot` may add state of the host to.
    async fn snapshot_of(source: &str, boot: impl FnOnce(&mut Vm)) -> Box<Snapshot> {
        let unit = Arc::new(phera_compiler::compile(source, "reuse.php").unwrap());
        let mut vm = Vm::new(Arc::new(Registry::new()));
        boot(&mut vm);
        let BootOutcome::Snapshot(snapshot) = vm.boot(unit).await else {
            panic!("expected snapshot");
        };
        snapshot
    }

    fn pointers(vm: &Vm) -> Vec<*const phera_value::Object> {
        vm.classes.objects.iter().map(WeakValue::as_ptr).collect()
    }

    fn holds_graph(snapshot: &Snapshot) -> bool {
        let pool = snapshot.recycled.borrow();
        let slot = pool[0].graph.as_ref().unwrap();
        let graph = slot.take();
        let held = graph.is_some();
        slot.set(graph);
        held
    }

    #[tokio::test]
    async fn graph_slot_reuse_waits_for_the_previous_request_to_drop() {
        let snapshot = snapshot_of("<?php class A {} $a = new A; Phera\\snapshot();", |_| {}).await;
        let mut first = snapshot.fork().unwrap();
        first.recycle();
        let busy = Rc::downgrade(snapshot.recycled.borrow()[0].graph.as_ref().unwrap());
        let mut second = snapshot.fork().unwrap();
        assert!(busy.upgrade().is_some());
        drop(first);
        assert!(busy.upgrade().is_none());
        second.recycle();
        drop(second);
        let sealed = Rc::downgrade(snapshot.recycled.borrow()[0].graph.as_ref().unwrap());
        let third = snapshot.fork().unwrap();
        assert!(sealed.upgrade().is_some());
        drop(third);
    }

    #[tokio::test]
    async fn a_request_leaves_the_objects_it_did_not_change() {
        let source = r#"<?php
            class Part { public $n = 1; public $of; public $list = []; }
            class Closes { public $n = 1; function __destruct() { echo '~'; } }
            $whole = new Part;                      // #1
            $whole->of = new Part;                  // #2
            $whole->list = [new Part, [new Part]];  // #3 #4
            $whole->of->of = $whole;
            $closes = new Closes;                   // #5
            $whole->of->list = function () use ($whole) { return $whole->n; };  // #6
            Phera\snapshot();
            $change = $GLOBALS['CHANGE'] ?? '';
            if ($change === 'child') $whole->of->n = 'changed';
            if ($change === 'array') $whole->list[1][] = 'more';
            if ($change === 'gone') $whole->list = null;
            if ($change === 'number') $whole->n = 7;
            $new = new Part;
            echo $whole->n, $whole->of->n, isset($whole->list) ? 2 : 0,
                isset($whole->list[1][1]) ? 2 : (isset($whole->list[1][0]) ? 1 : 0),
                $closes->n, ($whole->of->list)(), $whole->of->of === $whole ? 'y' : 'n';
        "#;
        let snapshot = snapshot_of(source, |_| {}).await;
        let mut vm = snapshot.fork().unwrap();
        // #5 ends with its destructor in every request. The next one makes it
        // anew, at an address that only the allocator decides.
        for (change, output, ended) in [
            ("child", "1changed2111y~", &[5][..]),
            ("array", "112211y~", &[5]),
            ("", "112111y~", &[5]),
            ("gone", "110011y~", &[3, 4, 5]),
            ("number", "712117y~", &[5]),
            ("", "112111y~", &[5]),
        ] {
            let before = pointers(&vm);
            assert_eq!(before.len(), 6);
            vm.set_global("CHANGE", Value::from(change));
            assert_eq!(vm.resume().await, 0);
            assert_eq!(String::from_utf8_lossy(&vm.output), output, "{change}");
            let is_gone = |id: &usize| vm.classes.objects[id - 1].strong_count() == 0;
            let gone: Vec<_> = (1..=6).filter(is_gone).collect();
            assert_eq!(gone, ended, "after {change}");
            vm.recycle();
            drop(vm);
            assert!(holds_graph(&snapshot), "after {change}");
            vm = snapshot.fork().unwrap();
            let after = pointers(&vm);
            for id in (1..=6).filter(|id| !ended.contains(id)) {
                assert_eq!(after[id - 1], before[id - 1], "#{id} after {change}");
            }
        }
    }

    /// A reference that lost its other owners does not make a request copy
    /// the object again; one that is shared does.
    #[tokio::test]
    async fn a_reference_with_one_owner_is_a_plain_value_in_the_snapshot() {
        let source = r#"<?php
            class Bag {
                public $items = [1];
                public ?int $count = 1;
                public $d; public $e; public $f;   // more than fit inline
            }
            $sorted = new Bag;                              // #1
            $r = &$sorted->items; $c = &$sorted->count; unset($r, $c);
            $aliased = new Bag; $alias = &$aliased->items;  // #2
            $twins = new Bag; $twins->d = &$twins->e;       // #3
            $emptied = new Bag; $r = &$emptied->items;      // #4
            unset($emptied->items, $r); $emptied->items = 1;
            class Two { public $a = 1; public $b = 2; }
            $inline = new Two; $r = &$inline->a; unset($r); // #5
            Phera\snapshot();
            $alias[] = 2; $b = &$sorted->count; $b = 7;
            echo $sorted->items[0], $sorted->count, $aliased->items[1], $inline->a;
        "#;
        let snapshot = snapshot_of(source, |_| {}).await;
        let plan = snapshot.layout.recycle.clone().unwrap();
        let kept: Vec<_> = (1..=5).filter(|&id| plan.keeps(id)).collect();
        assert_eq!(kept, [1, 4, 5]);
        for _ in 0..3 {
            let mut vm = snapshot.fork().unwrap();
            assert_eq!(vm.resume().await, 0);
            assert_eq!(vm.output, b"1721");
            vm.recycle();
        }
    }

    /// The host keeps a value of its own beside the script's, which is
    /// dropped with the VM and must not look like a handle that got away.
    #[tokio::test]
    async fn the_hosts_own_handles_end_with_the_vm() {
        let source = r#"<?php
            $resolver = function () { return 1; };
            Phera\snapshot();
            echo $resolver();
        "#;
        let mut snapshot = snapshot_of(source, |_| {}).await;
        snapshot.frozen.websocket_resolver = snapshot.global("resolver");
        for _ in 0..3 {
            let mut vm = snapshot.fork().unwrap();
            assert_eq!(vm.resume().await, 0);
            assert_eq!(vm.output, b"1");
            vm.recycle();
            drop(vm);
            assert!(holds_graph(&snapshot));
        }
    }

    /// An array inside an unchanged object that something still holds.
    #[tokio::test]
    async fn an_array_that_outlives_the_request_is_not_used_again() {
        let source = r#"<?php
            class Row { public $cells; public $n = 1; }
            $row = new Row;
            $row->cells = ['deep' => [new Row]];
            Phera\snapshot();
            $cells = $row->cells['deep'];
            echo $row->cells['deep'][0]->n;
        "#;
        let snapshot = snapshot_of(source, |_| {}).await;
        let mut vm = snapshot.fork().unwrap();
        assert_eq!(vm.resume().await, 0);
        let escaped = vm.global("cells").unwrap();
        vm.recycle();
        drop(vm);
        assert!(!holds_graph(&snapshot));
        let Value::Array(cells) = &escaped else {
            panic!()
        };
        let Some(Value::Object(row)) = cells.values().next() else {
            panic!()
        };
        let next = snapshot.fork().unwrap();
        assert!(!pointers(&next).contains(&phera_value::Shared::as_ptr(row)));
    }
}
