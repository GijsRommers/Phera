//! Exercise the CLI's actual debugger connection. The fixture comes from Xdebug 3.5.0.

mod debugger {
    pub(super) mod peer;
    pub(super) mod snapshot;
    pub(super) mod xml;
}

use std::path::{Path, PathBuf};
use std::process::Command;

use debugger::peer::Peer;
use debugger::xml::Normalize;

const FIXTURES: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/debugger");

fn phera_executable() -> PathBuf {
    std::env::var_os("PHERA_DEBUGGER_BIN")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(env!("CARGO_BIN_EXE_phera")))
}

fn phera(port: u16, script: &Path) -> Command {
    let executable = phera_executable();
    let mut command = Command::new(executable);
    command.args([
        "run",
        "--debug",
        "-d",
        &format!("xdebug.client_port={port}"),
    ]);
    command.arg(script);
    command
}

fn xdebug(port: u16, script: &Path, ini: &Path) -> Command {
    let php = phera_extension_api::testing::oracle::find_php().expect("PHP oracle");
    let mut command = Command::new(php);
    command.arg("-c").arg(ini).args([
        "-d",
        "xdebug.mode=debug",
        "-d",
        "xdebug.start_with_request=yes",
        "-d",
        &format!("xdebug.client_port={port}"),
    ]);
    command.arg(script);
    command
}

fn commands(script: &Path, scenario: &str) -> String {
    let uri = url::Url::from_file_path(script).expect("absolute source path");
    scenario.replace("{file}", uri.as_str())
}

enum ScriptResult<'a> {
    Prints(&'a [u8]),
    UncaughtException,
}

fn session(scenario: &str, name: &str, result: ScriptResult<'_>) -> Vec<String> {
    let script = Path::new(FIXTURES).join(format!("{name}.php"));
    let commands = commands(&script, scenario);
    let mut normalize = Normalize::default();
    let (packets, output) = if let Some(ini) = std::env::var_os("PHERA_RECORD_DEBUG_ORACLE") {
        let ini = PathBuf::from(ini);
        Peer::launch(|port| xdebug(port, &script, &ini))
            .expect("Xdebug peer")
            .collect(&commands)
            .expect("Xdebug session")
    } else {
        Peer::launch(|port| phera(port, &script))
            .expect("Phera peer")
            .collect(&commands)
            .expect("Phera session")
    };
    match result {
        ScriptResult::Prints(stdout) => {
            assert!(output.status.success(), "{:?}", output.status);
            assert_eq!(output.stdout, stdout);
        }
        ScriptResult::UncaughtException => assert_eq!(output.status.code(), Some(255)),
    }
    let normalized: Vec<_> = packets
        .iter()
        .map(|xml| normalize.packet(xml, &script.to_string_lossy()))
        .collect();
    if std::env::var_os("PHERA_RECORD_DEBUG_ORACLE").is_some() {
        let path = Path::new(FIXTURES).join(format!("{name}.xdebug.xml"));
        std::fs::write(path, normalized.join("\n") + "\n").expect("write Xdebug fixture");
    }
    normalized
}

#[test]
fn line_breakpoint_inspection_steps_and_eval() {
    let actual = session(
        include_str!("debugger/session.commands"),
        "session",
        ScriptResult::Prints(b"2\n"),
    );
    if std::env::var_os("PHERA_RECORD_DEBUG_ORACLE").is_some() {
        return;
    }
    compare(&actual, include_str!("debugger/session.xdebug.xml"));
}

#[test]
fn condition_generator_native_values_and_exception() {
    let actual = session(
        include_str!("debugger/flow.commands"),
        "flow",
        ScriptResult::Prints(b"27\n"),
    );
    if std::env::var_os("PHERA_RECORD_DEBUG_ORACLE").is_some() {
        return;
    }
    compare(&actual, include_str!("debugger/flow.xdebug.xml"));
}

#[test]
fn uncaught_exception_stops_before_the_request_reports_it() {
    let actual = session(
        include_str!("debugger/uncaught.commands"),
        "uncaught",
        ScriptResult::UncaughtException,
    );
    if std::env::var_os("PHERA_RECORD_DEBUG_ORACLE").is_some() {
        return;
    }
    compare(&actual, include_str!("debugger/uncaught.xdebug.xml"));
}

