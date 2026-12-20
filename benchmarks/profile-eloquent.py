"""Compare incremental Eloquent and Carbon instructions with PHP 8.5 on Linux."""

import argparse
import csv
import os
from pathlib import Path
from statistics import median
import subprocess
import tempfile


PROGRAM = r"""<?php
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Carbon;

require $argv[1];
date_default_timezone_set('UTC');

class Sample extends Model {
    public function parseOne(string $v) { return $this->asDateTime($v); }
    public function sendOne($d) { return $this->serializeDate($d); }
}
class Author extends Model {}

$case = $argv[2];
$times = (int) $argv[3];
$raw = '2026-01-01 00:00:00';
$record = new Sample;
$record->setDateFormat('Y-m-d H:i:s');
$attrs = ['id' => 41, 'text' => 'Example', 'author_id' => 2];
if (!in_array($case, ['plain', 'plain-tree'], true)) {
    $attrs += ['created_at' => $raw, 'updated_at' => $raw];
}
$record->setRawAttributes($attrs, true);
if (str_ends_with($case, 'tree')) {
    $relation = new Author;
    $relation->setDateFormat('Y-m-d H:i:s');
    $relation->setRawAttributes($attrs, true);
    $record->setRelation('author', $relation);
}
$date = $record->parseOne($raw);
for ($i = 0; $i < $times; ++$i) {
    $result = match ($case) {
        'plain', 'dates' => $record->attributesToArray(),
        'plain-tree', 'dates-tree' => $record->toArray(),
        'parse' => $record->parseOne($raw),
        'serialize' => $record->sendOne($date),
        'json' => $date->toJSON(),
        'instance' => Carbon::instance($date),
        'iso' => $date->isoFormat('YYYY-MM-DD[T]HH:mm:ss.SSSSSS[Z]'),
        'format' => $date->format('Y-m-d\TH:i:s.u\Z'),
        'control' => null,
    };
}
echo $case, ' ', json_encode($result, JSON_THROW_ON_ERROR), "\n";
"""

CASES = {
    "control": 200, "format": 200, "iso": 200, "json": 200,
    "instance": 200, "serialize": 200, "parse": 200,
    "plain": 100, "dates": 100, "plain-tree": 50, "dates-tree": 50,
}


def instructions(command, script, autoload, case, count):
    report = script.with_suffix(".csv")
    result = subprocess.run(
        ["perf", "stat", "-x,", "-e", "instructions:u", "-o", report,
         "--", *command, script, autoload, case, str(count)],
        env=dict(os.environ, LC_ALL="C", XDEBUG_MODE="off"),
        capture_output=True,
    )
    if result.returncode or result.stderr or not result.stdout.startswith(f"{case} ".encode()):
        raise SystemExit(f"{command[0]} {case} failed\n{result.stderr!r}\n{result.stdout!r}")
    with report.open() as stream:
        for row in csv.reader(stream):
            if len(row) >= 3 and row[2] == "instructions:u" and row[0].isdigit():
                return result.stdout, int(row[0])
    raise SystemExit(f"Missing instructions counter for {command[0]}\n{report.read_text()}")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("phera")
    parser.add_argument("laravel", type=Path, help="Laravel project with Composer dependencies")
    parser.add_argument("--php", default=os.environ.get("PHERA_PHP", "php"))
    parser.add_argument("--rounds", type=int, default=3)
    args = parser.parse_args()
    autoload = args.laravel.resolve() / "vendor/autoload.php"
    if not autoload.is_file():
        parser.error(f"Missing {autoload}")
    if args.rounds < 1:
        parser.error("--rounds must be positive")
    version = subprocess.check_output([args.php, "-r", "echo PHP_VERSION;"], text=True)
    if not version.startswith("8.5."):
        parser.error(f"Set PHERA_PHP to PHP 8.5 (found {version})")
    engines = [
        [args.php, "-d", "opcache.enable_cli=1", "-d", "opcache.jit=disable",
         "-d", "opcache.file_update_protection=0"],
        [args.phera],
    ]
    print("case          batch   PHP (M)  Phera (M)  excess (M)")
    with tempfile.TemporaryDirectory() as directory:
        script = Path(directory) / "measure.php"
        script.write_text(PROGRAM)
        for case, batch in CASES.items():
            samples = [[], []]
            expected = None
            for trial in range(args.rounds):
                counts = {}
                direction = 1 if trial % 2 == 0 else -1
                for size in (1, 21)[::direction]:
                    for i in (0, 1)[::direction]:
                        output, counts[i, size] = instructions(
                            engines[i], script, autoload, case, size * batch
                        )
                        if expected is None:
                            expected = output
                        if output != expected:
                            raise SystemExit(f"{case} output mismatch\n{expected!r}\n{output!r}")
                for i in (0, 1):
                    samples[i].append((counts[i, 21] - counts[i, 1]) / 20e6)
            php, phera = map(median, samples)
            print(f"{case:13} {batch:5} {php:9.3f} {phera:10.3f} {phera - php:11.3f}", flush=True)


if __name__ == "__main__":
    main()
