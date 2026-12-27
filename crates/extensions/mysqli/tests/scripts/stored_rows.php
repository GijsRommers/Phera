<?php
// A mysqli result decodes a row when it is fetched: every way to fetch, for
// every type, in any order, and what `lengths` says of the last row.
mysqli_report(MYSQLI_REPORT_ERROR | MYSQLI_REPORT_STRICT);
function connect(bool $native): mysqli
{
    $db = mysqli_init();
    $db->options(MYSQLI_OPT_INT_AND_FLOAT_NATIVE, $native);
    $db->real_connect('127.0.0.1', 'phera', 'phera', 'mysqli_ext', 33069);
    $db->set_charset('utf8mb4');
    $db->query("SET time_zone = '+00:00'");
    $db->query('CREATE TEMPORARY TABLE stored_rows (
        id INT PRIMARY KEY, tiny TINYINT, un TINYINT UNSIGNED, small SMALLINT, big BIGINT, ubig BIGINT UNSIGNED,
        f FLOAT, d DOUBLE, f2 FLOAT(7,2), dc DECIMAL(10,3), zero INT(6) ZEROFILL, y YEAR, b BIT(12),
        dt DATE, tm TIME(2), at DATETIME(3), ts TIMESTAMP NULL, s VARCHAR(400), t MEDIUMTEXT, bin VARBINARY(20),
        e ENUM("a", "bé"), j JSON, blank VARCHAR(3))');
    $db->query("INSERT INTO stored_rows VALUES
        (1, -5, 250, -300, -9223372036854775808, 18446744073709551615, 1.5, 0.1, 12.5, 1.5, 42, 2026, b'101',
         '2026-02-01', '-12:30:00.25', '2026-02-01 10:11:12.5', '2026-01-01 00:00:00', 'één', REPEAT('t', 300), 0x00ff00, 'bé', '{\"a\": 1}', ''),
        (2, 0, 0, 0, 0, 0, 0, -0.0, 0, 0, 0, 1901, b'0', '1000-01-01', '00:00:00', '1000-01-01 00:00:00', NULL, '0', '', '', 'a', '[]', ''),
        (3, NULL, NULL, NULL, NULL, NULL, NULL, NULL, NULL, NULL, NULL, NULL, NULL, NULL, NULL, NULL, NULL, NULL, NULL, NULL, NULL, NULL, NULL),
        (4, 127, 255, 32767, 9223372036854775807, 9223372036854775808, 3.4e38, 1.7976931348623157e308, 99999.99, 9999999.999, 999999, 2155, b'111111111111',
         '9999-12-31', '838:59:59', '9999-12-31 23:59:59.999', '2038-01-19 03:14:07', REPEAT('s', 251), REPEAT('é', 40000), 'x', 'a', 'null', 'abc')");
    return $db;
}
function show(mixed $value): string
{
    ob_start();
    var_dump($value);
    $text = preg_replace('/#\d+/', '#', ob_get_clean());
    return strlen($text) > 6000 ? strlen($text) . ' ' . md5($text) . "\n" : $text;
}
class Row { public $id; public $s = 'own'; private $tiny; public $more; function __construct(...$given) { echo 'made with ', $this->s, ' ', count($given), "\n"; } }
$ways = [
    'assoc' => fn ($r) => $r->fetch_assoc(),
    'row' => fn ($r) => $r->fetch_row(),
    'both' => fn ($r) => $r->fetch_array(),
    'proc' => fn ($r) => mysqli_fetch_assoc($r),
    'object' => fn ($r) => $r->fetch_object(),
    'proc object' => fn ($r) => mysqli_fetch_object($r),
    'class' => fn ($r) => $r->fetch_object(Row::class, [1, 2]),
    'first' => fn ($r) => $r->fetch_column(),
    'last' => fn ($r) => $r->fetch_column(22),
    'middle' => fn ($r) => $r->fetch_column(7),
];
foreach ([false, true] as $native) {
    $db = connect($native);
    $sources = [
        'stored' => fn () => $db->query('SELECT * FROM stored_rows ORDER BY id'),
        'used' => fn () => $db->query('SELECT * FROM stored_rows ORDER BY id', MYSQLI_USE_RESULT),
        'prepared' => fn () => $db->execute_query('SELECT * FROM stored_rows WHERE id > ? ORDER BY id', [0]),
        'real' => function () use ($db) { $db->real_query('SELECT * FROM stored_rows ORDER BY id'); return $db->store_result(); },
        'multi' => function () use ($db) { $db->multi_query('SELECT * FROM stored_rows ORDER BY id'); return $db->store_result(); },
    ];
    foreach ($sources as $source => $query) {
        foreach ($ways as $way => $fetch) {
            echo "== $source $way ", $native ? 'native' : 'text', "\n";
            $r = $query();
            echo json_encode($r->lengths), "\n";
            for ($i = 0; $i < 6; $i++) {
                echo show($fetch($r)), json_encode($r->lengths), ' ', $r->num_rows, "\n";
            }
            $r->free();
        }
        echo "== $source all\n";
        foreach ([MYSQLI_NUM, MYSQLI_ASSOC, MYSQLI_BOTH] as $mode) {
            $r = $query();
            $first = $r->fetch_row();
            $all = $r->fetch_all($mode);
            echo show($all), json_encode($r->lengths), ' ', $r->num_rows, ' ', show($r->fetch_all($mode)), show($r->fetch_row());
            $r->free();
        }
        echo "== $source each\n";
        $r = $query();
        foreach ($r as $k => $row) {
            echo $k, ' ', $row['id'], ' ', json_encode($r->lengths), "\n";
            if ($k === 1) {
                break;
            }
        }
        foreach ($r as $k => $row) {
            echo $k, ' ', $row['id'], "\n";
        }
        foreach ($r as $k => $row) {
            echo $k, ' ', $row['id'], "\n";
        }
        echo json_encode($r->fetch_row()), "\n";
        $r->free();
    }
    echo "== seek\n";
    $r = $db->query('SELECT id, s, d FROM stored_rows ORDER BY id');
    foreach ([3, 0, 0, 4, 2, 1] as $to) {
        echo json_encode([$r->data_seek($to), $r->lengths, $r->fetch_row(), $r->lengths, $r->fetch_column(2)]), "\n";
    }
    try { $r->data_seek(-1); } catch (ValueError $e) { echo $e->getMessage(), "\n"; }
    echo "== a row is its own\n";
    $r->data_seek(0);
    $a = $r->fetch_assoc();
    $a['s'] .= ' changed';
    $r->data_seek(0);
    $b = $r->fetch_assoc();
    $r->data_seek(0);
    $c = $r->fetch_object();
    $c->s .= ' too';
    $r->data_seek(0);
    echo json_encode([$a, $b, $c, $r->fetch_assoc()]), "\n";
    $r->free();
    echo json_encode([$a, $b, $c]), "\n";
    try { $r->fetch_assoc(); } catch (Error $e) { echo $e->getMessage(), "\n"; }
    echo "== two results and a query between\n";
    $one = $db->query('SELECT id FROM stored_rows ORDER BY id');
    while ($x = $one->fetch_row()) {
        $two = $db->query("SELECT s, id FROM stored_rows WHERE id >= $x[0] ORDER BY id DESC");
        echo $x[0], ':';
        foreach ($two as $y) {
            echo ' ', $y['id'], '/', strlen((string) $y['s']);
        }
        echo "\n";
    }
    echo "== names twice, numbers and nothing\n";
    $r = $db->query("SELECT 1 AS a, 'x' AS `0`, 'two' AS a, '' AS `7`");
    echo json_encode([$r->fetch_assoc(), $r->data_seek(0), $r->fetch_array(), $r->data_seek(0), $r->fetch_object(), $r->lengths]), "\n";
    $r = $db->query('SELECT * FROM stored_rows WHERE id < 0');
    echo json_encode([$r->num_rows, $r->fetch_all(), $r->fetch_assoc(), $r->fetch_column(3), $r->lengths, $r->data_seek(0)]), "\n";
    echo "== bind_result\n";
    $s = $db->prepare('SELECT id, un, big, ubig, f, d, y, b, tm, at, s, t FROM stored_rows ORDER BY id');
    $s->execute();
    $s->bind_result($id, $un, $big, $ubig, $f, $d, $y, $b, $tm, $at, $text, $t);
    while (($ok = $s->fetch()) === true) {
        echo show([$id, $un, $big, $ubig, $f, $d, $y, $b, $tm, $at, $text, strlen((string) $t)]);
    }
    var_dump($ok, $s->num_rows);
    $s->execute();
    $s->store_result();
    $s->data_seek(3);
    var_dump($s->fetch(), $id, $s->num_rows, $s->fetch(), $id);
    $s->close();
    echo "== warnings\n";
    $db->query("SELECT CAST('x' AS SIGNED), CAST('yy' AS SIGNED)");
    $w = $db->get_warnings();
    do {
        echo $w->errno, ' ', $w->message, "\n";
    } while ($w->next());
    $db->close();
}
