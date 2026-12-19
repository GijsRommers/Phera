#!/usr/bin/env python3
"""Optimize a Phera executable with a branch profile from a representative workload.

Use a Linux x86-64 machine with hardware branch sampling, perf, perf2bolt and
llvm-bolt on PATH. The trainer receives the executable's absolute path. It must
wait for all workers and fail on unexpected output. The original binary stays
available for comparison.
"""

import argparse
import os
import platform
import shutil
import subprocess
import tempfile
from pathlib import Path


def run(*args):
    subprocess.run(args, check=True)


def check_binary(binary):
    sections = subprocess.check_output(["readelf", "-SW", binary], text=True)
    if ".bolt.org.text" in sections:
        raise SystemExit("Use the original executable, before BOLT optimization.")
    if ".rela.text " not in sections:
        raise SystemExit("Missing .rela.text. Link with -C link-arg=-Wl,--emit-relocs.")


def optimize(binary, trainer, output):
    check_binary(binary)
    if output.exists() and (output.samefile(binary) or output.samefile(trainer)):
        raise SystemExit("Choose an output path distinct from the executable and trainer.")
    output.parent.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(dir=output.parent, prefix=".bolt-") as directory:
        root = Path(directory)
        samples = root / "perf.data"
        profile = root / "branches.fdata"
        result = root / "optimized" / binary.name
        result.parent.mkdir()
        run(
            "perf", "record", "-m", "256K", "-e", "cycles:u", "-j", "any,u",
            "-c", "310019", "-o", samples, "--", trainer, binary,
        )
        run("perf2bolt", "-p", samples, binary, "-o", profile)
        if profile.stat().st_size == 0:
            raise SystemExit("No usable branch samples for this executable.")
        run(
            "llvm-bolt", binary, "-o", result, f"--data={profile}",
            "--reorder-blocks=ext-tsp", "--reorder-functions=cdsort",
            "--split-functions", "--split-all-cold", "--split-eh", "--dyno-stats",
            "--thread-count=4",
        )
        # A successful rewrite alone does not establish a working executable.
        run(trainer, result)
        os.replace(result, output)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("binary", type=Path, help="release executable with ELF relocations")
    parser.add_argument(
        "--train-with", type=Path, required=True,
        help="executable run on both original and optimized builds",
    )
    parser.add_argument("--output", type=Path, required=True, help="optimized executable")
    args = parser.parse_args()
    if platform.system() != "Linux" or platform.machine() != "x86_64":
        parser.error("this optimization requires Linux x86-64")
    for tool in ("readelf", "perf", "perf2bolt", "llvm-bolt"):
        if not shutil.which(tool):
            parser.error(f"{tool} missing from PATH")
    for path in (args.binary, args.train_with):
        if not path.is_file() or not os.access(path, os.X_OK):
            parser.error(f"not an executable file: {path}")
    try:
        optimize(args.binary.resolve(), args.train_with.resolve(), args.output.absolute())
    except (OSError, subprocess.CalledProcessError) as error:
        parser.exit(1, f"Optimization failed. {error}\n")


if __name__ == "__main__":
    main()
