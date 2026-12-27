<?php
// Rows of MYSQLI_USE_RESULT come from the connection one by one: many at once,
// halves of them, with an error in between, or none because something closed it.
mysqli_report(MYSQLI_REPORT_ERROR | MYSQLI_REPORT_STRICT);
function connect(int $flags = 0): mysqli
{
    $db = mysqli_init();
    $db->real_connect('127.0.0.1', 'phera', 'phera', 'mysqli_ext', 33069, null, $flags);
    return $db;
}
function attempt(string $what, callable $f): void
{
    try {
        echo $what, ': ', json_encode($f()), "\n";
    } catch (Throwable $e) {
        echo $what, ': ', get_class($e), ' ', $e->getCode(), ' ', $e->getMessage(), "\n";
    }
}
set_error_handler(function ($no, $text) { echo "[$text]\n"; return true; });
$deep = str_contains(connect()->server_info, 'MariaDB') ? 'max_recursive_iterations' : 'cte_max_recursion_depth';
$many = 'WITH RECURSIVE n (i) AS (SELECT 1 UNION ALL SELECT i + 1 FROM n WHERE i < 3000) '
    . "SELECT i, IF(i % 7 = 0, NULL, REPEAT(CHAR(97 + i % 26), i % 400)) AS t, IF(i % 1000 = 0, REPEAT('x', 300000), '') AS large FROM n";
