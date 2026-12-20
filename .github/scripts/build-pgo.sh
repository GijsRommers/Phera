#!/usr/bin/env bash
# Build a profile-guided release binary of Phera using generic or application workloads.
#
# The instrumented pass uses `-Cprofile-generate` in RUSTFLAGS (so every crate is
# instrumented) and overrides only the final binary link to thin LTO via
# `cargo rustc -- -Clto=thin`. Overriding `[profile.release].lto` directly would
# change Cargo's crate metadata hashes and make the merged profile silently miss
# functions during the final fat-LTO `-Cprofile-use` build.
set -euo pipefail

usage() {
    cat <<'EOF'
Usage: build-pgo.sh [--target TRIPLE] [--no-locked] [--neon] [--borrowed-string-calls] [--borrowed-output-calls] [--compiled-sequences] [--train-with PATH] [--bolt-output PATH]

Builds a PGO-optimized `phera` release binary in the workspace target directory.
  --neon             Enable optional call optimizations and AOT class queries.
  --borrowed-string-calls, --borrowed-output-calls, --compiled-sequences
                     Accepted for compatibility. The interpreter uses
                     borrowed calls and compiled sequences by default.
  --train-with PATH  Run this executable instead of generic training. It receives
                     the instrumented binary path as its only argument.
  --bolt-output PATH  Also write a BOLT-optimized copy on Linux x86-64.
                      Requires --train-with, perf with branch sampling,
                      readelf, perf2bolt and llvm-bolt. The trainer must
                      support repeated runs and verify the resulting binary.
Requires the rustup `llvm-tools` component (or `llvm-profdata` in PATH) and `python3`.
EOF
}

target=""
trainer=""
bolt_output=""
feature_args=()
locked_args=(--locked)

