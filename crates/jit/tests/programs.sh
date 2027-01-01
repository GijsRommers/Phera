#!/usr/bin/env bash
# programs.sh PHERA: the output of every program in programs/ must be PHP's,
# with and without compiling at run time, and as a package of either mode with
# and without its native code. The traces show that loops really ran natively.
set -eu
phera=$(realpath "${1:?pass the path to the phera executable}")
export PHERA_PHP=${PHERA_PHP:?set PHERA_PHP to PHP 8.5} XDEBUG_MODE=off

if [ $# = 1 ]; then
    programs=$(dirname "$(realpath "$0")")/programs
    printf '%s\n' "$programs"/*.php "$programs"/counted |
        grep -vE '/(one|two)\.php$' |
        xargs -P4 -d'\n' -n1 "$0" "$phera"
    echo "Every program gives PHP's output in all seven ways"
    exit
fi

name=$(basename "$2" .php)
dir=$(mktemp -d)
trap 'rm -rf "$dir"' EXIT
if [ -d "$2" ]; then
    cp "$2"/*.php "$dir/"
else
    cp "$2" "$dir/index.php"
    cp "$(dirname "$2")"/{one,two}.php "$dir/"
fi
cd "$dir"
fail() {
    echo "$name: $1" >&2
    exit 1
}
same() {
    diff -au oracle "$1" >&2 || fail "$1 differs from PHP"
}

"$PHERA_PHP" index.php >oracle
PHERA_JIT=0 "$phera" index.php >off
PHERA_JIT=1 PHERA_JIT_TRACE=1 "$phera" index.php >jit 2>jit.trace
for mode in hybrid strict; do
    "$phera" build --mode "$mode" --target cli --explain --verify --entry index.php -o app >"$mode.log" 2>&1 ||
        fail "$(tail -30 "$mode.log")"
    PHERA_JIT=0 ./app >"$mode.off"
    PHERA_JIT=1 PHERA_JIT_TRACE=1 PHERA_AOT_TRACE=1 ./app >"$mode" 2>"$mode.trace"
    if [ "$name $mode" = "counted hybrid" ]; then
        # A callee that changed after the build.
        cp scale.php saved
        sed 's/return $first - $second;/echo "rebound "; return $second - $first;/' saved >scale.php
        "$PHERA_PHP" index.php >changed.oracle
        grep -q rebound changed.oracle || fail "the callee did not change"
        for jit in 0 1; do
            PHERA_JIT=$jit ./app >changed
            diff -au changed.oracle changed >&2 || fail "a changed callee differs from PHP"
        done
        mv saved scale.php
    fi
done
for way in off jit hybrid strict hybrid.off strict.off; do same "$way"; done
# A trace line of the program's loops that must be there, in the run that
# compiles and in both packages.
ran() {
    for way in jit hybrid strict; do
        grep -Eq "$1" "$way.trace" || fail "no '$1' in the trace of $way"
    done
}
case "$name" in
    append) ran '^native append scaled .* work=[1-9]' ;;
    guards)
        ran ' exit (loop )?stepLoop @[0-9]+ -> [0-9]+ work=[1-9]'
        ran ' exit (loop )?getterLoop @[0-9]+ -> [0-9]+ work=[1-9]'
        ;;
    methods)
        ran ' exit (loop )?ParentCalc::run @[0-9]+ -> .*work=[1-9]'
        ran ' exit (loop )?arithmeticLoop @[0-9]+ -> .*work=[1-9]'
        ;;
    properties)
        ran '^native counter collectTicks .*work=[1-9]'
        ran ' exit (loop )?countDown @[0-9]+ -> .*work=[1-9]'
        ;;
    snapshots)
        ran ' exit (loop )?NativeTest\\sum @[0-9]+ -> .*work=[1-9]'
        ran ' exit (loop )?NativeTest\\keyed @[0-9]+ -> .*work=[1-9]'
        ;;
esac
