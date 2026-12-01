//! A native call builds the frame of its warning only when it raises one.
//!
//! With a PHP error handler installed, a successful native call copies none
//! of its arguments; a warning still shows its native frame to the handler,
//! to `debug_backtrace()` inside it and to an exception it throws, with the
//! arguments as PHP 8.5 shows them: before a conversion the warning is about,
//! after a string conversion done in place, and a `#[\SensitiveParameter]`
//! argument as a `SensitiveParameterValue`.

use phera_runtime::Runtime;
use tempfile::tempdir;

/// The output of `code`, with the script's directory left out, as the
/// expected output was recorded.
fn run(code: &str) -> String {
    let dir = tempdir().unwrap();
    // The path PHP reports: on macOS the temporary directory is a link.
    let path = dir.path().canonicalize().unwrap();
    let script = path.join("native_traces.php");
    std::fs::write(&script, code).unwrap();
    let result = Runtime::new()
        .run_file_blocking(&script, &[], None)
        .expect("run");
    let prefix = format!("{}/", path.display());
    String::from_utf8(result.output)
        .unwrap()
        .replace(&prefix, "")
}

/// Recorded with `php -n native_traces.php` (PHP 8.5).
#[test]
fn native_warning_frames_match_php() {
    let output = run(include_str!("native_traces/native_traces.php"));
    let expected = include_str!("native_traces/native_traces.out");
    let differences = output
        .lines()
        .zip(expected.lines())
        .enumerate()
        .filter(|(_, (got, want))| got != want)
        .map(|(line, (got, want))| format!("line {}:\n  got  {got}\n  want {want}", line + 1))
        .collect::<Vec<_>>();
    assert!(
        differences.is_empty() && output.lines().count() == expected.lines().count(),
        "{}\n\nfull output:\n{output}",
        differences.join("\n")
    );
}

/// Warnings of asynchronous native bodies (file access, iconv), and of
/// natives called from callbacks of `array_map` and `array_filter`, keep
/// their frames. Recorded with PHP 8.5.
#[test]
fn nested_and_asynchronous_native_warnings_keep_their_frames() {
    let output = run(r#"<?php
set_error_handler(function ($no, $str) {
    $frames = [];
    foreach (array_slice(debug_backtrace(), 1) as $frame) {
        $frames[] = $frame['function'] . '(' . implode(', ', array_map(
            fn ($v) => is_object($v) ? get_class($v) : (is_array($v) ? 'array' : var_export($v, true)),
            $frame['args'] ?? []
        )) . ')';
    }
    echo "$str: ", implode(' <- ', $frames), "\n";
    return true;
});
var_dump(file_get_contents('/phera-missing/file'));
var_dump(@iconv('UTF-8', 'ASCII', "caf\xc3\xa9"));
$mapped = array_map(fn ($x) => str_repeat('-', $x), [1.5, 2]);
echo implode(',', $mapped), "\n";
$filtered = array_filter(['x', 'yy'], fn ($s) => strlen(str_pad($s, 2.5)) > 0);
echo count($filtered), "\n";
"#);
    assert_eq!(
        output,
        "file_get_contents(/phera-missing/file): Failed to open stream: No such file or directory: \
         file_get_contents('/phera-missing/file')\n\
         bool(false)\n\
         iconv(): Detected an illegal character in input string: iconv('UTF-8', 'ASCII', 'caf\u{e9}')\n\
         bool(false)\n\
         Implicit conversion from float 1.5 to int loses precision: \
         str_repeat('-', 1.5) <- {closure:native_traces.php:15}(1.5) <- array_map(Closure, array)\n\
         -,--\n\
         Implicit conversion from float 2.5 to int loses precision: \
         str_pad('x', 2.5) <- {closure:native_traces.php:17}('x') <- array_filter(array, Closure)\n\
         Implicit conversion from float 2.5 to int loses precision: \
         str_pad('yy', 2.5) <- {closure:native_traces.php:17}('yy') <- array_filter(array, Closure)\n\
         2\n"
    );
}
