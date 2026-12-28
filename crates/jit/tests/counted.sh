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
done
for mode in jit strict hybrid; do
    for name in readBox readSlot; do
        grep -Eq "exit $name @0 -> [1-9]" "$mode.trace" || { echo "missing $mode exit for $name"; exit 1; }
    done
done
for name in swapped duplicated methodSwap; do
    grep -Eq "compiled .* $name @0.*sealed=true inline=true" strict.log || { grep "$name " strict.log; exit 1; }
    grep -Eq "exit $name @0 -> [1-9].*work=1" strict.trace || { echo "missing strict exit for $name"; exit 1; }
done
grep -Eq 'compiled .* readBox @0.*sealed=true' strict.log
if grep -q 'sealed=true' hybrid.log; then exit 1; fi
grep -A10 'rejected entries by reason' strict.log
