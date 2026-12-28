#!/usr/bin/env python3
"""Serve .github/training with an instrumented Phera and ask for all its pages.

Usage: train-web.py PHERA [ROUNDS]

The rounds are divided over the ways to serve an application: each request
from the top, after `phera serve --warmup`, and as a copy of the state that a
worker keeps at `Phera\\snapshot()`.
"""

import http.client
import json
import os
import pathlib
import re
import selectors
import signal
import subprocess
import sys
import tempfile

ROOT = pathlib.Path(__file__).resolve().parents[1] / "training"
JSON = {"Accept": "application/json"}
PROGRAM = {"Authorization": "Bearer training", **JSON}
FORM = {"Content-Type": "application/x-www-form-urlencoded", "Authorization": "Bearer training"}
BODY = {**PROGRAM, "Content-Type": "application/json; charset=utf-8"}
ORDER = json.dumps(
    {
        "customer": 3,
        "mail": "someone@example.org",
        "start": "2026-01-01",
        "day": "2026-02-03",
        "note": "Two *big* boxes",
        "lines": [{"product": 2, "quantity": 2}, {"product": "4", "quantity": 1, "code": "AB12"}],
    }
)
WRONG = json.dumps({"customer": "x", "mail": "a", "day": "2026-02-31", "lines": [{"quantity": 200, "code": "b"}]})

# How often in a round, status, method, address, headers and body.
REQUESTS = [
    (2, 200, "GET", "/articles", {}, None),
    (1, 200, "GET", "/articles?page=2", {}, None),
    (1, 200, "GET", "/articles/7", {}, None),
    (1, 200, "GET", "/catalog", {}, None),
    (1, 404, "GET", "/articles/99", {}, None),
    (1, 200, "GET", "/page/some-title", {}, None),
    (1, 200, "GET", "/small", {}, None),
    (2, 200, "GET", "/shop/orders", {"Accept-Language": "nl-BE,nl;q=0.9,en;q=0.5"}, None),
    (1, 200, "GET", "/shop/orders?page=3&state=open,sent&size=5", {}, None),
    (3, 200, "GET", "/shop/orders?size=15", JSON, None),
    (3, 200, "GET", "/shop/orders/7", JSON, None),
    (1, 200, "GET", "/shop/orders/12?group=planning", {}, None),
    (1, 200, "GET", "/shop/orders/new", {}, None),
    (1, 200, "GET", "/shop/report", {"Accept-Language": "nl"}, None),
    (1, 200, "GET", "/shop/planning", {}, None),
    (1, 200, "GET", "/shop/planning?days=4&from=7&monday=2026-06-01", JSON, None),
    (1, 400, "GET", "/shop/planning?hours=4", JSON, None),
    (1, 404, "GET", "/shop/orders/999", JSON, None),
    (1, 404, "GET", "/shop/nothing", {}, None),
    (1, 200, "PATCH", "/shop/orders/5/state/sent", PROGRAM, None),
    (1, 409, "PATCH", "/shop/orders/5/state/open", PROGRAM, None),
    (2, 201, "POST", "/shop/orders", BODY, ORDER),
    (1, 422, "POST", "/shop/orders", BODY, WRONG),
    (1, 302, "POST", "/shop/orders", FORM, "customer=2&mail=no&note=hello+there"),
    (2, 200, "GET", "/theme", {}, None),
]


def ask(connection, status, method, address, headers, body):
    connection.request(method, address, body=body, headers=headers)
    response = connection.getresponse()
    content = response.read()
    if response.status != status:
        raise RuntimeError(f"{method} {address}: HTTP {response.status}, not {status}\n{content[:2000].decode(errors='replace')}")
    cookie = response.getheader("Set-Cookie")
    return cookie.split(";", 1)[0] if cookie else None


def train(phera, rounds, directory, requests, *options):
    messages = tempfile.TemporaryFile()
    server = subprocess.Popen(
        [phera, "serve", "--listen", "127.0.0.1:0", "--workers", "1", *options, directory],
        cwd=ROOT,
        stdout=subprocess.PIPE,
        stderr=messages,
    )
    try:
        with selectors.DefaultSelector() as ready:
            ready.register(server.stdout, selectors.EVENT_READ)
            if not ready.select(timeout=30):
                raise RuntimeError("phera serve did not announce its listener")
        banner = server.stdout.readline()
        port = re.search(rb"http://127\.0\.0\.1:(\d+)", banner)
        if port is None:
            raise RuntimeError(f"unexpected listener banner: {banner!r}")
        connection = http.client.HTTPConnection("127.0.0.1", int(port[1]), timeout=30)
        cookie = None
        for _ in range(rounds):
            for times, status, method, address, headers, body in requests:
                for _ in range(times):
                    known = {"Cookie": cookie} if cookie else {}
                    cookie = ask(connection, status, method, address, {**headers, **known}, body) or cookie
        connection.close()
    finally:
        # The profile is written when the server ends by itself.
        server.send_signal(signal.SIGTERM)
        try:
            server.wait(timeout=30)
        except subprocess.TimeoutExpired:
            server.kill()
            server.wait()
            raise
        messages.seek(0)
        sys.stderr.buffer.write(said := messages.read())
    # A state that cannot be kept would train the ordinary way once more.
    if b"DEFECT" in said:
        raise RuntimeError(f"{directory} was not served as it should be")


def main():
    phera = os.path.abspath(sys.argv[1])
    rounds = int(sys.argv[2]) if len(sys.argv) > 2 else 60
    with tempfile.TemporaryDirectory(prefix="phera-training.") as storage:
        os.environ["TRAINING_STORAGE"] = storage
        shop = [request for request in REQUESTS if request[3].startswith("/shop")]
        part = -(-rounds // 3)
        train(phera, part, "public", REQUESTS)
        train(phera, part, "public", REQUESTS, "--warmup", "/shop/orders", "--warmup", "/articles")
        train(phera, part, "kept", shop)


if __name__ == "__main__":
    main()
