#!/usr/bin/env python3
"""Check CLI output byte for byte and report median whole-process wall time."""
import argparse
import os
from pathlib import Path
import re
import shlex
import statistics
import subprocess
import time

ROOT = Path(__file__).resolve().parent
CASES = ["mandelbrot", "n-body", "spectral-norm", "fannkuch-redux", "binary-trees",
         "sieve", "matrix", "json-crypto-regex", "ecosystem"]


def measure(command, script, case):
    env = dict(os.environ, BENCH_CASE=case)
    start = time.perf_counter()
    output = subprocess.check_output([*command, script], env=env)
    return output, (time.perf_counter() - start) * 1000


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--php", default=os.getenv("PHERA_PHP", "php"))
    parser.add_argument("--candidate", default="phera", help="CLI command, e.g. 'frankenphp php-cli'")
    parser.add_argument("--rounds", type=int, default=3)
    parser.add_argument("--cases", nargs="+", choices=CASES, default=CASES)
    parser.add_argument("--zend", type=Path, help="also time an existing Zend/bench.php")
    args = parser.parse_args()
    if args.rounds < 1:
        parser.error("rounds must be positive")
    commands = [[args.php], shlex.split(args.candidate)]
    version = subprocess.check_output([args.php, "-r", "echo PHP_VERSION;"]).decode()
    if not version.startswith("8.5."):
        parser.error(f"Set PHERA_PHP to PHP 8.5 (found {version})")
    print(f"case PHP-{version}-ms {args.candidate}-ms SHA-256")
    for case in args.cases:
        script = ROOT / ("bench-ecosystem-patterns.php" if case == "ecosystem" else "cpu-calc/compute.php")
        times = [[], []]
        expected = None
        for i in range(args.rounds):
            for index in (i % 2, 1 - i % 2):
                output, ms = measure(commands[index], script, case)
                if expected is None:
                    expected = output
                if not re.fullmatch(rb"[0-9a-f]{64}\n", output) or output != expected:
                    raise SystemExit(f"{case}: expected {expected!r}, got {output!r}")
                times[index].append(ms)
        print(case, *(f"{statistics.median(t):.2f}" for t in times), expected.decode().strip(), flush=True)
    if args.zend:
        for command in commands:
            # Zend emits its own changing timings, so keep it separate from digest checks.
            output, ms = measure(command, args.zend, "zend")
            print(command, f"Zend wall {ms:.2f} ms", output.decode())


if __name__ == "__main__":
    main()
