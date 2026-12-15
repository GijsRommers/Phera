# PHP runtime microbenchmarks

Run `cargo build --release -p phera-cli`, then `target/release/phera benchmarks/bench-objects.php` and `php -n benchmarks/bench-objects.php`. Repeat for each `bench-*.php`; stdout must match exactly.

Preserve the baseline binary before changing code. Record a starting reference series, then a final series, each with nine rounds in baseline/new/PHP order. Record whole-process CPU time (user + system, using `/usr/bin/time -l` or Python `resource.getrusage`) and monotonic wall time; report both medians and use CPU time for targets. Record `uptime` and other running work without changing processes belonging to others. If any final baseline median differs from its reference by more than 5%, repeat the final series, up to three series; report all unstable series and their load averages if none settles.

The additional cases exercise five million mixed method iterations, typed and array property mutation, interface-typed hierarchy calls, and construction plus loop-based merge sorting of 200,000 objects. They intentionally include compilation and process startup in timings.
Run `bench-exceptions.php` against Phera and `php -n` for one million calls, a throw every tenth call, and `finally`; its CPU target is at most 6 times PHP.
Run `bench-closures.php` for captures, arrow callbacks and method factories; target: 6x PHP CPU.

On macOS, run `python3 benchmarks/bench-http.py target/release/phera --baseline /path/to/main/phera`
to measure retired instructions for 200 and 1,000 PHP requests on one worker.
The script alternates baseline and candidate, keeps the HTTP connection open,
checks every response, and reports the median of six runs per binary. The
measurement includes starting and stopping the server and the first script
compilation. `--requests` and `--rounds` override the defaults.

The three `bench-function-*.php` scripts run their loops inside functions, which is where real code spends its time. The older scripts keep their loops at the top level of the file, and until November 2026 top-level code had its own, faster interpreter path, so those scripts alone gave too good a picture. Keep both kinds when comparing builds.

`bench-calls.php` mixes calls of many shapes (typed and untyped functions, defaults, variadics, instance, static, private and parent methods, getters returning floats, strings and arrays, constructors) inside one function. On 17 November 2026 it ran at 12 times PHP's CPU time; it is the reference for the call work in docs/architecture.md section 10.

## Measure inside the process

Until 17 November 2026 the comparisons with PHP used whole-process CPU time. `php -n` needs about 40 ms to start and Phera about 2 ms, so on scripts that run for 50 to 250 ms the start-up hid most of the difference: a loop reported as "1.4 times PHP" was really 5 times. Compare runtimes with a clock inside the script:

```php
$started = hrtime(true);
// the work
echo (hrtime(true) - $started) / 1e6, " ms\n";
```

Whole-process time is still right for comparing two builds of Phera with each other. Figures quoted as "times PHP" in commit messages before that date are too favourable to Phera by a factor of two to four.

`bench-framework-patterns.php` runs, inside methods, what framework code does on every request: elements of array properties read and tested (`isset($this->bindings[$id])`, `$this->items[$group][$key] ?? $default`), string comparison and concatenation, `??` on variables, `!`, `static::class`, protected calls between a class and its parent, and namespaced calls of built-in functions. On 20 November 2026 it ran at 9.7 times PHP's instructions before the interpreter's second round (architecture.md 10.9 and 10.10) and 4.4 times after it; the other scripts in this directory were then between 1 and 4 times, so this one stands for the framework gap that they do not show.

## Ecosystem, CPU, workers and HTTP

Run from the repository root on Linux or macOS with Python 3.9+, PHP 8.5
(PDO SQLite, mbstring) and `ps`. No Python packages or Composer install needed.
Use the same PHP configuration for all reference runs. Disable profiling extensions.

```sh
cargo build --release -p phera-cli
export PATH="$PWD/target/release:$PATH"
export PHERA_PHP="$(command -v php)"  # point at PHP 8.5 if different
export XDEBUG_MODE=off
"$PHERA_PHP" -v
python3 benchmarks/run_ecosystem.py --rounds 3
python3 benchmarks/queue-worker/run_queue_worker.py
python3 benchmarks/toolchain/run_toolchain_bench.py
```

The CLI sweep alternates execution order, compares every stdout byte to PHP
and prints median wall milliseconds including startup. Select cases with
`--cases mandelbrot n-body spectral-norm fannkuch-redux binary-trees sieve matrix json-crypto-regex ecosystem`.
For a different CLI use e.g. `--candidate 'php -d opcache.enable_cli=1 -d opcache.jit_buffer_size=64M -d opcache.jit=tracing'`
or `--candidate 'frankenphp php-cli'`. To exercise a single compiled CLI entry,
set `BENCH_CASE` before invoking the binary built from `cpu-calc/compute.php`.
Pass `--zend /path/to/php-src/Zend/bench.php` to also run upstream's own timing
suite separately. Its timing lines are variable and excluded from digest checks.