while [[ $# -gt 0 ]]; do
    case "$1" in
        --target)
            if [[ $# -lt 2 ]]; then
                echo "Missing value for --target." >&2
                exit 2
            fi
            target="$2"
            shift 2
            ;;
        --neon|--borrowed-output-calls)
            feature_args+=(--features "${1#--}")
            shift
            ;;
        --bolt-output)
            if [[ -z "${2:-}" ]]; then
                echo "--bolt-output needs a destination path." >&2
                exit 2
            fi
            bolt_output="$2"
            if [[ "$bolt_output" != /* ]]; then
                bolt_output="$PWD/$bolt_output"
            fi
            shift 2
            ;;
        --borrowed-string-calls)
            feature_args+=(--features borrowed-string-calls)
            shift
            ;;
        --compiled-sequences)
            feature_args+=(--features compiled-sequences)
            shift
            ;;
        --train-with)
            if [[ $# -lt 2 || ! -f "${2:-}" || ! -x "${2:-}" ]]; then
                echo "--train-with needs an executable file." >&2
                exit 2
            fi
            trainer="$2"
            if [[ "$trainer" != /* ]]; then
                trainer="$PWD/$trainer"
            fi
            shift 2
            ;;
        --no-locked)
            locked_args=()
            shift
            ;;
        -h|--help)
            usage
            exit 0
            ;;
        *)
            echo "Unknown argument: $1" >&2
            usage >&2
            exit 2
            ;;
    esac
done

repo_root=$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)
cd "$repo_root"

find_llvm_profdata() {
    local rustc_bin
    rustc_bin="$(rustc --print target-libdir)/../bin/llvm-profdata"
    if [[ -x "$rustc_bin" ]]; then
        printf '%s\n' "$rustc_bin"
        return 0
    fi
    if command -v llvm-profdata >/dev/null 2>&1; then
        command -v llvm-profdata
        return 0
    fi
    echo "llvm-profdata not found. Install it with: rustup component add llvm-tools" >&2
    return 1
}

if [[ -n "$bolt_output" ]]; then
    host=$(rustc -vV | sed -n 's/^host: //p')
    if [[ "$host" != x86_64-*linux* || "${target:-$host}" != "$host" || -z "$trainer" ]]; then
        echo "--bolt-output requires a native Linux x86-64 build and --train-with." >&2
        exit 2
    fi
    for tool in perf perf2bolt llvm-bolt readelf; do
        if ! command -v "$tool" >/dev/null; then
            echo "Missing BOLT prerequisite: $tool" >&2
            exit 1
        fi
    done
fi

llvm_profdata=$(find_llvm_profdata)

workdir=$(mktemp -d "${RUNNER_TEMP:-${TMPDIR:-/tmp}}/phera-pgo.XXXXXX")
cleanup() {
    rm -rf "$workdir"
}
trap cleanup EXIT

prof_dir="$workdir/profraw"
prof_data="$workdir/phera.profdata"
mkdir -p "$prof_dir"

target_dir="${CARGO_TARGET_DIR:-$repo_root/target}"
target_args=()
if [[ -n "$target" ]]; then
    target_args=(--target "$target")
    binary="$target_dir/$target/release/phera"
else
    binary="$target_dir/release/phera"
fi

base_rustflags="${RUSTFLAGS:-}"
# Leap 4 L1I code layout on top of any caller flags on Linux x86_64 (ELF):
# split the cold basic blocks of hot functions into `.text.unlikely` and align
# functions to 64 B. Repeated here because an env `RUSTFLAGS` overrides
# `.cargo/config.toml`. BOLT handles splitting itself on the final pass.
layout_flags=""
if [[ "${target:-}" == x86_64-*linux* ]] || { [[ -z "${target:-}" ]] && [[ "$(uname -s)" == "Linux" ]] && [[ "$(uname -m)" == "x86_64" ]]; }; then
    layout_flags="-Cllvm-args=-split-machine-functions -Cllvm-args=-align-all-functions=6"
fi

# Both passes must compile the same VM and feature set.
build_args=(
    ${locked_args[@]+"${locked_args[@]}"} --release -p phera-cli --bin phera
    ${feature_args[@]+"${feature_args[@]}"} ${target_args[@]+"${target_args[@]}"}
)

echo "==> [1/4] Building PGO-instrumented phera (thin LTO link, full crate instrumentation)"
RUSTFLAGS="${base_rustflags:+$base_rustflags }${layout_flags:+$layout_flags }-Cprofile-generate=$prof_dir" \
    cargo rustc "${build_args[@]}" -- -Clto=thin

if [[ ! -x "$binary" ]]; then
    echo "Expected instrumented binary at $binary" >&2
    exit 1
fi

# Clear any profile files written by build scripts during compilation.
rm -rf "$prof_dir"
mkdir -p "$prof_dir"

cat > "$workdir/train-general.php" <<'PHP'
<?php
declare(strict_types=1);

// Generic PHP training script covering guarded-loop execution (alive __destruct),
// magic accessors, WeakMap, cloning, regex, dates, JSON, mbstring, formatting,
// closures, array callbacks, traits, class constants, and exceptions.

final class ScopeGuard {
    public int $closed = 0;
    public function __destruct() { $this->closed++; }
}

trait HasLabel {
    public function label(): string { return static::class . ':' . $this->id; }
}

class Record {
    use HasLabel;
    public const KIND = 'record';
    public int $id;
    public string $name;
    public array $attributes = [];
    public array $casts = ['score' => 'float', 'active' => 'bool'];
    public ?Record $parent = null;

    public function __construct(int $id, string $name, array $attributes) {
        $this->id = $id;
        $this->name = $name;
        $this->attributes = $attributes;
    }

    public function __get(string $key): mixed {
        return $this->attributes[$key] ?? null;
    }

    public function __isset(string $key): bool {
        return isset($this->attributes[$key]);
    }

    public function __clone(): void {
        $this->attributes['cloned'] = true;
    }

    public function summary(): array {
        $slug = preg_replace_callback('/[A-Z]/', static fn(array $m): string => '-' . strtolower($m[0]), $this->name);
        $tag = '';
        if (preg_match('/^([a-z0-9_-]+)/i', $slug, $match)) {
            $tag = $match[1];
        }
        $dt = new DateTimeImmutable('2026-06-15 12:30:45', new DateTimeZone('UTC'));
        $formatted = $dt->format('Y-m-d\TH:i:sP');
        $excerpt = mb_substr($this->title ?? $this->name, 0, 12, 'UTF-8');
        return [
            'kind' => self::KIND,
            'label' => $this->label(),
            'tag' => $tag,
            'excerpt' => $excerpt,
            'len' => mb_strlen($excerpt, 'UTF-8'),
            'score' => sprintf('%.2f', (float) ($this->score ?? 0)),
            'at' => $formatted,
            'parent' => $this->parent?->name,
        ];
    }
}

$guard = new ScopeGuard();
$cache = new WeakMap();
$root = new Record(0, 'RootNode', ['title' => 'Héllo Wörld — Phera', 'score' => 98.5]);
$records = [];
for ($i = 1; $i <= 40; $i++) {
    $r = new Record($i, 'ItemName' . $i, ['title' => 'Entry #' . $i . ' café', 'score' => $i * 1.25, 'active' => ($i % 2) === 0]);
    $r->parent = $root;
    $records[] = $r;
    $cache[$r] = $i * 3;
}

$total = 0;
for ($round = 0; $round < 250; $round++) {
    $rows = array_map(static function (Record $r) use ($cache): array {
        $copy = clone $r;
        $s = $copy->summary();
        $s['cached'] = $cache[$r] ?? 0;
        return $s;
    }, $records);
    $filtered = array_filter($rows, static fn(array $row): bool => $row['cached'] > 0);
    $json = json_encode(array_values($filtered));
    $decoded = json_decode($json, true);
    $total += count($decoded) + strlen(implode(',', array_column($decoded, 'tag')));
    if (($round % 50) === 0) {
        try {
            throw new RuntimeException('expected');
        } catch (RuntimeException $e) {
            $total += strlen($e->getMessage());
        } finally {
            $total += 1;
        }
    }
}
echo $total, "\n";
PHP

web_dir="$workdir/web"
mkdir -p "$web_dir"
cat > "$web_dir/index.php" <<'PHP'
<?php
declare(strict_types=1);

final class RequestGuard { public function __destruct() {} }
$guard = new RequestGuard();
$items = [];
for ($i = 0; $i < 10; $i++) {
    $items[] = [
        'id' => $i,
        'label' => sprintf('item-%02d', $i),
        'ok' => preg_match('/^item-\d+$/', sprintf('item-%02d', $i)) === 1,
    ];
}
header('Content-Type: application/json');
echo json_encode(['status' => 'ok', 'count' => count($items), 'items' => $items]);
PHP

train_generic() {
    for script in "$repo_root"/benchmarks/bench-*.php; do
        case "$(basename "$script")" in
            bench-phera-http.php) continue ;;
        esac
        "$binary" "$script" >/dev/null
    done

    "$binary" "$workdir/train-general.php" >/dev/null

    python3 - "$binary" "$repo_root/benchmarks/bench-phera-http.php" "$web_dir" <<'PY'
import http.client
import re
import selectors
import signal
import subprocess
import sys

binary, routes, web_dir = sys.argv[1], sys.argv[2], sys.argv[3]
proc = subprocess.Popen(
    [binary, "serve", "--listen", "127.0.0.1:0", "--workers", "1", "--routes", routes, web_dir],
    stdout=subprocess.PIPE,
    stderr=subprocess.PIPE,
)
try:
    sel = selectors.DefaultSelector()
    sel.register(proc.stdout, selectors.EVENT_READ)
    if not sel.select(timeout=15):
        raise RuntimeError("phera serve did not announce its listener")
    banner = proc.stdout.readline()
    match = re.search(rb"http://127\.0\.0\.1:(\d+)", banner)
    if not match:
        raise RuntimeError(f"unexpected listener banner: {banner!r}")
    port = int(match.group(1))

    conn = http.client.HTTPConnection("127.0.0.1", port, timeout=15)
    try:
        for _ in range(1000):
            for path in ("/plaintext", "/json", "/users/42", "/index.php"):
                conn.request("GET", path)
                resp = conn.getresponse()
                body = resp.read()
                if resp.status != 200 or not body:
                    raise RuntimeError(f"GET {path} failed with HTTP {resp.status}")
    finally:
        conn.close()
finally:
    proc.send_signal(signal.SIGTERM)
    try:
        proc.wait(timeout=15)
    except subprocess.TimeoutExpired:
        proc.kill()
        proc.wait(timeout=5)
        raise
PY
}

export LLVM_PROFILE_FILE="$prof_dir/phera-%p-%m.profraw"
if [[ -n "$trainer" ]]; then
    echo "==> [2/4] Running application training with $trainer"
    "$trainer" "$(cd "$(dirname "$binary")" && pwd)/phera"
else
    echo "==> [2/4] Running generic training workloads"
    train_generic
fi
unset LLVM_PROFILE_FILE

shopt -s nullglob
profraw_files=("$prof_dir"/*.profraw)
shopt -u nullglob
if [[ ${#profraw_files[@]} -eq 0 ]]; then
    echo "No .profraw files produced during training." >&2
    exit 1
fi

echo "==> [3/4] Merging ${#profraw_files[@]} profile files with $llvm_profdata"
"$llvm_profdata" merge -o "$prof_data" "${profraw_files[@]}"
"$llvm_profdata" show --topn=5 "$prof_data"

echo "==> [4/4] Building final fat-LTO PGO release binary"
if [[ -n "$bolt_output" ]]; then
    # Cargo appends RUSTFLAGS after the cargo rustc arguments. Disable
    # pre-splitting here so BOLT gets the complete control-flow graph.
    RUSTFLAGS="${base_rustflags:+$base_rustflags }-Cllvm-args=-split-machine-functions=false -Cllvm-args=-align-all-functions=4 -Cprofile-use=$prof_data" \
        cargo rustc "${build_args[@]}" -- -C link-arg=-Wl,--emit-relocs
    python3 tools/bolt.py "$binary" --train-with "$trainer" --output "$bolt_output"
    echo "==> Built BOLT release binary: $bolt_output"
else
    RUSTFLAGS="${base_rustflags:+$base_rustflags }${layout_flags:+$layout_flags }-Cprofile-use=$prof_data" \
        cargo build "${build_args[@]}"
fi

echo "==> Built PGO release binary: $binary"
