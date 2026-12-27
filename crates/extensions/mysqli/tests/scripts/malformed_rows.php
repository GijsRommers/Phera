<?php
// A server sends rows whose cells do not fit in them. The port of that server is
// the argument, see `scripts.rs`.
$port = (int) $argv[1];
mysqli_report(MYSQLI_REPORT_OFF);
$ways = [
 'assoc' => function ($r) { for ($i = 0; $i < 5; $i++) { $x = $r->fetch_assoc(); echo json_encode($x), ' ', $x === false ? '' : json_encode($r->lengths), "\n"; } },
 'row' => function ($r) { for ($i = 0; $i < 5; $i++) echo json_encode($r->fetch_row()), "\n"; },
 'both' => function ($r) { for ($i = 0; $i < 5; $i++) echo json_encode($r->fetch_array()), "\n"; },
 'object' => function ($r) { for ($i = 0; $i < 5; $i++) echo json_encode($r->fetch_object()), "\n"; },
 'column0' => function ($r) { for ($i = 0; $i < 5; $i++) echo json_encode($r->fetch_column(0)), "\n"; },
 'column1' => function ($r) { for ($i = 0; $i < 5; $i++) echo json_encode($r->fetch_column(1)), "\n"; },
 'all' => function ($r) { echo json_encode($r->fetch_all(MYSQLI_ASSOC)), "\n"; },
 'each' => function ($r) { foreach ($r as $k => $x) echo $k, json_encode($x), "\n"; foreach ($r as $k => $x) echo $k, json_encode($x), "\n"; },
 'seek' => function ($r) { var_dump($r->data_seek(2)); echo json_encode($r->fetch_assoc()), "\n"; var_dump($r->data_seek(1)); echo json_encode($r->fetch_assoc()), json_encode($r->fetch_assoc()), "\n"; },
 'proc' => function ($r) { while ($x = mysqli_fetch_assoc($r)) echo json_encode($x), "\n"; },
];
foreach (['good', 'long', 'first', 'few', 'more', 'number', 'null'] as $name) foreach ($ways as $way => $f) foreach ([MYSQLI_STORE_RESULT, MYSQLI_USE_RESULT] as $mode) {
    if ($way === 'seek' && $mode) continue;
    foreach ([false, true] as $native) {
        if ($native && !in_array($way, ['assoc', 'each'])) continue;
        echo "== $name $way ", $mode ? 'use' : 'store', $native ? ' native' : '', "\n";
        try {
            $db = mysqli_init(); $db->options(MYSQLI_OPT_INT_AND_FLOAT_NATIVE, $native); $db->real_connect('127.0.0.1', 'u', 'p', '', $port);
            $r = $db->query("rows $name", $mode);
            if (!$r) { echo 'no result ', $db->errno, ' ', $db->error, "\n"; continue; }
            echo $r->num_rows, "\n"; $f($r); echo $r->num_rows, ' ', $db->errno, ' ', $db->error, "\n";
            $r->free(); var_dump($db->query('nothing')); echo $db->errno, ' ', $db->error, "\n";
        } catch (Throwable $e) { echo get_class($e), ' ', $e->getMessage(), "\n"; }
    }
}

// The warning names the function that has the loop.
$db = mysqli_connect('127.0.0.1', 'u', 'p', '', $port);
foreach ($db->query('rows long') as $x) echo json_encode($x), "\n";
class A { function m($db) { foreach ($db->query('rows long') as $x); } static function s($db) { foreach ($db->query('rows long', 1) as $x); } }
function f($db) { foreach ($db->query('rows long') as $x); yield 1; }
(new A)->m($db); A::s($db); foreach (f($db) as $_);
class R { public $a; public $b; function __destruct() { echo "gone\n"; } }
$r = $db->query('rows long'); echo json_encode($r->fetch_object('R')), "\n"; var_dump($r->fetch_object('R'));
set_error_handler(function ($n, $m) use (&$r) { echo $m, ' ', $r->num_rows, "\n"; var_dump($r->data_seek(2)); $r->free(); return true; });
var_dump($r->fetch_assoc());
try { var_dump($r->fetch_assoc()); } catch (Error $e) { echo $e->getMessage(), "\n"; }
