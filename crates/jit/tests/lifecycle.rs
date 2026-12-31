//! A separate test binary so the process counters and /proc observations
//! cannot include another concurrent test compiling a function.
#![cfg(all(
    target_pointer_width = "64",
    any(target_arch = "x86_64", target_arch = "aarch64")
))]

use phera_bytecode::{BinaryOp, Code, Instruction as I, Reg, Target};
use phera_jit::{Request, live_code, run};
use phera_value::Value;

#[cfg(target_os = "linux")]
fn memory() -> (usize, usize) {
    let maps = std::fs::read_to_string("/proc/self/maps").unwrap();
    let executable = maps
        .lines()
        .filter(|line| {
            let mut fields = line.split_whitespace();
            let permissions = fields.nth(1);
            assert!(!matches!(permissions, Some("rwxp" | "rwxs")), "{line}");
            permissions == Some("r-xp") && fields.nth(2) == Some("0")
        })
        .count();
    let status = std::fs::read_to_string("/proc/self/status").unwrap();
    let rss = status
        .lines()
        .find(|line| line.starts_with("VmRSS:"))
        .unwrap()
        .split_whitespace()
        .nth(1)
        .unwrap()
        .parse()
        .unwrap();
    (executable, rss)
}

#[test]
fn worker_cache_survives_more_than_64_bodies_and_releases_all_mappings() {
    assert_eq!(live_code(), (0, 0));
    #[cfg(target_os = "linux")]
    let before = memory();
    for round in 0..12 {
        std::thread::spawn(move || {
            // Exceed the old capacity on each independent worker.
            let codes: Vec<Code> = (0..128)
                .map(|i| {
                    vec![
                        I::Nop,
                        I::BinaryInt {
                            op: BinaryOp::Add,
                            dst: Reg(0),
                            lhs: Reg(0),
                            rhs: i + 1,
                        },
                        I::BinaryInt {
                            op: BinaryOp::Modulo,
                            dst: Reg(1),
                            lhs: Reg(0),
                            rhs: if i % 2 == 0 { 0 } else { 7 },
                        },
                        I::Jump { target: Target(1) },
                        I::ReturnNull,
                    ]
                    .into()
                })
                .collect();
            for (i, code) in codes.iter().enumerate() {
                let mut slots = [Some(Value::Int(round)), None];
                let execute = || {
                    run(
                        Request {
                            loops: None,
                            function: None,
                            snapshot: None,
                            code,
                            ip: 1,
                            slots: &slots,
                            constants: &[],
                            budget: 5,
                            name: "stress",
                            resolve: &|_| None,
                        },
                        |_| None,
                    )
                };
                let result = execute().or_else(execute).expect("must run native code");
                let steps = if i % 2 == 0 { 1 } else { 5 };
                assert_eq!(
                    (result.ip, result.work),
                    if steps == 1 { (2, 0) } else { (1, 5) }
                );
                result.commit(|r, v| slots[r] = v);
                assert!(matches!(slots[0],Some(Value::Int(n)) if n==round+steps*(i as i64+1)));
                let (modules, bytes) = live_code();
                assert_eq!(modules, i + 1);
                assert!((1..=16 * 1024 * 1024).contains(&bytes));
                #[cfg(target_os = "linux")]
                if i % 16 == 15 {
                    let (maps, rss) = memory();
                    assert!(
                        maps <= before.0 + codes.len() + 1,
                        "{maps} executable mappings"
                    );
                    assert!(rss <= before.1 + 64 * 1024, "{rss} KiB");
                }
            }
        })
        .join()
        .unwrap();
        assert_eq!(live_code(), (0, 0));
        #[cfg(target_os = "linux")]
        {
            let after = memory();
            assert_eq!(before.0, after.0);
            assert!(after.1 <= before.1 + 64 * 1024);
        }
    }
}
