#!/usr/bin/env bash
# The trace checks distinguish native execution from a correct VM fallback.
set -eu
phera=$(realpath "${1:?pass the path to the phera executable}")
dir=$(mktemp -d)
trap 'rm -rf "$dir"' EXIT
cp "$(dirname "$0")/append.php" "$dir/index.php"
cd "$dir"
"${PHERA_PHP:?set PHERA_PHP to PHP 8.5}" index.php >oracle
PHERA_JIT=0 "$phera" index.php >off
PHERA_JIT=1 PHERA_JIT_TRACE=1 "$phera" index.php >jit 2>jit.trace || { tail -20 jit.trace; exit 1; }
for mode in hybrid strict; do
    "$phera" build --mode "$mode" --target cli --explain --verify --entry index.php -o app >"$mode.log" 2>&1 || { tail -30 "$mode.log"; exit 1; }
    PHERA_JIT=0 PHERA_AOT_TRACE=1 ./app >"$mode" 2>"$mode.trace" || { tail -20 "$mode.trace"; exit 1; }
done
PHERA_JIT=1 PHERA_JIT_TRACE=1 PHERA_AOT_TRACE=1 ./app >both 2>both.trace || { tail -20 both.trace; exit 1; }
for mode in off jit hybrid strict both; do diff -au oracle "$mode"; done
for mode in hybrid strict; do
    grep -Fq 'aot exit Record::__construct @0' "$mode.trace" || { echo "Missing native frame entry in $mode"; head -20 "$mode.trace"; exit 1; }
    grep -Fq 'aot exit {closure' "$mode.trace" || { echo "Missing native frame entry in $mode"; head -20 "$mode.trace"; exit 1; }
    grep -Fq 'aot exit forwardValue @0' "$mode.trace"
done
for mode in jit hybrid strict both; do
    grep -Eq '^native append scaled .* work=[1-9]' "$mode.trace" || { tail -30 "$mode.trace"; exit 1; }
done
echo "Five-mode PHP parity and native range appends passed"
