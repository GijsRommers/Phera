#!/usr/bin/env bash
# Verify both native paths independently using an already built Linux CLI.
set -eu
phera=$(realpath "${1:?pass the path to the phera executable}")
php=${PHERA_PHP:?set PHERA_PHP to PHP 8.5}
dir=$(mktemp -d)
trap 'rm -rf "$dir"' EXIT
cp "$(dirname "$0")/guards.php" "$dir/index.php"
cd "$dir"
"$php" index.php >expected
PHERA_JIT=0 "$phera" index.php >off
PHERA_JIT=1 PHERA_JIT_TRACE=1 "$phera" index.php >jit 2>jit.trace
"$phera" build --explain --mode strict --target cli --verify --entry index.php -o app 2>build.log
PHERA_JIT=0 PHERA_AOT_TRACE=1 ./app >aot 2>aot.trace
for mode in off jit aot; do
    diff -u expected "$mode"
done
grep -q 'rejected entries by reason' build.log
for mode in jit aot; do
    for name in direct shifted getter stepLoop getterLoop readSlot Point::offset callGet callStep; do
        case "$name" in
            stepLoop|getterLoop) work=256 ;;
            readSlot|Point::offset) work=0 ;;
            *) work=1 ;;
        esac
        if ! grep -Eq "^$mode exit $name @0 -> [1-9][0-9]* work=$work$" "$mode.trace"; then
            echo "Missing native exit for $mode $name" >&2
            exit 1
        fi
    done
done
