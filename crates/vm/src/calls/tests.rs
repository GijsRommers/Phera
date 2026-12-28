//! Storage tests inspect live stack boundaries rather than inferring cleanup from PHP output.

use std::sync::Arc;

use phera_bytecode::CompiledUnit;
use phera_extension_api::{ClassEntry, FunctionEntry, Registry};
use phera_value::Value;

use crate::Vm;
use crate::calls::execution_loop::BatchExit;
use crate::calls::frame::Frame;

/// An asynchronous native checkpoint stops the batch without another PHP frame.
fn test_vm(source: &str) -> (Vm, Arc<CompiledUnit>) {
    let mut registry = Registry::new();
    registry.class(ClassEntry::interface("Throwable"));
    registry.class(ClassEntry {
        interfaces: &["Throwable"],
        ..ClassEntry::class("Exception")
    });
    registry.class(ClassEntry {
        interfaces: &["Throwable"],
        ..ClassEntry::class("Error")
    });
    registry.function(FunctionEntry::asynchronous("checkpoint", &[], |_, _| {
        Box::pin(async {
            tokio::task::yield_now().await;
            Ok(Value::Null)
        })
    }));
    let mut vm = Vm::new(Arc::new(registry));
    let unit = Arc::new(phera_compiler::compile(source, "windows.php").unwrap());
    let main = vm.code.load(&unit);
    for function in &unit.hoisted {
        vm.code.names.insert(
            &unit.functions[function.index()].name,
            vm.code.declared(main, function.index()),
        );
    }
    vm.registers.grow_to(unit.main.registers as usize);
    vm.call_stack.push(Frame::new(main, 0, None));
    (vm, unit)
}

/// Reach the next checkpoint after applying the same unwind algorithm as the async shell.
async fn checkpoint(vm: &mut Vm) -> (usize, usize, usize) {
    let mut work = 0;
    loop {
        match vm.run_batch(0, &mut work) {
            Ok(BatchExit::NativeCall(destination)) => {
                let checkpoint = vm
                    .call_stack
                    .top_callee()
                    .is_some_and(|callee| callee.name.as_ref() == "checkpoint");
                let value = vm.finish_native_window().await.unwrap();
                vm.set(destination, value);
                if checkpoint {
                    return (
                        vm.registers.len(),
                        vm.call_stack.call_depth(),
                        vm.call_stack.depth(),
                    );
                }
            }
            Ok(BatchExit::Yield) => tokio::task::yield_now().await,
            Ok(BatchExit::Instruction(instruction)) => {
                if let Err(error) = vm.dispatch(instruction, 0).await {
                    vm.handle_exception(error, 0).unwrap();
                }
            }
            Err(error) => vm.handle_exception(error, 0).unwrap(),
            _ => panic!("checkpoint was not reached"),
        }
    }
}

/// Ten million ordinary calls must return every live stack to the caller's starting size.
#[tokio::test(flavor = "current_thread")]
async fn ten_million_calls_release_their_windows() {
    let source = "<?php function identity($x){return $x;} checkpoint(); \
        for($i=0;$i<10000000;$i++){identity($i);} checkpoint();";
    let (mut vm, _unit) = test_vm(source);
    let starting = checkpoint(&mut vm).await;
    assert_eq!(checkpoint(&mut vm).await, starting);
    assert_eq!(vm.interpret(0).await.unwrap(), Value::Int(1));
    assert_eq!(
        (
            vm.registers.len(),
            vm.call_stack.call_depth(),
            vm.call_stack.depth()
        ),
        (0, 0, 0)
    );
}

/// A throw in the fifth nested argument discards all five unfinished windows in the catch frame.
#[tokio::test(flavor = "current_thread")]
async fn fifth_nested_argument_releases_preparations() {
    let source = "<?php function f($a,$b){return $b;} function fail(){throw new Exception;} \
        checkpoint(); try{f(1,f(2,f(3,f(4,f(5,fail())))));}catch(Throwable){checkpoint();}";
    let (mut vm, _unit) = test_vm(source);
    let starting = checkpoint(&mut vm).await;
    assert_eq!(checkpoint(&mut vm).await, starting);
}

