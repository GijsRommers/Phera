//! A script runs on a thread of its own, and signals sent to the process
//! still find it as in PHP.
#![cfg(target_os = "linux")]

mod support;

use std::os::unix::process::ExitStatusExt;
use std::process::{Command, Output};

use phera_extension_api::testing::oracle;
use support::Project;

/// What the script does in Phera, and in PHP where there is one.
fn run(source: &str) -> Output {
    let project = Project::new();
    let script = project.write("signals.php", source);
    let output = Command::new(env!("CARGO_BIN_EXE_phera"))
        .arg(&script)
        .output()
        .unwrap();
    if let Some(php) = oracle::find_php() {
        let expected = Command::new(php).arg("-n").arg(&script).output().unwrap();
        assert_eq!(output, expected);
    }
    output
}

#[test]
fn a_blocked_signal_waits_until_the_script_unblocks_it() {
    for signal in ["SIGTERM", "SIGINT"] {
        let output = run(&format!(
            r#"<?php
            // Phera reads files on a thread of their own.
            file_get_contents(__FILE__);
            var_dump(pcntl_sigprocmask(SIG_BLOCK, [{signal}], $old), $old);
            exec('kill -' . {signal} . ' ' . getmypid());
            usleep(50000);
            echo "still running\n";
            pcntl_sigprocmask(SIG_SETMASK, $old);
            usleep(2000000);
            echo "not reached\n";
            "#
        ));
        assert_eq!(
            String::from_utf8_lossy(&output.stdout),
            "bool(true)\narray(0) {\n}\nstill running\n"
        );
        let number = if signal == "SIGTERM" { 15 } else { 2 };
        assert_eq!(output.status.signal(), Some(number), "{output:?}");
    }
}

#[test]
fn a_signal_ends_a_script_that_does_not_block_it() {
    for number in [2, 15] {
        let output = run(&format!(
            "<?php echo 'before'; exec('kill -{number} ' . getmypid()); usleep(2000000); echo 'after';"
        ));
        assert_eq!(output.stdout, b"before");
        assert_eq!(output.status.signal(), Some(number), "{output:?}");
    }
}

#[test]
fn programs_inherit_the_signals_the_script_blocks() {
    let output = run(r#"<?php
        function show() {
            echo exec('grep SigBlk /proc/self/status'), "\n";
            $process = proc_open(['grep', 'SigBlk', '/proc/self/status'], [1 => ['pipe', 'w']], $pipes);
            echo stream_get_contents($pipes[1]);
            proc_close($process);
            passthru('grep SigBlk /proc/self/status');
        }
        show();
        pcntl_sigprocmask(SIG_BLOCK, [SIGTERM]);
        show();
        "#);
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "SigBlk:\t0000000000000000\n".repeat(3) + &"SigBlk:\t0000000000004000\n".repeat(3)
    );
}
