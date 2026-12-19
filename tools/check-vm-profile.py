#!/usr/bin/env python3
"""Check an unstripped Phera executable against a merged LLVM IR profile.

Run before comparing VM builds. A different Cargo feature set can change
every VM symbol, even when the profile still works for other crates.
Check both loop activity and indirect target names. Multiple processes
sharing a raw file can preserve block counts but lose target names.
Also check the rustc build log for discarded counts due to control-flow changes.
"""

import argparse
import re
import subprocess
from pathlib import Path


def machine_symbols(binary):
    # Rust v0 mangling includes the crate identity. Keep it when comparing
    # names, but ignore local cold partitions of the same function.
    symbols = subprocess.check_output(["nm", "-P", binary], text=True)
    return {
        line.split()[0].split(".")[0]
        for line in symbols.splitlines()
        if "phera_vm5calls" in line and "7Machine" in line
    }


def profile_counts(profile, symbols):
    libdir = subprocess.check_output(["rustc", "--print", "target-libdir"], text=True)
    bundled = Path(libdir.strip()).parent / "bin" / "llvm-profdata"
    tool = bundled if bundled.is_file() else "llvm-profdata"
    counts = subprocess.check_output(
        [tool, "show", "--counts", "--ic-targets", "--function=7Machine", profile], text=True
    )
    active = set()
    named = total = 0
    symbol = None
    for line in counts.splitlines():
        if header := re.fullmatch(r"  (\S.*):", line):
            # LLVM prefixes local symbols with the code generation unit.
            symbol = header[1].split(";")[-1]
        elif symbol not in symbols:
            continue
        elif line.strip().startswith("Block counts:"):
            if re.search("[1-9]", line):
                active.add(symbol)
        elif target := re.match(r"\s*\[\s*\d+,\s*([^,]*),\s*(\d+)\s*\]", line):
            # Each entry gives the site, target name (possibly empty) and count.
            count = int(target[2])
            total += count
            if target[1].strip():
                named += count
    return active, named, total


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("binary", type=Path)
    parser.add_argument("profile", type=Path)
    args = parser.parse_args()
    try:
        symbols = machine_symbols(args.binary)
        loops = {
            s for s in symbols
            if "phera_vm5calls14execution_loop" in s and "7Machine3runK" in s
        }
        if not loops:
            parser.error("cannot identify Machine::run in this binary, check symbols before stripping")
        trained, named, total = profile_counts(args.profile, symbols)
    except (OSError, subprocess.CalledProcessError) as error:
        parser.error(str(error))
    matches = len(loops & trained)
    print(f"{matches} of {len(loops)} VM loop symbols have nonzero profile counts")
    if not matches:
        raise SystemExit("No trained loop matched. Check the build features and retrain.")
    if total:
        print(
            f"LLVM named targets for {named:,} of {total:,} recorded VM indirect calls "
            f"({named / total:.2%})"
        )
        if named < total:
            print("For multiprocess training include %p in LLVM_PROFILE_FILE and merge after exit.")


if __name__ == "__main__":
    main()
