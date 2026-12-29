#!/usr/bin/env bash
# The trace checks distinguish native execution from a correct VM fallback.
set -eu
phera=$(realpath "${1:?pass the path to the phera executable}")
dir=$(mktemp -d)
trap 'rm -rf "$dir"' EXIT
cp "$(dirname "$0")/projections.php" "$dir/index.php"
cd "$dir"
"${PHERA_PHP:?set PHERA_PHP to PHP 8.5}" index.php >oracle
PHERA_JIT=0 "$phera" index.php >off
PHERA_JIT=1 PHERA_JIT_TRACE=1 "$phera" index.php >jit 2>jit.trace || { tail -20 jit.trace; exit 1; }
for mode in hybrid strict; do
    "$phera" build --mode "$mode" --target cli --explain --verify --entry index.php -o app >"$mode.log" 2>&1 || { tail -30 "$mode.log"; exit 1; }
    PHERA_JIT=0 PHERA_AOT_TRACE=1 ./app >"$mode" 2>"$mode.trace" || { tail -20 "$mode.trace"; exit 1; }
done
PHERA_JIT=1 PHERA_JIT_TRACE=1 PHERA_AOT_TRACE=1 ./app >both 2>both.trace || { tail -20 both.trace; exit 1; }
for mode in off jit hybrid strict both; do diff -u oracle "$mode"; done
for mode in jit hybrid strict both; do
    for name in project viaStatic getter hasKey chained Box::chain Box::contains; do
        case "$name" in
            chained|Box::chain|Box::contains) cost=2 ;;
            *) cost=1 ;;
        esac
        grep -Eq "exit $name @0 -> [1-9].*work=$cost$" "$mode.trace" || {
            echo "Missing native call for $mode $name"; grep -F "$name " "$mode.trace" strict.log | head -8; exit 1;
        }
    done
    for name in token data dataOf; do
        grep -Eq "exit $name @0 -> [1-9]" "$mode.trace" || { echo "Missing $name for $mode"; exit 1; }
    done
done
echo "Five-mode PHP parity and native value calls passed"
