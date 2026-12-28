#!/usr/bin/env bash
# Verify PHP semantics and actual native dispatch independently in each tier.
set -eu
phera=$(realpath "${1:?pass the path to the phera executable}")
dir=$(mktemp -d)
trap 'rm -rf "$dir"' EXIT
cp "$(dirname "$0")/framework.php" "$dir/index.php"
cd "$dir"
"${PHERA_PHP:?set PHERA_PHP to PHP 8.5}" index.php >oracle
PHERA_JIT=0 "$phera" index.php >off
PHERA_JIT=1 PHERA_JIT_TRACE=1 "$phera" index.php >jit 2>jit.trace || { tail -15 jit.trace; tail -10 jit; exit 1; }
for mode in strict hybrid; do
    "$phera" build --mode "$mode" --target cli --explain --verify --entry index.php -o app >"$mode.log" 2>&1 || { tail -30 "$mode.log"; exit 1; }
    PHERA_JIT=0 PHERA_AOT_TRACE=1 ./app >"$mode" 2>"$mode.trace" || { tail -15 "$mode.trace"; tail -10 "$mode"; exit 1; }
done
for mode in off jit strict hybrid; do diff -u oracle "$mode"; done
missing=0
for mode in jit strict hybrid; do
    for name in choose branch present item literalKey lookup contains guarded direct4 method3 Box::setInt Box::putIf; do
        if ! grep -Eq "exit $name @0 -> [1-9]" "$mode.trace"; then
            echo "Missing native exit for $mode $name" >&2
            grep -F "$name " "$mode.trace" strict.log | head -10
            missing=1
        fi
    done
done
if [ "$missing" = 0 ]; then echo "Framework parity and dispatch passed"; fi
exit "$missing"