/// A hundred thousand PHP activations return iteratively, below the public frame limit.
#[tokio::test(flavor = "current_thread")]
async fn hundred_thousand_calls_do_not_use_the_rust_stack() {
    let source = "<?php function descend($n){return $n?descend($n-1):7;} \
        checkpoint(); $result=descend(100000); checkpoint();";
    let (mut vm, _unit) = test_vm(source);
    let starting = checkpoint(&mut vm).await;
    assert_eq!(checkpoint(&mut vm).await, starting);
    // The activations are frames of the interpreter or of Tier 2.
    let tier_two = vm
        .fast_stack
        .as_ref()
        .map_or(0, |fast| fast.frames.capacity());
    assert!(vm.call_stack.frame_capacity().max(tier_two) >= 100_000);
}

/// Entry-limit failure leaves the catching frame usable, with no abandoned window.
#[tokio::test(flavor = "current_thread")]
async fn frame_limit_failure_can_be_caught_and_retried() {
    let source = "<?php function descend($n){return $n?descend($n-1):7;} \
        checkpoint(); try{descend(100000);}catch(Throwable){checkpoint();} \
        descend(3); checkpoint();";
    let (mut vm, _unit) = test_vm(source);
    vm.frame_limit = 100_000;
    let starting = checkpoint(&mut vm).await;
    assert_eq!(checkpoint(&mut vm).await, starting);
    assert_eq!(checkpoint(&mut vm).await, starting);
}

/// Every call of an asynchronous native method or of an intrinsic boxes this
/// future (it was 1,752 bytes); rarer work inside it is boxed on its own.
/// See `interpreter::future_sizes` for the interpreter's futures.
#[test]
fn native_method_future_stays_small() {
    let mut vm = Vm::new(Arc::new(Registry::new()));
    let size = std::mem::size_of_val(&vm.finish_other_native_window(None));
    assert!(
        size <= 768,
        "finish_other_native_window is {size} bytes, over 768"
    );
}

#[test]
fn static_calls_have_independent_cells_across_functions_and_blocks() {
    use crate::unit_caches::{StaticCallCache, StaticCallMode, StaticSite, UnitCache};
    use phera_bytecode::Instruction;

    let calls = "Example::run();".repeat(80);
    let source = format!("<?php {calls} function other() {{ {calls} }}");
    let unit = phera_compiler::compile(&source, "sites.php").unwrap();
    let cache = UnitCache::new(&unit);
    let mut positions = Vec::new();
    let mut start = 1;
    for body in std::iter::once(&unit.main).chain(&unit.functions) {
        for (ip, op) in body.instructions.iter().enumerate() {
            if matches!(op, Instruction::InitStaticCall { .. }) {
                let at = start + ip;
                positions.push(at);
                let site = StaticSite {
                    at: StaticSite::tag(at).unwrap(),
                    scope: 0,
                    call: StaticCallCache {
                        function: crate::code_table::FunctionIndex(at as u32),
                        called: crate::classes::ClassIndex::INVALID,
                        mode: StaticCallMode::Static,
                    },
                };
                cache.remember_static_site(at, site);
            }
        }
        start += body.instructions.len() + 1;
    }
    assert_eq!(positions.len(), 160);
    for at in positions {
        assert_eq!(cache.static_site(at).unwrap().call.function.index(), at);
    }
}

#[tokio::test(flavor = "current_thread")]
async fn alternating_receivers_keep_both_method_outcomes() {
    let source = r#"<?php
        class A { function label() { return "A"; } }
        class B extends A { function label() { return "B"; } }
        function show($object) { echo $object->label(); }
        $a = new A; $b = new B;
        show($a); show($b); show($a); show($b);
    "#;
    let unit = Arc::new(phera_compiler::compile(source, "methods.php").unwrap());
    let mut vm = Vm::new(Arc::new(Registry::new()));
    assert_eq!(vm.run(unit.clone()).await, 0);
    assert_eq!(vm.output, b"ABAB");
    let local = unit
        .functions
        .iter()
        .position(|f| f.name == "show")
        .unwrap();
    let function = vm.code.index_in(&unit, Some(local));
    let (body, cache, facts) = vm.code.function_parts(function);
    let site = body
        .instructions
        .iter()
        .find_map(|op| match op {
            phera_bytecode::Instruction::CallMethod { site, .. } => Some(*site),
            _ => None,
        })
        .unwrap();
    let primary = cache.site_record(facts, site).unwrap().get();
    let other = cache.alternate_record(facts, site).unwrap().get();
    assert_ne!(primary.class, 0);
    assert_ne!(other.class, 0);
    assert_ne!(primary.class, other.class);
}

