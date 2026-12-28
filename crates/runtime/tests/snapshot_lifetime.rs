//! Keep this probe in its own test process. RSS and descriptor counts include
//! all threads, so unrelated tests could otherwise obscure a leak.

#![forbid(unsafe_code)]

use phera_value::Shared;
use std::rc::Rc;

use phera_runtime::{BootReport, Runtime};
use phera_value::Value;

#[cfg(target_os = "linux")]
fn resident_kib() -> usize {
    let status = std::fs::read_to_string("/proc/self/status").unwrap();
    let rss = status
        .lines()
        .find(|line| line.starts_with("VmRSS:"))
        .unwrap();
    rss.split_whitespace().nth(1).unwrap().parse().unwrap()
}

#[tokio::test(flavor = "current_thread")]
async fn recycled_forks_release_their_heap_and_request_budget() {
    let site = tempfile::tempdir().unwrap();
    let root = site.path().canonicalize().unwrap();
    let script = root.join("index.php");
    std::fs::write(
        &script,
        r#"<?php
        class Holder { public array $items = []; }
        $input = fopen(__FILE__, 'rb');
        $boot = new Holder;
        Phera\snapshot();
        $payload = [new Holder, str_repeat('x', 65536), $input];
        $boot->items[] = $payload;
        echo fread($input, 2), count($boot->items), strlen($payload[1]);
    "#,
    )
    .unwrap();

    tokio::task::LocalSet::new()
        .run_until(async {
            let worker = Runtime::new().web_worker(0);
            assert!(matches!(
                worker.boot(&script, &root).await,
                BootReport::Snapshot { .. }
            ));
            let mut previous_id = 0;
            let mut baseline = None;
            #[cfg(target_os = "linux")]
            let mut process = None;
            for i in 1..=256 + 4096 {
                let mut vm = worker.fork_snapshot(&script).unwrap().unwrap();
                assert!(vm.is_fork());
                assert_eq!(vm.resume().await, 0);
                assert_eq!(vm.output, b"<?165536");
                let budget = vm.memory_budget();
                let usage = budget.get();
                assert_ne!(usage.id, previous_id);
                previous_id = usage.id;
                assert!(usage.peak >= 65536);
                if i >= 256 {
                    let current = (usage.used, usage.peak);
                    assert_eq!(current, *baseline.get_or_insert(current), "fork {i}");
                }
                // Weak handles observe retention by the worker without keeping
                // the request alive. Check every fork, even during warmup.
                let Value::Array(payload) = vm.global("payload").unwrap() else {
                    panic!("payload")
                };
                let Some(Value::Object(holder)) = payload.value_at(0) else {
                    panic!("holder")
                };
                let Some(Value::Resource(stream)) = payload.value_at(2) else {
                    panic!("stream")
                };
                let object = Shared::downgrade(holder);
                let resource = Shared::downgrade(stream);
                let array = Shared::downgrade(&payload);
                let memory = Rc::downgrade(&budget);
                drop(payload);
                drop(budget);
                vm.recycle();
                drop(vm);
                assert_eq!(object.strong_count(), 0, "object in fork {i}");
                assert_eq!(resource.strong_count(), 0, "resource in fork {i}");
                assert_eq!(array.strong_count(), 0, "array in fork {i}");
                assert_eq!(memory.strong_count(), 0, "budget in fork {i}");

                #[cfg(target_os = "linux")]
                if i >= 256 && (i - 256) % 512 == 0 {
                    let rss = resident_kib();
                    let fds = std::fs::read_dir("/proc/self/fd").unwrap().count();
                    let (start, open) = *process.get_or_insert((rss, fds));
                    eprintln!("fork {i}: RSS {rss} KiB, {fds} descriptors, usage {baseline:?}");
                    assert!(fds <= open);
                    // Allow the allocator two MiB for page retention and noise.
                    assert!(rss <= start + 2048, "RSS at warmup was {start} KiB");
                }
            }
        })
        .await;
}