$fetch = [
    'assoc' => fn ($r) => $r->fetch_assoc(), 'row' => fn ($r) => $r->fetch_row(), 'both' => fn ($r) => $r->fetch_array(),
    'object' => fn ($r) => $r->fetch_object(), 'column' => fn ($r) => $r->fetch_column(), 'class' => fn ($r) => $r->fetch_object('ArrayObject'),
    'f assoc' => fn ($r) => mysqli_fetch_assoc($r), 'f row' => fn ($r) => mysqli_fetch_row($r), 'f both' => fn ($r) => mysqli_fetch_array($r),
    'f object' => fn ($r) => mysqli_fetch_object($r), 'f column' => fn ($r) => mysqli_fetch_column($r),
];
foreach ([0, MYSQLI_CLIENT_COMPRESS] as $flags) {
    $db = connect($flags);
    $db->query("SET SESSION $deep = 100000");
    foreach ($fetch as $way => $f) {
        $r = $db->query($many, MYSQLI_USE_RESULT);
        $hash = hash_init('crc32b');
        $count = 0;
        while ($x = $f($r)) {
            hash_update($hash, serialize($x) . json_encode($r->lengths));
            $count++;
        }
        echo $way, ' ', $count, ' ', hash_final($hash), ' ', json_encode([$x, $r->num_rows, $r->lengths, $f($r), $db->affected_rows]), "\n";
    }
    $r = $db->query($many, MYSQLI_USE_RESULT);
    $hash = hash_init('crc32b');
    foreach ($r as $k => $x) {
        hash_update($hash, $k . serialize($x));
    }
    echo 'each ', $k, ' ', hash_final($hash), ' ', $r->num_rows, "\n";
    foreach ($r as $x) {
        echo "again\n";
    }
}
$db = connect();
$few = "SELECT 1 AS a, 'one' AS b UNION ALL SELECT 2, NULL UNION ALL SELECT 3, 'three' UNION ALL SELECT 4, 'four'";
$bad = "SELECT i AS a, IF(i = 3, (SELECT 1 UNION ALL SELECT 2), i) AS b FROM (SELECT 1 AS i UNION ALL SELECT 2 UNION ALL SELECT 3 UNION ALL SELECT 4) AS x";
$between = [
    'nothing' => fn ($r, $db) => null,
    'query' => fn ($r, $db) => $db->query('SELECT 1'),
    'prepare' => fn ($r, $db) => $db->prepare('SELECT 1'),
    'close' => fn ($r, $db) => $db->close(),
    'free' => fn ($r, $db) => $r->free(),
    'all' => fn ($r, $db) => $r->fetch_all(),
    'seek' => fn ($r, $db) => $r->data_seek(0),
    'count' => fn ($r, $db) => mysqli_num_rows($r),
    'fields' => fn ($r, $db) => [$r->field_seek(1), $r->fetch_field()->name, $r->field_tell(), $r->num_rows, $r->lengths],
    'wrong column' => fn ($r, $db) => $r->fetch_column(7),
    'wrong mode' => fn ($r, $db) => $r->fetch_array(9),
    'break' => function ($r, $db) { foreach ($r as $x) return $x; },
    'next' => fn ($r, $db) => $db->next_result(),
    'more' => fn ($r, $db) => $db->more_results(),
    'ping' => fn ($r, $db) => $db->stat() !== '',
    'store' => fn ($r, $db) => $db->store_result(),
];
foreach ([MYSQLI_REPORT_OFF, MYSQLI_REPORT_ERROR | MYSQLI_REPORT_STRICT] as $mode) foreach (['few' => $few, 'bad' => $bad] as $kind => $sql) {
    mysqli_report($mode);
    foreach ($between as $name => $do) {
        foreach ($fetch as $way => $f) {
            if ($name !== 'nothing' && !in_array($way, ['assoc', 'f object'])) {
                continue;
            }
            $db = connect();
            echo "== $kind $name $way $mode\n";
            $says = function () use ($db, &$r) { attempt('says', fn () => [$db->errno, $db->affected_rows, $r->lengths]); };
            attempt('query', function () use ($db, $sql, &$r) { $r = $db->query($sql, MYSQLI_USE_RESULT); return $r->num_rows; });
            attempt('first', fn () => $f($r));
            $says();
            attempt('between', fn () => $do($r, $db));
            $says();
            for ($i = 0; $i < 5; $i++) {
                attempt('next', fn () => $f($r));
                $says();
            }
            attempt('after', fn () => [$r->num_rows, $r->lengths]);
            attempt('error', fn () => [$db->errno, $db->error]);
            attempt('free', fn () => $r->free());
            attempt('error', fn () => [$db->errno, $db->error, $db->affected_rows]);
            attempt('goes on', fn () => $db->query('SELECT 5')->fetch_row());
        }
    }
}
// Nothing keeps the connection.
$r = connect()->query($few, MYSQLI_USE_RESULT);
attempt('without a connection', fn () => $r->fetch_assoc());
attempt('again', fn () => mysqli_fetch_object($r));
attempt('each', function () use ($r) { foreach ($r as $x) echo json_encode($x), "\n"; });
// Results of several statements, each read in part.
$db = connect();
$db->multi_query("$few; $few; SELECT 'last' AS a");
do {
    $r = $db->use_result();
    echo json_encode([$r->fetch_assoc(), $r->fetch_object(), mysqli_fetch_row($r)]), "\n";
    $r->free();
} while ($db->more_results() && $db->next_result());
$db->options(MYSQLI_OPT_INT_AND_FLOAT_NATIVE, true);
$r = $db->query($few, MYSQLI_USE_RESULT);
while ($x = $r->fetch_row()) {
    echo json_encode($x), "\n";
}
foreach (['read to the end' => fn () => null, 'freed' => fn () => $r->free()] as $state => $f) {
    $f();
    foreach (['current_field', 'field_count', 'lengths', 'num_rows', 'type', 'other'] as $name) {
        attempt("$state $name", fn () => $r->$name);
        attempt('or', fn () => [$r->$name ?? 'nothing', isset($r->$name), empty($r->$name), property_exists($r, $name)]);
        attempt('write', function () use ($r, $name) { if ($name !== 'other') $r->$name = 1; });
        attempt('unset', function () use ($r, $name) { unset($r->$name); });
    }
}
attempt('of a connection', function () use ($db) { unset($db->errno, $db->info); return $db->errno; });
attempt('of a statement', function () use ($db) { $s = $db->prepare('SELECT 1'); unset($s->errno, $s->num_rows); return $s->errno; });
$never = (new ReflectionClass('mysqli_result'))->newInstanceWithoutConstructor();
foreach (['fetch_row', 'fetch_all', 'fetch_field', 'free'] as $method) {
    attempt($method, fn () => $never->$method());
}
echo "end\n";
