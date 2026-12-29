#!/usr/bin/env bash
# The trace checks distinguish native execution from a correct VM fallback.
set -eu
phera=$(realpath "${1:?pass the path to the phera executable}")
dir=$(mktemp -d)
trap 'rm -rf "$dir"' EXIT
cp "$(dirname "$0")/dimensions.php" "$dir/index.php"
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
    for name in literalNumber literalFlag literalNull; do
        grep -Eq "^compiled .* $name @0\.\.1 " "$mode.log" || { echo "Missing literal return for $mode $name"; exit 1; }
    done
done
for mode in jit hybrid strict both; do
    for hit in 'Bag::has 4' 'Bag::inside 4' 'Bag::either 6' 'Bag::any 8' 'Bag::deep 5' 'Bag::read 1' 'Bag::pick 5' 'Bag::nested 5' 'Bag::tag 1' 'Bag::label 10' 'Bag::longLabel 9' 'prefix 2' 'pair 1' 'pathOf 9'; do
        set -- $hit
        # Short chains stay in Tier 1 unless already packaged.
        if [ "$mode" = jit ]; then
            case "$1" in
                Bag::any|Bag::deep|Bag::longLabel|pathOf) ;;
                *) continue ;;
            esac
        fi
        grep -Eq "exit $1 @0 -> $2 work=" "$mode.trace" || {
            echo "Missing native return for $mode $1 at $2"
            grep -F "$1 " "$mode.trace" strict.log | head -8
            exit 1
        }
    done
done
echo "Five-mode PHP parity and full native returns passed"