The worker processes 10,000 receipts in one process using a fresh temporary
WAL database per run. It pauses on stderr checkpoints while the parent reads
RSS with `ps`. Jobs/s includes setup and teardown but excludes those sampling
pauses. Compare RSS within each runtime. Allocator accounting differs, and
four snapshots alone cannot prove absence of leaks. Without `BENCH_SAMPLE`
the script runs unattended and prints only the digest.

The toolchain runner generates 250 pairs of related PHP classes. It times
level-1 checks, detects a separate `analyze` command if advertised, and runs
PHPStan and Composer when on PATH. Use `--corpus path/to/src` to substitute a
PHP-only analysis tree. Peak RSS comes from wait4 for each command. Optimized
autoload generation always starts without vendor files and checks every
fixture class path independently of tool-specific bootstrap entries.

### Sequential I/O

Use a disposable database. Seed once before starting workers, using the same
environment and filesystem as the server. Keep DB and cache files outside
the document root. The following commands run a local sweep.

```sh
export BENCH_SQLITE="$(mktemp -d)/products.sqlite"
BENCH_SEED=1 "$PHERA_PHP" benchmarks/async-io/public/index.php
phera serve --listen 127.0.0.1:8080 --workers 2 benchmarks/async-io/public/index.php &
server=$!
# Once the listener is ready
python3 benchmarks/async-io/run_async_io.py http://127.0.0.1:8080/ --pid "$server" --json io.json > io.md
kill "$server"
```

The default is SQLite WAL. Set `BENCH_DRIVER=pgsql` or `mysql` with
`BENCH_DSN` (including driver prefix), `BENCH_USER`, `BENCH_PASSWORD` and the
corresponding PDO driver. For `redis` use the Redis extension, `BENCH_HOST`,
`BENCH_PORT` and optional `BENCH_PASSWORD`. Seeding replaces the contents of
`bench_products` or overwrites `bench:product:1` through `bench:product:1000`.
Set `BENCH_DELAY_MS` on the server for delay per query via pg_sleep, SLEEP
or usleep (SQLite and Redis). Each request executes sequential operations.
Concurrency comes from overlapping requests. The optional sleep may block
workers depending on the runtime.

### Seven TechEmpower-style routes

```sh
export BENCH_SQLITE="$(mktemp -d)/world.sqlite"
"$PHERA_PHP" benchmarks/tfb/seed.php
phera serve --listen 127.0.0.1:8080 --workers 2 benchmarks/tfb/public/index.php &
server=$!
# Once the listener is ready
python3 benchmarks/async-io/run_async_io.py http://127.0.0.1:8080 --tfb --pid "$server" --json tfb.json > tfb.md
kill "$server"
```

Reseed before **each** sweep. This replaces World and Fortune and writes a
packed read-only snapshot of 10,000 worlds beside the database. The cached
route loads that 20 KB file once per request and performs indexed lookups
in memory without SQL. This is a portable SQLite variant for comparisons,
not an official TFB submission. The runner checks plaintext, JSON, escaped
and sorted fortunes, one world, 20 queries, 20 cached reads and finally
20 updates in a write transaction. Reads precede mutations. The runner
cycles 256 seeds for reproducible IDs and writes. Unseeded traffic gets
fresh random seeds. SQLite serializes writers, so report its separate tail
latencies. Use dedicated local test instances, as GET /updates writes data.

### Other servers and measurement

Replace the server command with e.g. `"$PHERA_PHP" -S 127.0.0.1:8080 benchmarks/tfb/public/index.php`
for a single-process correctness check. For FPM/nginx, FrankenPHP or an
Octane adapter, route requests to the corresponding public/index.php with
the original URI, query string and benchmark environment. Use the same
fixture path and permissions for every worker. For a Phera bytecode run use
`phera build --bytecode -o /tmp/io.phb benchmarks/async-io` followed by
`phera serve --image /tmp/io.phb benchmarks/async-io/public`.

Both modes default to 2,048 requests per row at 8, 32, 128 and 256 clients.
For smoke tests use `--concurrency 8 --requests 64`. Override async counts
with `--queries 5 10`. The client uses one thread per connection, checks
HTTP 200, exact bytes and SHA-256, and exits nonzero after reporting errors.
RPS counts successful responses, percentiles cover completed HTTP responses
including connection setup, and RSS is a post-row sample summed across
repeated local `--pid` arguments (shared pages may be counted twice).
Omit PIDs for remote targets. Run on a separate load host and check client
CPU headroom before interpreting saturation results.
