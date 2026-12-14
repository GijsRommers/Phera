"""Run from the checkout with a diagnostic binary and a local Chirper fixture."""

import argparse
import hashlib
import re
import socket
import subprocess
import time
import urllib.request
from pathlib import Path

parser = argparse.ArgumentParser()
parser.add_argument("binary", type=Path)
parser.add_argument("app", type=Path)
parser.add_argument("oracle", type=Path)
parser.add_argument("out", type=Path)
args = parser.parse_args()
out = args.out.resolve()
binary = args.binary.resolve()
(out / "diagnostic").mkdir(parents=True, exist_ok=True)
log = out / "diagnostic/trace.log"
port = 18379
path = "/api/v1/chirps"
address = f"127.0.0.1:{port}"


def request():
    req = urllib.request.Request(
        "http://" + address + path,
        headers={"Accept": "application/json", "Host": "127.0.0.1:18180"},
    )
    with urllib.request.urlopen(req, timeout=60) as response:
        body = response.read()
    assert len(body) == 13685
    assert (
        hashlib.sha256(body).hexdigest()
        == "e67f83c0954dadda80335cf84932b597a812fcf382e8cc08f260391c722d0a66"
    )


with log.open("wb") as stream:
    proc = subprocess.Popen(
        [
            binary,
            "serve",
            "--listen",
            address,
            "--workers",
            "1",
            "--preload",
            "--warmup",
            path,
            "public",
        ],
        cwd=args.app,
        stdout=stream,
        stderr=subprocess.STDOUT,
    )
    try:
        for _ in range(450):
            if proc.poll() is not None:
                raise RuntimeError(f"server exited, see {log}")
            try:
                with socket.create_connection(("127.0.0.1", port), timeout=0.2):
                    break
            except OSError:
                time.sleep(0.2)
        else:
            raise TimeoutError("server did not start")
        request()
        time.sleep(1)
        with log.open("rb") as events:
            events.seek(0, 2)
            request()
            time.sleep(1)
            (out / "chirper.trace").write_bytes(events.read())
    finally:
        proc.terminate()
        proc.wait(timeout=20)

for name in ("framework-patterns", "calls", "closures"):
    source = Path(f"benchmarks/bench-{name}.php").read_text()
    source = re.sub(r"run\((300000|200000)\)", "run(512)", source)
    source = re.sub(r"< (1000000|200000);", "< 512;", source)
    script = out / f"{name}.php"
    script.write_text(source)
    with (out / f"{name}.trace").open("wb") as stream:
        actual = subprocess.check_output([binary, script], stderr=stream)
    assert actual == subprocess.check_output([args.oracle, script]), name
