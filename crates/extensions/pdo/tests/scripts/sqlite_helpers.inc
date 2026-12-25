<?php
// $argv[1] is a directory for this script alone.
$F = $argv[1] . '/h.sqlite';

function db($options = [], $file = null)
{
    global $F;
    return new PDO('sqlite:' . ($file ?? $F), null, null, $options);
}

/** Prints what a call returns or throws. */
function t(callable $f)
{
    try {
        echo json_encode($f(), JSON_PARTIAL_OUTPUT_ON_ERROR | JSON_PRESERVE_ZERO_FRACTION), "\n";
    } catch (Throwable $e) {
        echo get_class($e), '|', $e->getCode(), '|', $e->getMessage(), '|', json_encode($e->errorInfo ?? null), "\n";
    }
}

/** A table with $n rows. */
function fill($p, $n = 100, $table = 't')
{
    $p->exec("CREATE TABLE $table(id INTEGER PRIMARY KEY, a TEXT, b)");
    $p->beginTransaction();
    $s = $p->prepare("INSERT INTO $table(a, b) VALUES (?, ?)");
    for ($i = 1; $i <= $n; $i++) {
        $s->execute(["n$i", $i * 2]);
    }
    $p->commit();
}
