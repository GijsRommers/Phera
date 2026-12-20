#!/usr/bin/env python3
"""Compare estimated user events per request across Phera perf recordings."""

import argparse
from collections import Counter
import math
import os
import re
import subprocess


# Match the entire perf event name, including privilege and precision.
# Each run must use the same event for both sampling and scaling.
EVENTS = {
    "cycles:u": "cycles",
    "instructions:u": "instructions",
    "instructions:upp": "instructions",
    "branch-misses:u": "branch misses",
    "br_misp_retired.all_branches:upp": "branch misses",
}


# Rust names inherent methods by their receiver. These appear under Vm
# without an aot2 module path, even when the code lives in vm/src/aot2.
AOT_BOUNDARIES = {
    "run_aot2", "run_bridged", "flush_next", "flush_shadows", "pop_flushed",
    "push_frame_of", "record_frame", "call_php", "call_bound", "call_prepared",
    "native_result", "run_callee", "finish_callee", "call_found", "slow_method",
    "slow_named", "slow_function", "slow_body", "slow_static", "slow_refs",
    "call_frameless", "slow_native", "native_with_references",
}


def region(symbol):
    # Generated code names the runtime in its type arguments. Match the body
    # before its arguments, and the AOT host before the rest of the VM.
    if "phera_app::" in symbol:
        return "Generated application"
    if "phera_vm::" in symbol:
        method = re.match(r"<?phera_vm::Vm>?::(\w+)", symbol)
        if method and method[1] in AOT_BOUNDARIES:
            return "AOT2 calls and frames"
        if "::aot2::" in symbol or "::aot2_" in symbol:
            return "AOT2 helpers"
        if "::calls::sequences::" in symbol:
            return "Native sequences"
        if "::execution_loop::Machine>" in symbol:
            if ">::run::<" in symbol or ">::run_compiled" in symbol:
                return "VM loop and inlined work"
            return "Other Machine methods"
        return "Remaining VM"
    if "phera_ext" in symbol:
        return "Extensions"
    if "phera_value::" in symbol:
        return "PHP values"
    if re.match(r"_?mi_", symbol):
        return "mimalloc"
    return "Other"


def read_periods(path, event):
    report = subprocess.check_output(
        ["perf", "report", "--stdio", "--no-children", "--sort", "symbol",
         "--show-total-period", "--percent-limit", "0", "-g", "none",
         "-t", "|", "-i", path],
        text=True, env=dict(os.environ, LC_ALL="C"),
    )
    events = re.findall(r"^# Samples: .*? of event '([^']+)'", report, re.M)
    if events != [event]:
        raise ValueError(f"{path} requires a single {event} event, found {events}")
    if not re.search(r"^# Total Lost Samples:\s+0\s*$", report, re.M):
        raise ValueError(f"{path} has lost samples or no loss count")
    periods = Counter()
    for line in report.splitlines():
        if not re.match(r"^\s*[\d.]+%\s*\|", line):
            continue
        _, period, symbol = line.split("|", 2)
        periods[region(symbol.strip().removeprefix("[.] "))] += int(period)
    if not periods["VM loop and inlined work"]:
        raise ValueError(f"{path} has no resolved Phera VM loop samples")
    return periods


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--event", choices=EVENTS, default="cycles:u",
                        help="exact sampled event for all runs (default cycles:u)")
    parser.add_argument("--run", nargs=3, action="append", required=True,
                        metavar=("LABEL", "PERF_DATA", "M_EVENTS_PER_REQUEST"))
    parser.add_argument("--recorded-requests", nargs=2, action="append", default=[],
                        metavar=("LABEL", "COUNT"),
                        help="check period coverage using requests completed during perf record")
    args = parser.parse_args()
    requests = {}
    for label, count in args.recorded_requests:
        if label in requests:
            parser.error(f"duplicate request count for {label}")
        if not count.isdecimal() or int(count) <= 0:
            parser.error(f"invalid request count for {label}: {count}")
        requests[label] = int(count)
    if requests and set(requests) != {label for label, _, _ in args.run}:
        parser.error("supply --recorded-requests once for each --run label")
    runs = {}
    coverage = {}
    for label, path, cost in args.run:
        if label in runs:
            parser.error(f"duplicate label {label}")
        try:
            count = float(cost)
            if not math.isfinite(count) or count <= 0:
                raise ValueError(f"invalid event count {cost}")
            periods = read_periods(path, args.event)
        except (ValueError, OSError, subprocess.CalledProcessError) as error:
            parser.error(str(error))
        total = sum(periods.values())
        # Normalizing the symbol shares to perf stat hides undersampling.
        # A throttled recording can still report zero lost samples.
        if requests:
            coverage[label] = total / (count * 1_000_000 * requests[label])
        runs[label] = {key: count * n / total for key, n in periods.items()}

    def row(name, values):
        print(f"{name:<27}", *(f"{value:>12}" for value in values))

    metric = EVENTS[args.event]
    precision = 4 if metric == "branch misses" else 2
    print(f"Estimated million user {metric} per request by containing symbol")
    row("Region", runs)
    for key in sorted({k for run in runs.values() for k in run}):
        row(key, (f"{run.get(key, 0):.{precision}f}" for run in runs.values()))
    row("Total", (f"{sum(run.values()):.{precision}f}" for run in runs.values()))
    if coverage:
        row("Sampled / expected events", (f"{ratio:.1%}" for ratio in coverage.values()))


if __name__ == "__main__":
    main()
