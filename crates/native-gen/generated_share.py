#!/usr/bin/env python3
"""Estimate the generated bodies' exclusive share of user instructions.

Record the worker with perf record -e instructions:u -c 200003 -p PID
during steady traffic. Pass the resulting perf.data to this script. Keep
the executable available for symbolization. Inlined instructions count
towards their containing symbol. Unresolved samples stay in the denominator.
"""

import argparse
import re
import subprocess

BODY = re.compile(r"^[^:]+::generated::u\d+::(?:phera_aot_|fast_)u\d+_f\d+")


def report(path):
    command = ["perf", "script", "-i", path, "-F", "event,period,ip,sym"]
    generated = total = unknown = samples = 0
    with subprocess.Popen(command, stdout=subprocess.PIPE, text=True) as proc:
        for line in proc.stdout:
            fields = line.split(maxsplit=3)
            if len(fields) < 3 or fields[1] != "instructions:u:":
                continue
            period = int(fields[0])
            total += period
            samples += 1
            if len(fields) == 3 or fields[3].startswith("[unknown]"):
                unknown += period
            elif BODY.match(fields[3]):
                generated += period
        if proc.wait():
            raise SystemExit("perf script failed")
    if not total:
        raise SystemExit("No instructions:u samples found")
    print(f"generated={generated / total:.3%} unresolved={unknown / total:.3%} samples={samples}")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("profile", nargs="?", default="perf.data")
    report(parser.parse_args().profile)
