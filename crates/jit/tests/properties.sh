#!/usr/bin/env bash
# The trace checks distinguish native execution from a correct VM fallback.
set -eu
phera=$(realpath "${1:?pass the path to the phera executable}")
dir=$(mktemp -d)
trap 'rm -rf "$dir"' EXIT
cp "$(dirname "$0")/properties.php" "$dir/index.php"
cd "$dir"
echo '<?php class DeclaredOnce {}' >one.php
echo '<?php class BaseClass {} class DerivedClass extends BaseClass {}' >two.php
"${PHERA_PHP:?set PHERA_PHP to PHP 8.5}" index.php >oracle
PHERA_JIT=0 "$phera" index.php >off
PHERA_JIT=1 PHERA_JIT_TRACE=1 "$phera" index.php >jit 2>jit.trace || { tail -20 jit.trace; exit 1; }
for mode in hybrid strict; do
    "$phera" build --mode "$mode" --target cli --explain --verify --entry index.php -o app >"$mode.log" 2>&1 || { tail -30 "$mode.log"; exit 1; }
    PHERA_JIT=0 PHERA_AOT_TRACE=1 ./app >"$mode" 2>"$mode.trace" || { tail -20 "$mode.trace"; exit 1; }
done
PHERA_JIT=1 PHERA_JIT_TRACE=1 PHERA_AOT_TRACE=1 ./app >both 2>both.trace || { tail -20 both.trace; exit 1; }
PHERA_JIT=0 PHERA_AOT_TRACE=1 PHERA_AOT_DECLARATIONS=1 ./app >control 2>control.trace
for mode in off jit hybrid strict both control; do diff -au oracle "$mode"; done
for mode in hybrid strict; do
    grep -Fq 'Cranelift post-declaration literal returns=2' "$mode.log"
    grep -Fq 'aot exit writePeer @0' "$mode.trace"
    grep -Fq 'aot exit replaceKey @0' "$mode.trace"
done
for mode in hybrid control; do
    grep -Fq 'aot exit {main} @1 -> 2 work=0' "$mode.trace"
    grep -Fq 'aot exit {main} @2 -> 3 work=0' "$mode.trace"
done
if grep -Eq 'aot exit \{main\} @(1 -> 2|2 -> 3) work=0' strict.trace both.trace; then exit 1; fi
for mode in jit both; do
    for name in collectTicks countDown; do
        grep -Eq "^native counter $name .*work=[1-9]" "$mode.trace" || { tail -30 "$mode.trace"; exit 1; }
    done
done
echo "Five-mode PHP parity, native property loops and declaration returns passed"
