#!/usr/bin/env bash
# Make the runtime profile that `phera build` compiles native executables with.
#
# Trains a compiled executable of .github/training, a small web application
# written for this purpose, and the general benchmark scripts. The profile
# contains the functions of the runtime, not those of the application. It is
# for exactly this Rust version and these sources; `phera build` looks for it
# next to the `phera` executable and in target/phera-profile.
set -euo pipefail

if [[ $# -lt 1 || $# -gt 2 || ! -x "${1:-}" ]]; then
    echo "Usage: build-runtime-profile.sh PHERA [DIRECTORY]" >&2
    echo "Requires the rustup component llvm-tools." >&2
    exit 2
fi
repo_root=$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)
phera=$(cd "$(dirname "$1")" && pwd)/$(basename "$1")
output=${2:-$repo_root/target/phera-profile}
[[ "$output" == /* ]] || output=$PWD/$output

arguments=()
for route in /articles '/articles?page=2' /articles/7 /catalog 404:/articles/99 /page/some-title \
    /small /general 404:/none /plaintext /json /users/42; do
    arguments+=(--train "$route")
done
arguments+=(--train-script "$repo_root/.github/training/general.php")
for script in "$repo_root"/benchmarks/bench-*.php; do
    # A table of routes, not a script.
    [[ "$script" == */bench-phera-http.php ]] || arguments+=(--train-script "$script")
done

export PHERA_WORKSPACE_ROOT="$repo_root"
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$repo_root/target}/runtime-profile"
"$phera" build --target web --native-out "$CARGO_TARGET_DIR/crate" "${arguments[@]}" \
    --write-runtime-profile "$output" "$repo_root/.github/training"