#[tokio::test(flavor = "current_thread")]
async fn forwarded_method_keeps_the_wrapper_as_its_fallback() {
    use crate::unit_caches::{ForwardedMethod, MethodExpression, SiteOutcome};

    let source = r#"<?php
        class Calc {
            public int $n = 0;
            function outer(int $a, int $b): int { return $this->inner($a, $b); }
            function inner(int $a, int $b): int { return $a - $b; }
            function apply(int $a): void { $this->add($a); }
            function add(int $a): void { $this->n += $a; }
        }
        function show($object, $a, $b) {
            $sum = 0;
            try {
                for ($i = 0; $i < 70000; $i++) {
                    $sum += $object->outer($a, $b);
                    $object->apply($b);
                }
            } finally { echo $sum, "/", $object->n; }
        }
        show(new Calc, 5, 1);
    "#;
    let unit = Arc::new(phera_compiler::compile(source, "forward.php").unwrap());
    let mut vm = Vm::new(Arc::new(Registry::new()));
    assert_eq!(vm.run(unit.clone()).await, 0);
    assert_eq!(vm.output, b"280000/70000");
    let local = unit
        .functions
        .iter()
        .position(|f| f.name == "show")
        .unwrap();
    let (_, cache, facts) = vm.code.function_parts(vm.code.index_in(&unit, Some(local)));
    let record = cache
        .site_record(facts, phera_bytecode::MethodSiteId(0))
        .unwrap();
    let SiteOutcome::Expression {
        function,
        expression: MethodExpression::Forward { target, .. },
    } = record.get().outcome
    else {
        panic!("forwarding site did not resolve both methods");
    };
    assert_eq!(vm.code.function(function).name, "Calc::outer");
    assert_eq!(vm.code.function(target).name, "Calc::inner");
    let write = cache
        .site_record(facts, phera_bytecode::MethodSiteId(1))
        .unwrap();
    let SiteOutcome::Expression {
        function,
        expression:
            MethodExpression::Forward {
                target,
                plan: ForwardedMethod::Write(_),
            },
    } = write.get().outcome
    else {
        panic!("forwarded property write did not retain its plan");
    };
    assert_eq!(vm.code.function(function).name, "Calc::apply");
    assert_eq!(vm.code.function(target).name, "Calc::add");
}

#[tokio::test(flavor = "current_thread")]
async fn property_arguments_and_returned_lists_keep_the_current_receiver() {
    use crate::unit_caches::{ForwardedMethod, MethodExpression, SiteOutcome};
    let source = r#"<?php
        class Reading {
            protected int $n = 8;
            private const OFFSET = 7;
            private function scale(int $value): int { return $value + 1; }
            function shifted(): int { return self::OFFSET - $this->scale($this->n); }
            function pair(): array { return [$this->n, "units"]; }
            function advance(): void { ++$this->n; }
        }
        function show($object) {
            try {
                for ($i = 0; $i < 3; ++$i) {
                    $n = $object->shifted();
                    $pair = $object->pair();
                    echo $n, "/", $pair[0], $pair[1], " ";
                    $object->advance();
                }
            } finally { echo "done"; }
        }
        show(new Reading);
    "#;
    let unit = Arc::new(phera_compiler::compile(source, "reading.php").unwrap());
    let mut vm = Vm::new(Arc::new(Registry::new()));
    assert_eq!(vm.run(unit.clone()).await, 0);
    assert_eq!(vm.output, b"-2/8units -3/9units -4/10units done");
    let local = unit
        .functions
        .iter()
        .position(|f| f.name == "show")
        .unwrap();
    let (_, cache, facts) = vm.code.function_parts(vm.code.index_in(&unit, Some(local)));
    let outcome = |index| {
        cache
            .site_record(facts, phera_bytecode::MethodSiteId(index))
            .unwrap()
            .get()
            .outcome
    };
    assert!(matches!(
        outcome(0),
        SiteOutcome::Expression {
            expression: MethodExpression::Forward {
                plan: ForwardedMethod::Apply(_),
                ..
            },
            ..
        }
    ));
    assert!(matches!(
        outcome(1),
        SiteOutcome::Expression {
            expression: MethodExpression::List(_),
            ..
        }
    ));
}
