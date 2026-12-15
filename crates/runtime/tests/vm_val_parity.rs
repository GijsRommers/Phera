//! End-to-end PHP 8.5 oracle parity for 8-byte `Copy` `VmVal(u64)`,
//! request-local `VmHeap` slabs, and bitset `rc_bits` frame teardown.
//!
//! Also exercises clean request teardown (which debug-asserts
//! `heap.live_count() == 0` in `request_end.rs`).

use std::path::Path;

use phera_extension_api::testing::oracle;
use phera_runtime::Runtime;

#[test]
fn vm_val_invariants_match_php85_and_leave_zero_leaks() {
    let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/vm_val_parity.php");
    let result = Runtime::new()
        .run_file_blocking(&script, &[], None)
        .expect("run vm_val_parity.php");
    let output = String::from_utf8_lossy(&result.output);
    assert_eq!(result.status, 0, "{output}");
    assert!(output.contains("ALL_DONE"), "{output}");
    let Some(php) = oracle::run_php("vm-val-parity", include_str!("vm_val_parity.php")) else {
        return;
    };
    assert_eq!(output.lines().collect::<Vec<_>>(), php);
}
