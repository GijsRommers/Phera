//! Freeing a chain of closures that is far deeper than the stack. PHP 8.5
//! itself crashes on this one; the order in which a closure frees what it
//! holds is in `tests/fixtures/closures/release-order.phpt`.

use phera_runtime::Runtime;

#[test]
fn a_very_deep_chain_of_closures_is_freed() {
    let script = std::env::temp_dir().join(format!("phera-closures-{}.php", std::process::id()));
    let source = r#"<?php
        class Box {
            function __construct(public $held) {}
            function reader() { return fn() => $this->held; }
        }
        $closure = fn() => 'end';
        for ($i = 0; $i < 100000; $i++) {
            $previous = $closure;
            $closure = match ($i % 3) {
                0 => fn() => $previous,
                1 => (new Box([$previous]))->reader(),
                2 => function () use (&$previous) {},
            };
            unset($previous);
        }
        $closure = null;
        echo 'freed';"#;
    std::fs::write(&script, source).expect("write the script");
    let result = Runtime::new().run_file_blocking(&script, &[], None);
    let _ = std::fs::remove_file(&script);
    assert_eq!(result.expect("run").output, b"freed");
}
