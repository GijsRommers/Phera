#!/usr/bin/env python3
"""Closed-loop HTTP sweep with an independent expected body for every request."""
import argparse
from concurrent.futures import ThreadPoolExecutor
import hashlib
import http.client
import json
import math
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import threading
import time
from urllib.parse import urlsplit


def encode(value):
    return json.dumps(value, separators=(",", ":")).encode()


def tfb_cases(php):
    root = Path(__file__).resolve().parents[1] / "tfb"
    with tempfile.TemporaryDirectory() as temp:
        env = dict(os.environ, BENCH_SQLITE=temp + "/oracle.sqlite")
        subprocess.run([php, root / "seed.php"], env=env, check=True)
        fortunes = subprocess.check_output(
            [php, "-r", '$_SERVER["REQUEST_URI"]="/fortunes"; require $argv[1];',
             root / "public/index.php"], env=env)
    yield "plaintext", [("/plaintext", b"Hello, World!")]
    yield "json", [("/json", encode({"message": "Hello, World!"}))]
    yield "fortunes", [("/fortunes", fortunes)]
    # Mutations must come last. Vary keys and updates across connections.
    for route in ["db", "queries?queries=20", "cached-queries?count=20", "updates?queries=20"]:
        cases = []
        for seed in range(1, 257):
            state = seed
            rows = []
            for _ in range(1 if route == "db" else 20):
                state = (state * 1103515245 + 12345) & 0x7fffffff
                key = 1 + state % 10000
                number = 1 + key * 7919 % 10000
                if route.startswith("updates"):
                    state = (state * 1103515245 + 12345) & 0x7fffffff
                    number = 1 + state % 10000
                rows.append({"id": key, "randomNumber": number})
            path = "/" + route + ("&" if "?" in route else "?") + f"seed={seed}"
            cases.append((path, encode(rows[0] if route == "db" else rows)))
        yield route, cases


def io_cases(counts, url):
    for count in counts:
        payload = "".join(f"Product {1 + i * 73 % 1000}\n" for i in range(count))
        body = encode({"queries": count, "checksum": hashlib.sha256(payload.encode()).hexdigest()})
        query = ("?" + url.query + "&" if url.query else "?") + f"queries={count}"
        yield f"queries={count}", [(query, body)]


def sweep(args, url, name, cases, concurrency):
    connection = http.client.HTTPSConnection if url.scheme == "https" else http.client.HTTPConnection
    prefix = url.path.rstrip("/") if args.tfb else url.path or "/"
    targets = [(prefix + path, body, hashlib.sha256(body).digest()) for path, body in cases]
    start = threading.Barrier(concurrency + 1, timeout=60)

    def client(index):
        conn = connection(url.hostname, url.port, timeout=args.timeout)
        times = []
        errors = 0
        first = None
        start.wait()
        for i in range(index, args.requests, concurrency):
            path, expected, digest = targets[i % len(targets)]
            before = time.perf_counter()
            try:
                conn.request("GET", path)
                response = conn.getresponse()
                body = response.read()
                times.append((time.perf_counter() - before) * 1000)
                if response.status != 200 or body != expected or hashlib.sha256(body).digest() != digest:
                    errors += 1
                    first = first or f"{path}: HTTP {response.status}, {body[:120]!r}"
            except (OSError, http.client.HTTPException) as exc:
                errors += 1
                first = first or str(exc)
                conn.close()
        conn.close()
        return times, errors, first

    with ThreadPoolExecutor(concurrency) as pool:
        futures = [pool.submit(client, i) for i in range(concurrency)]
        before = time.perf_counter()
        start.wait()
        results = [f.result() for f in futures]
        elapsed = time.perf_counter() - before
    times = sorted(t for batch, _, _ in results for t in batch)
    errors = sum(n for _, n, _ in results)
    if errors:
        print(next(msg for _, _, msg in results if msg), file=sys.stderr)
    rss = None
    if args.pid:
        rss = sum(int(subprocess.check_output(["ps", "-o", "rss=", "-p", str(pid)]))
                  for pid in args.pid) / 1024
    row = dict(route=name, c=concurrency, requests=args.requests,
               rps=round((args.requests - errors) / elapsed, 2))
    for p in (50, 95, 99):
        row[f"p{p}_ms"] = round(times[math.ceil(len(times) * p / 100) - 1], 3) if times else None
    row.update(errors=errors, error_pct=100 * errors / args.requests, rss_mib=rss,
               sha256="FAIL" if errors else "verified")
    return row


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("url")
    parser.add_argument("--tfb", action="store_true", help="run seven routes on a freshly seeded server")
    parser.add_argument("--php", default=os.getenv("PHERA_PHP", "php"))
    parser.add_argument("--queries", type=int, nargs="+", default=[5, 10])
    parser.add_argument("--concurrency", type=int, nargs="+", default=[8, 32, 128, 256])
    parser.add_argument("--requests", type=int, default=2048, help="total requests per row")
    parser.add_argument("--timeout", type=float, default=30)
    parser.add_argument("--pid", type=int, action="append", help="repeat to sum local worker RSS")
    parser.add_argument("--json", type=Path, default=Path("results.json"))
    args = parser.parse_args()
    url = urlsplit(args.url)
    if url.scheme not in ("http", "https") or not url.hostname:
        parser.error("Pass an HTTP(S) URL")
    if min(args.concurrency) < 1 or max(args.concurrency) > args.requests:
        parser.error("Require 1 <= concurrency <= requests")
    if min(args.queries) < 1 or max(args.queries) > 100:
        parser.error("Require 1 to 100 queries")
    rows = []
    for name, cases in tfb_cases(args.php) if args.tfb else io_cases(args.queries, url):
        for c in args.concurrency:
            row = sweep(args, url, name, cases, c)
            if not rows:
                print("| " + " | ".join(row) + " |")
                print("|" + "---|" * len(row))
            print("| " + " | ".join("-" if x is None else str(x) for x in row.values()) + " |", flush=True)
            # Keep a reproducible fingerprint of the ordered body set in JSON.
            row["expected_sha256"] = [hashlib.sha256(body).hexdigest() for _, body in cases]
            rows.append(row)
    args.json.write_text(json.dumps(rows, indent=2) + "\n")
    return int(any(row["errors"] for row in rows))


if __name__ == "__main__":
    sys.exit(main())
