<?php
// Every call site runs more than once, so the later rounds go through what the
// first one remembered: results of each kind, and arguments of each kind.
mysqli_report(MYSQLI_REPORT_ERROR | MYSQLI_REPORT_STRICT);
$db = new mysqli('127.0.0.1', 'phera', 'phera', 'mysqli_ext', 33069);
class Loud { function __construct(public string $n) {} function __destruct() { echo "gone {$this->n}\n"; } }
class Mine extends mysqli_result {
    function fetch_assoc(): array|null|false { $x = parent::fetch_assoc(); return $x ? ['mine' => $x['a']] : $x; }
    function data_seek(int $offset): bool { echo 'seek ', $offset, "\n"; return parent::data_seek($offset); }
}
function attempt(string $what, callable $f): void
{
    try {
        echo $what, ': ', json_encode($f()), "\n";
    } catch (Throwable $e) {
        $frames = [];
        foreach ($e->getTrace() as $frame) {
            $frames[] = ($frame['class'] ?? '') . ($frame['type'] ?? '') . preg_replace('/\{closure.*/', '{closure}', $frame['function'])
                . '(' . implode(',', array_map(fn ($x) => is_object($x) ? get_class($x) : 'value', $frame['args'] ?? [])) . ')';
        }
        echo $what, ': ', get_class($e), ': ', preg_replace('/, called in .*/', '', $e->getMessage()), ' @', $e->getLine(), ' ', implode(' < ', array_slice($frames, 0, 2)), "\n";
    }
}
set_error_handler(function ($no, $text) { echo "[$text]\n"; return true; });
$sql = "SELECT 1 AS a, 'one' AS b UNION ALL SELECT 2, NULL UNION ALL SELECT 3, 'three'";
$closed = $db->query($sql);
$closed->free();
$make = [
    'stored' => fn () => $db->query($sql),
    'used' => fn () => $db->query($sql, MYSQLI_USE_RESULT),
    'read' => function () use ($db, $sql) { $r = $db->query($sql, MYSQLI_USE_RESULT); $r->fetch_all(); return $r; },
    'mine' => function () use ($db, $sql) { $db->real_query($sql); return new Mine($db); },
    'empty' => fn () => $db->query('SELECT 1 AS a, 2 AS b FROM DUAL WHERE 0'),
    'prepared' => fn () => $db->execute_query('SELECT ? AS a, ? AS b UNION ALL SELECT 2, 3', [1.5, 'x']),
    'closed' => fn () => $closed,
    'other' => fn () => new ArrayObject(['a' => 1]),
    'none' => fn () => false,
];
$numbers = [0, 1, 2, 3, 9, -1, PHP_INT_MAX, PHP_INT_MIN, '1', 1.0, 1.5, true, null, 'x', [], new Loud('argument')];
foreach ($make as $kind => $new) {
    echo "== $kind\n";
    // Reads to the end and past it, with what is assigned before it goes.
    foreach (['assoc', 'row', 'both', 'column', 'object'] as $way) {
        attempt("method $way", function () use ($new, $way) {
            $r = $new();
            $seen = [];
            $x = new Loud('first');
            for ($i = 0; $i < 5; $i++) {
                $x = match ($way) {
                    'assoc' => $r->fetch_assoc(), 'row' => $r->fetch_row(), 'both' => $r->fetch_array(),
                    'column' => $r->fetch_column(), 'object' => $r->fetch_object(),
                };
                $seen[] = $x;
                $seen[] = [$r->lengths, $r->current_field, $r->num_rows];
            }
            return $seen;
        });
        attempt("function $way", function () use ($new, $way) {
            $r = $new();
            $seen = [];
            $x = new Loud('first');
            for ($i = 0; $i < 5; $i++) {
                $x = match ($way) {
                    'assoc' => mysqli_fetch_assoc($r), 'row' => mysqli_fetch_row($r), 'both' => mysqli_fetch_array($r),
                    'column' => mysqli_fetch_column($r), 'object' => mysqli_fetch_object($r),
                };
                $seen[] = $x;
                $seen[] = [mysqli_fetch_lengths($r), mysqli_field_tell($r), mysqli_num_rows($r), mysqli_num_fields($r)];
            }
            return $seen;
        });
    }
    foreach (['data_seek', 'field_seek', 'fetch_array', 'fetch_column', 'fetch_field_direct'] as $name) {
        $r = $new();
        foreach ($numbers as $number) {
            $called = is_object($number) ? 'an object' : var_export($number, true);
            attempt("$name $called", fn () => match ($name) {
                'data_seek' => [$r->data_seek($number), $r->fetch_row()],
                'field_seek' => [$r->field_seek($number), $r->current_field],
                'fetch_array' => $r->fetch_array($number),
                'fetch_column' => $r->fetch_column($number),
                'fetch_field_direct' => $r->fetch_field_direct($number)->name,
            });
            attempt("mysqli_$name $called", fn () => match ($name) {
                'data_seek' => [mysqli_data_seek($r, $number), mysqli_fetch_row($r)],
                'field_seek' => [mysqli_field_seek($r, $number), mysqli_field_tell($r)],
                'fetch_array' => mysqli_fetch_array($r, $number),
                'fetch_column' => mysqli_fetch_column($r, $number),
                'fetch_field_direct' => mysqli_fetch_field_direct($r, $number)->name,
            });
        }
        if ($r instanceof mysqli_result && $r !== $closed) {
            $r->free();
        }
    }
}
echo "== ways to pass an argument\n";
$r = $db->query($sql);
$two = 2;
$also = &$two;
for ($i = 0; $i < 3; $i++) {
    attempt('reference', fn () => [$r->data_seek($also), $r->fetch_array($two), mysqli_data_seek($r, $also), mysqli_fetch_array($r, $also)]);
    attempt('undefined', fn () => [$r->data_seek($nothing), $r->fetch_column($nothing), mysqli_data_seek($r, $nothing)]);
    attempt('too many', fn () => $r->fetch_assoc(1));
    attempt('too many for the function', fn () => mysqli_fetch_assoc($r, 1));
    attempt('too few', fn () => $r->data_seek());
    attempt('too few for the function', fn () => mysqli_data_seek($r));
    attempt('named', fn () => [$r->data_seek(offset: 1), $r->fetch_array(mode: MYSQLI_NUM), mysqli_data_seek(offset: 0, result: $r), mysqli_fetch_assoc(result: $r)]);
    attempt('spread', fn () => [$r->data_seek(...[2]), mysqli_fetch_array(...[$r, 1]), call_user_func([$r, 'fetch_row']), call_user_func('mysqli_num_rows', $r)]);
    attempt('class', function () use ($r) { $r->data_seek(0); $x = $r->fetch_object('ArrayObject'); return get_class($x); });
    attempt('own', function () use ($r) { $r->data_seek(0); $a = $r->fetch_object(); $a->more = 1; $a->b .= '!'; $r->data_seek(0); return [$a, $r->fetch_object(), (array) $a]; });
}
foreach ([[2, 'x'], [new Loud('row'), 1]] as [$x, $y]) {
    $r->data_seek(0);
    while ($x = $r->fetch_assoc()) {
        echo $x['a'], ' ';
    }
    echo "\n";
}
echo "end\n";
