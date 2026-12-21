//! A worker thread that serves a classic site loads the same compiled file in
//! every request. Loading again reuses what the first load made (function
//! facts, names, literals), so nothing a request does to its own copy may be
//! visible to the next request.

use std::sync::Arc;

use phera_bytecode::{CompiledUnit, UnitMetadata};
use phera_extension_api::Registry;
use phera_vm::Vm;

fn numbered(source: &str, name: &str) -> Arc<CompiledUnit> {
    let mut unit = phera_compiler::compile(source, name).expect("valid PHP");
    unit.metadata = Some(Arc::new(UnitMetadata::new(&unit)));
    Arc::new(unit)
}

async fn request(unit: &Arc<CompiledUnit>) -> (i32, Vec<u8>) {
    let mut vm = Vm::new(Arc::new(Registry::new()));
    let status = vm.run(unit.clone()).await;
    (status, vm.output)
}

const COUNTER: &str = r#"<?php
const ITEMS = ['a' => 1, 'b' => [2, 3]];
class Counter {
    const TABLE = ['x' => 10];
    public static int $calls = 0;
    public int $n = 0;
    public function bump(int $by = 1): int { return $this->n += $by; }
    public static function remember(): int { static $seen = 0; return ++$seen; }
}
function tally(array $values): int {
    $sum = 0;
    foreach ($values as $value) { $sum += $value; }
    return $sum;
}
$list = ITEMS;
$list['b'][] = 4;
$counter = new Counter;
Counter::$calls++;
echo tally($list['b']), ',', $counter->bump(5), ',', $counter->bump(), ',',
    Counter::$calls, ',', Counter::remember(), ',', Counter::remember(), ',',
    Counter::TABLE['x'], ',', ITEMS['b'][1], "\n";
"#;

#[tokio::test(flavor = "current_thread")]
async fn each_request_starts_from_the_files_own_values() {
    let unit = numbered(COUNTER, "counter.php");
    let expected = b"9,5,6,1,1,2,10,3\n".to_vec();
    for round in 0..4 {
        let (status, output) = request(&unit).await;
        assert_eq!(status, 0, "round {round}");
        assert_eq!(output, expected, "round {round}");
    }
}

#[tokio::test(flavor = "current_thread")]
async fn files_loaded_in_turn_keep_their_own_templates() {
    let first = numbered(COUNTER, "one.php");
    let second = numbered(
        r#"<?php
function greet(string $name = 'world'): string { return "hello $name"; }
$names = ['php', 'phera'];
$names[] = greet();
foreach ($names as $name) { echo greet($name), ','; }
echo greet(), "\n";
"#,
        "two.php",
    );
    let expected_second = b"hello php,hello phera,hello hello world,hello world\n".to_vec();
    for _ in 0..3 {
        assert_eq!(request(&first).await.1, b"9,5,6,1,1,2,10,3\n".to_vec());
        assert_eq!(request(&second).await.1, expected_second);
    }
}

#[tokio::test(flavor = "current_thread")]
async fn a_replaced_file_does_not_reuse_the_old_one() {
    let old = numbered(
        "<?php function v(): int { return 1; } echo v();",
        "same.php",
    );
    assert_eq!(request(&old).await.1, b"1".to_vec());
    drop(old);
    let new = numbered(
        "<?php function v(): int { return 2; } echo v();",
        "same.php",
    );
    assert_eq!(request(&new).await.1, b"2".to_vec());
    assert_eq!(request(&new).await.1, b"2".to_vec());
}
