"""Measure incremental user-mode instructions per PHP operation on Linux."""

import argparse
import csv
import os
from pathlib import Path
from statistics import median
import subprocess
import tempfile


PROGRAM = """<?php
class Readout {
    public function __construct(public int $n) {}
    function plus(int $a, int $b): int { return $a + $b; }
    function nested(int $a, int $b): int { return $this->plus($a, $b); }
    function read(): int { return $this->n; }
    function readThrough(): int { return $this->read(); }
    function length(string $s): int { return strlen($s); }
    function lengthThrough(string $s): int { return $this->length($s); }
    function change(int $delta): void { $this->n += $delta; }
    function changeThrough(int $delta): void { $this->change($delta); }
    function choose(string $s, int $n): string { return $n > 0 ? $s : ''; }
}
function plus(int $a, int $b): int { return $a + $b; }
function measure($n, $x, $r, $v, $s) {
    $sum = 0;
    try {
        for ($i = 0; $i < $n; ++$i) {
            OPERATION
        }
    } finally {
        ++$sum;
    }
    return $sum + ($r->n - 3);
}
echo measure((int)$argv[1], 3, new Readout(3), 4, str_repeat("a", 3)), "\\n";
"""

# Each control computes the same value as its paired expression.
CASES = {
    "local": ("$sum += $x;", None, 3),
    "property": ("$sum += $r->n;", "local", 3),
    "sum": ("$sum += $x + $v;", None, 7),
    "function": ("$sum += plus($x, $v);", "sum", 7),
    "method": ("$sum += $r->plus($x, $v);", "sum", 7),
    "nested": ("$sum += $r->nested($x, $v);", "method", 7),
    "getter": ("$sum += $r->read();", "property", 3),
    "nested-getter": ("$sum += $r->readThrough();", "getter", 3),
    "length": ("$sum += $r->length($s);", "local", 3),
    "nested-string": ("$sum += $r->lengthThrough($s);", "length", 3),
    "change": ("$r->change($x);", None, 3),
    "nested-write": ("$r->changeThrough($x);", "change", 3),
    # Keep the inner call and its evaluation order identical in each pair.
    # Unlike a forwarding method, the inner result becomes an argument.
    "first-sum": ("$sum += $r->length($s) + $v;", None, 7),
    "first-function": ("$sum += plus($r->length($s), $v);", "first-sum", 7),
    "first-method": ("$sum += $r->plus($r->length($s), $v);", "first-sum", 7),
    "last-sum": ("$sum += $v + $r->length($s);", None, 7),
    "last-function": ("$sum += plus($v, $r->length($s));", "last-sum", 7),
    "last-method": ("$sum += $r->plus($v, $r->length($s));", "last-sum", 7),
    "chosen-length": ("$sum += strlen($r->choose($s, $v));", None, 3),
    "chosen-method": ("$sum += $r->length($r->choose($s, $v));", "chosen-length", 3),
}
EVENTS = ("instructions:u", "cycles:u", "branches:u")


def read_counts(command, script, count, factor):
    report = script.with_suffix(".csv")
    result = subprocess.run(
        ["perf", "stat", "-x,", "-o", report, "-e", ",".join(EVENTS),
         "--", *command, script, str(count)],
        env=dict(os.environ, LC_ALL="C", XDEBUG_MODE="off"),
        check=True, stdout=subprocess.PIPE,
    )
    if result.stdout != f"{count * factor + 1}\n".encode():
        raise SystemExit(f"Unexpected output for {command[0]} {script.name}: {result.stdout!r}")
    with report.open() as stream:
        counts = {row[2]: row[0] for row in csv.reader(stream) if len(row) >= 3}
    try:
        return [int(counts[event]) for event in EVENTS]
    except (KeyError, ValueError):
        raise SystemExit(f"Missing perf counters for {command[0]}: {counts}") from None


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("phera")
    parser.add_argument("--php", default=os.environ.get("PHERA_PHP", "php"))
    parser.add_argument("--rounds", type=int, default=5)
    args = parser.parse_args()
    if args.rounds < 1:
        parser.error("--rounds must be positive")
    version = subprocess.check_output([args.php, "-r", "echo PHP_VERSION;"], text=True)
    if not version.startswith("8.5."):
        parser.error(f"Set PHERA_PHP to PHP 8.5 (found {version})")
    engines = {
        "Phera": [args.phera],
        "PHP": [args.php, "-d", "opcache.enable_cli=1", "-d", "opcache.jit=disable",
                "-d", "opcache.file_update_protection=0"],
    }
    short, long = 2000, 202000
    samples = {(name, engine): [] for name in CASES for engine in engines}
    with tempfile.TemporaryDirectory() as directory:
        for name, (statement, _, _) in CASES.items():
            program = PROGRAM.replace("OPERATION", statement)
            (Path(directory) / f"{name}.php").write_text(program)
        for trial in range(args.rounds):
            order = -1 if trial % 2 else 1
            for name, (_, _, factor) in list(CASES.items())[::order]:
                script = Path(directory) / f"{name}.php"
                for engine, command in list(engines.items())[::order]:
                    # Subtract process startup and compilation before comparing loops.
                    counts = {
                        n: read_counts(command, script, n, factor)
                        for n in (short, long)[::order]
                    }
                    samples[name, engine].append([
                        (a - b) / (long - short)
                        for a, b in zip(counts[long], counts[short])
                    ])

    print("operation control engine instructions cycles branches")
    for name, (_, control, _) in CASES.items():
        if control is None:
            continue
        for engine in engines:
            deltas = [
                [a - b for a, b in zip(case, base)]
                for case, base in zip(samples[name, engine], samples[control, engine])
            ]
            print(name, control, engine, *(f"{median(col):.1f}" for col in zip(*deltas)))


if __name__ == "__main__":
    main()
