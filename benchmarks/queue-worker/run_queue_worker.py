#!/usr/bin/env python3
"""Compare one 10k-job process per runtime. Keep sampling overhead out of throughput."""
import argparse
import os
from pathlib import Path
import re
import subprocess
import time


def measure(binary):
    command = [binary, Path(__file__).with_name("worker.php")]
    samples = {}
    paused = 0
    start = time.perf_counter()
    with subprocess.Popen(command, env=dict(os.environ, BENCH_SAMPLE="1"),
                          stdin=subprocess.PIPE, stdout=subprocess.PIPE,
                          stderr=subprocess.PIPE) as worker:
        for line in worker.stderr:
            if not re.fullmatch(rb"\d+ \d+\n", line):
                worker.kill()
                raise RuntimeError(line.decode())
            before = time.perf_counter()
            job, memory = map(int, line.split())
            rss = int(subprocess.check_output(["ps", "-o", "rss=", "-p", str(worker.pid)]))
            samples[job] = (memory / 1048576, rss / 1024)
            worker.stdin.write(b"\n")
            worker.stdin.flush()
            paused += time.perf_counter() - before
        output = worker.stdout.read()
        if worker.wait() or list(samples) != [100, 1000, 5000, 10000]:
            raise RuntimeError(f"{binary} failed or missed checkpoints")
    seconds = time.perf_counter() - start - paused
    print(f"{binary} {10000 / seconds:.1f} jobs/s, memory_get_usage(true) / RSS MiB")
    for job, (memory, rss) in samples.items():
        print(f"{job:5}  {memory:.2f} / {rss:.2f}")
    return output


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--php", default=os.getenv("PHERA_PHP", "php"))
    parser.add_argument("--phera", default="phera")
    args = parser.parse_args()
    version = subprocess.check_output([args.php, "-r", "echo PHP_VERSION;"]).decode()
    if not version.startswith("8.5."):
        parser.error(f"Set PHERA_PHP to PHP 8.5 (found {version})")
    expected = measure(args.php)
    actual = measure(args.phera)
    if not re.fullmatch(rb"[0-9a-f]{64}\n", expected) or actual != expected:
        raise SystemExit(f"Checksum mismatch: {expected!r} vs {actual!r}")
    print("Verified", expected.decode().strip())
