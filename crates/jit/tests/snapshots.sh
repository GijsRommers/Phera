#!/usr/bin/env bash
# Verify PHP semantics and actual native dispatch independently in each tier.
set -eu
phera=$(realpath "${1:?pass the path to the phera executable}")
dir=$(mktemp -d)
trap 'rm -rf "$dir"' EXIT
cp "$(dirname "$0")/snapshots.php" "$dir/index.php"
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
    for name in bound size length begins includes project Pair::forward Pair::passSelf stringValue floatValue integerValue boolValue nullValue objectValue; do
        if ! grep -F "exit NativeTest\\$name @0 -> " "$mode.trace" | grep -qE ' -> [1-9]'; then
            echo "Missing native exit for $mode $name" >&2
            missing=1
        fi
    done
    for name in sum keyed; do
        if ! grep -F "exit NativeTest\\$name @" "$mode.trace" | grep -qE 'work=[1-9]'; then
            echo "Missing native backedge for $mode $name" >&2
            missing=1
        fi
    done
    for name in create defaults; do
        if ! grep -Fq "native new NativeTest\\$name @" "$mode.trace"; then
            echo "Missing native allocation for $mode $name" >&2
            missing=1
        fi
    done
done
if [ "$missing" = 0 ]; then echo "Snapshot parity and dispatch passed"; fi
exit "$missing"