/// `__get` and its like need no frame when all they do is reach into the
/// object's own array, but a breakpoint in one must stop there.
#[test]
fn breakpoints_stop_in_short_magic_methods() {
    if std::env::var_os("PHERA_RECORD_DEBUG_ORACLE").is_some() {
        return;
    }
    let script = Path::new(FIXTURES).join("magic-methods.php");
    let breakpoints: String = (4..=11)
        .map(|line| format!("breakpoint_set -t line -f {{file}} -n {line}\n"))
        .collect();
    let runs = "run\n".repeat(17);
    for (scenario, stops) in [
        ("run\nstop\n".to_owned(), 0),
        // Each of the eight methods once per round.
        (format!("{breakpoints}{runs}stop\n"), 16),
    ] {
        let (packets, output) = Peer::launch(|port| phera(port, &script))
            .expect("Phera peer")
            .collect(&commands(&script, &scenario))
            .expect("Phera session");
        assert!(output.status.success(), "{:?}", output.status);
        assert_eq!(
            String::from_utf8_lossy(&output.stdout),
            "1truetrue2truetrue\n1truetrue2truetrue\n"
        );
        let stopped = packets
            .iter()
            .filter(|packet| packet.contains(r#"status="break""#));
        assert_eq!(stopped.count(), stops);
    }
}

#[test]
fn built_ins_are_called_again_from_the_same_place() {
    if std::env::var_os("PHERA_RECORD_DEBUG_ORACLE").is_some() {
        return;
    }
    let script = Path::new(FIXTURES).join("native-calls.php");
    let expected = "32253 033xx9\n\
        323\n\
        19251 193xx9\n\
        323\n\
        19252 293xx9\n\
        323\n\
        5false\n\
        ValueError1\n\
        ValueError1\n";
    let (_, output) = Peer::launch(|port| phera(port, &script))
        .expect("Phera peer")
        .collect(&commands(&script, "run\nstop\n"))
        .expect("Phera session");
    assert_eq!(String::from_utf8_lossy(&output.stdout), expected);
    assert!(output.status.success(), "{:?}", output.status);
}

#[test]
fn built_ins_go_on_after_their_callbacks() {
    if std::env::var_os("PHERA_RECORD_DEBUG_ORACLE").is_some() {
        return;
    }
    let script = Path::new(FIXTURES).join("callbacks.php");
    let expected = "[2,3,4]\n{\"0\":1,\"2\":3}\n[1,2,3]\n6\na2b4\n-b-a\n\
        [\"text!\",\"1!\",\"text!\"]\n~~[1,2]\nthrown\n\
        ~[[1,{}]]\n\
        ~~[3,6]\n\
        <Undefined variable $none><Undefined variable $none>2\n\
        ~{\"1\":5}\n\
        falsefalse\n\
        14\n";
    // Without a stop, and with one in each of the three calls of `$add`.
    for (scenario, stops) in [
        ("run\nstop\n", 0),
        (
            "breakpoint_set -t line -f {file} -n 4\nrun\nrun\nrun\nrun\nstop\n",
            3,
        ),
    ] {
        let (packets, output) = Peer::launch(|port| phera(port, &script))
            .expect("Phera peer")
            .collect(&commands(&script, scenario))
            .expect("Phera session");
        assert!(output.status.success(), "{:?}", output.status);
        assert_eq!(String::from_utf8_lossy(&output.stdout), expected);
        let stopped = packets
            .iter()
            .filter(|packet| packet.contains(r#"status="break""#));
        assert_eq!(stopped.count(), stops);
    }
}

/// The interpreter answers functions this small without a frame, except
/// under the debugger.
#[test]
fn breakpoints_stop_in_functions_of_one_statement() {
    if std::env::var_os("PHERA_RECORD_DEBUG_ORACLE").is_some() {
        return;
    }
    let script = Path::new(FIXTURES).join("small_functions.php");
    let lines = [8, 11, 14, 17, 20, 23, 27, 31];
    let mut scenario = String::new();
    for line in lines {
        scenario += &format!("breakpoint_set -t line -f {{file}} -n {line}\n");
    }
    // Each is called twice: the second call finds what the first recorded.
    scenario += &"run\n".repeat(2 * lines.len() + 1);
    scenario += "stop\n";
    let (packets, output) = Peer::launch(|port| phera(port, &script))
        .expect("Phera peer")
        .collect(&commands(&script, &scenario))
        .expect("Phera session");
    assert!(output.status.success(), "{:?}", output.status);
    assert_eq!(output.stdout, b"[7,\"text\",5,true,0,2,2,4]\n");
    let stops: Vec<_> = packets
        .iter()
        .filter(|packet| packet.contains(r#"status="break""#))
        .filter_map(|packet| packet.split_once("lineno=\"")?.1.split('"').next())
        .map(|line| line.parse::<usize>().expect("line number"))
        .collect();
    assert_eq!(stops, lines.repeat(2));
}

#[test]
fn streams_and_programmatic_break() {
    if std::env::var_os("PHERA_RECORD_DEBUG_ORACLE").is_some() {
        return;
    }
    let script = Path::new(FIXTURES).join("streams.php");
    let commands = "stdout -c 1\nstderr -c 2\nrun\ndetach\n";
    let (packets, output) = Peer::launch(|port| phera(port, &script))
        .expect("Phera peer")
        .collect(commands)
        .expect("redirected Phera streams");
    assert!(output.status.success());
    assert_eq!(output.stdout, b"copied\nfinished\n");
    assert!(output.stderr.is_empty());
    assert!(packets.iter().any(|packet| {
        packet.contains(r#"<stream"#)
            && packet.contains(r#"type="stdout""#)
            && packet.contains("Y29waWVkCg==")
    }));
    assert!(packets.iter().any(|packet| {
        packet.contains(r#"<stream"#)
            && packet.contains(r#"type="stderr""#)
            && packet.contains("cmVkaXJlY3RlZAo=")
    }));
    assert!(packets.iter().any(|packet| {
        packet.contains(r#"command="run""#) && packet.contains(r#"status="break""#)
    }));
}

fn compare(actual: &[String], expected: &str) {
    let expected: Vec<_> = expected.lines().collect();
    assert_eq!(actual.len(), expected.len(), "session packet count");
    let init = actual.first().expect("Phera init");
    assert!(init.contains(">Phera</engine>"));
    assert_eq!(
        init.split_once('>').map(|(opening, _)| opening),
        expected
            .first()
            .and_then(|packet| packet.split_once('>'))
            .map(|(opening, _)| opening),
    );
    let differences: Vec<_> = actual
        .iter()
        .zip(expected)
        .enumerate()
        .skip(1)
        .filter(|(_, (packet, expected))| packet.as_str() != *expected)
        .map(|(index, (packet, expected))| {
            format!("Packet {index}\nXdebug: {expected}\nPhera:  {packet}")
        })
        .collect();
    assert!(
        differences.is_empty(),
        "{} packet differences\n{}",
        differences.len(),
        differences.join("\n")
    );
}
