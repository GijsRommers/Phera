#!/usr/bin/env bash
# Compare the oracle to both native tiers in isolation. Keep all source paths
# identical so TypeError messages (including call sites) compare verbatim.
set -eu
phera=$(realpath "${1:?pass the path to the phera executable}")
php=${PHERA_PHP:?set PHERA_PHP to PHP 8.5}
dir=$(mktemp -d)
trap 'rm -rf "$dir"' EXIT
cp "$(dirname "$0")"/counted/*.php "$dir/"
cd "$dir"
"$php" index.php >expected
PHERA_JIT=0 "$phera" index.php >off
PHERA_JIT=1 PHERA_JIT_TRACE=1 "$phera" index.php >jit 2>jit.trace
diff -u expected off
diff -u expected jit
for mode in strict hybrid; do
    "$phera" build --cranelift --explain --mode "$mode" --target both --verify --entry index.php -o app >"$mode.log" 2>&1 || { tail -30 "$mode.log"; exit 1; }
    PHERA_JIT=0 PHERA_AOT_TRACE=1 ./app >"$mode" 2>"$mode.trace"
    diff -u expected "$mode"
    grep -Eq 'compiled .* via @0.*inline=true .*checked-ints=true' "$mode.log" || { grep ' via ' "$mode.log"; exit 1; }
    grep -Eq 'compiled .* halfSum @0.*hinted-floats=0x1' "$mode.log"
    grep -Eq 'compiled .* shifted @0.*fixed-slots=1.*float-properties=0x1' "$mode.log"
    grep -Eq '^aot exit via @0 -> [1-9].*work=1' "$mode.trace"
    grep -Eq '^aot exit shifted @0 -> [1-9]' "$mode.trace"
    grep -Eq '^aot exit halfSum @0 -> [1-9]' "$mode.trace"
    grep -Eq '^aot exit halfSum @0 -> 0 work=0' "$mode.trace"
    PHERA_JIT=1 PHERA_AOT_TRACE=1 ./app >"$mode.jit" 2>"$mode.jit.trace"
    diff -u expected "$mode.jit"
    if [ "$mode" = hybrid ]; then
        grep -Eq 'compiled .* via @0.*guarded=true' hybrid.log
        mv scale.php saved
        sed 's/return $first - $second;/echo "rebound "; return $second - $first;/' saved >scale.php
        "$php" index.php >oracle.changed
        grep -q rebound oracle.changed
        for jit in 0 1; do
            PHERA_JIT=$jit ./app >changed
            diff -u oracle.changed changed
        done
        mv saved scale.php
    fi
done
for mode in jit strict hybrid; do
    for name in readBox readSlot; do
        grep -Eq "exit $name @0 -> [1-9]" "$mode.trace" || { echo "missing $mode exit for $name"; exit 1; }
    done
done
grep -Eq 'compiled .* methodSwap @0.*checked-ints=false' strict.log
for name in swapped duplicated methodSwap; do
    grep -Eq "compiled .* $name @0.*sealed=true inline=true" strict.log || { grep "$name " strict.log; exit 1; }
    grep -Eq "exit $name @0 -> [1-9].*work=1" strict.trace || { echo "missing strict exit for $name"; exit 1; }
done
grep -Eq 'compiled .* readBox @0.*sealed=true' strict.log
if grep -q 'sealed=true' hybrid.log; then exit 1; fi
grep -A10 'rejected entries by reason' strict.log
