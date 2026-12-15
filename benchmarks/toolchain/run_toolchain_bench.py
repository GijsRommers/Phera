#!/usr/bin/env python3
"""Measure clean checks and optimized PSR-4 dumps in a disposable project."""
import argparse
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import time

HEADER = """<?php
declare(strict_types=1);
namespace Shop;

"""
ITEM = """final class Item%d
{
    public function __construct(public int $price, public int $quantity) {}

    public function subtotal(): int
    {
        return max(0, $this->price) * max(0, $this->quantity);
    }
}
"""
ORDER = """final class Order%d
{
    /** @param list<Item%d> $items */
    public function __construct(private array $items, private int $tax) {}

    public function total(): int
    {
        $subtotal = 0;
        foreach ($this->items as $item) {
            $subtotal += $item->subtotal();
        }
        return $subtotal + intdiv($subtotal * $this->tax, 100);
    }

    public function receipt(string $customer): string
    {
        return sprintf('%%s: %%d', trim($customer), $this->total());
    }
}
"""


def measure(root, command):
    # wait4 reports this child alone, unlike the cumulative RUSAGE_CHILDREN.
    with tempfile.TemporaryFile() as log:
        start = time.perf_counter()
        with subprocess.Popen(command, cwd=root, stdout=log, stderr=log) as proc:
            _, status, usage = os.wait4(proc.pid, 0)
            elapsed = time.perf_counter() - start
            proc.returncode = os.waitstatus_to_exitcode(status)
            if proc.returncode:
                log.seek(0)
                raise SystemExit(log.read().decode())
    mib = usage.ru_maxrss / (1048576 if sys.platform == "darwin" else 1024)
    print(f"{Path(command[0]).name} {command[1]}: {elapsed * 1000:.1f} ms, "
          f"{mib:.1f} MiB peak RSS", end=", ")
    return elapsed


def run(root, args):
    src = root / "src"
    src.mkdir()
    manifest = {"name": "bench/shop", "autoload": {"psr-4": {"Shop\\": "src/"}}}
    (root / "composer.json").write_text(json.dumps(manifest))
    for i in range(250):
        (src / f"Item{i}.php").write_text(HEADER + ITEM % i)
        (src / f"Order{i}.php").write_text(HEADER + ORDER % (i, i))
    corpus = Path(args.corpus).resolve() if args.corpus else src
    files = list(corpus.rglob("*.php"))
    if not files:
        raise SystemExit("No PHP files in corpus")
    lines = sum(len(file.read_bytes().splitlines()) for file in files)
    phera = shutil.which(args.phera)
    if not phera:
        raise SystemExit("Phera executable missing")
    phera = os.path.abspath(phera)
    checks = [[phera, "check"]]
    if "phera analyze " in subprocess.check_output([phera, "--help"], text=True):
        checks.append([phera, "analyze"])
    else:
        print("No separate phera analyze command, using check")
    if shutil.which("phpstan"):
        checks.append(["phpstan", "analyse"])
    for command in checks:
        elapsed = measure(root, [*command, "--level", "1", "--no-progress", corpus])
        print(f"{len(files) / elapsed:.0f} files/s, {lines / elapsed:.0f} LOC/s")

    # Phera requires a lock even for a dependency-free project.
    lock = {"content-hash": "0" * 32, "packages": [], "packages-dev": []}
    (root / "composer.lock").write_text(json.dumps(lock))
    for binary in [phera, shutil.which("composer")]:
        if not binary:
            continue
        measure(root, [binary, "dump-autoload", "-o"])
        mapping = json.loads(subprocess.check_output(
            [args.php, "-r", 'echo json_encode(require "vendor/composer/autoload_classmap.php");'],
            cwd=root))
        for file in src.glob("*.php"):
            if mapping.get("Shop\\" + file.stem) != str(file):
                raise SystemExit(f"Wrong or missing classmap entry for {file}")
        print(f"500 verified classes ({len(mapping)} total entries)")
        shutil.rmtree(root / "vendor")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--corpus", help="PHP source directory for analysis only")
    parser.add_argument("--phera", default="phera")
    parser.add_argument("--php", default=os.getenv("PHERA_PHP", "php"))
    with tempfile.TemporaryDirectory() as directory:
        run(Path(directory).resolve(), parser.parse_args())
