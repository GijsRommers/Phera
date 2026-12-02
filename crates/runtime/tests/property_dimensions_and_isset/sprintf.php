<?php
// `sprintf()` and `vsprintf()`: literal formats that compile into
// concatenation, and every specifier of the native formatter.
// Every case runs at counts 1, 3 and 300 so that it is seen cold and hot.
error_reporting(E_ALL);
ini_set('display_errors', '1');

function t(string $name, callable $f): void
{
    foreach ([1, 3, 300] as $n) {
        ob_start();
        try {
            $r = $f($n);
        } catch (\Throwable $e) {
            $r = get_class($e) . ':' . $e->getMessage() . '@' . $e->getLine();
        }
        $o = str_replace(__DIR__, '%DIR%', ob_get_clean());
        echo "$name n=$n r=", json_encode($r), " out=", $n <= 3 ? "\n" . $o : md5($o) . ' ' . strlen($o), "\n";
    }
}

class Name { public function __toString(): string { echo "toString\n"; return 'name'; } }

t('literal formats', function ($n) {
    $a = 'App\\Models\\User'; $b = 'getNameAttribute'; $c = 42; $r = [];
    for ($i = 0; $i < $n; $i++) {
        $r = [sprintf('%s:%s:%s', $a, $b, $c), sprintf('%d items', $i), sprintf('%s', $a), sprintf('%%%s%%', $b),
            sprintf('pre %s mid %d post', $a, '12abc'), sprintf('%s%s', $c, $c), sprintf('%d', 3.9), sprintf('%s', 1.5),
            sprintf('%s|%s|%s|%s', null, true, false, -0.0), sprintf(''), sprintf('no placeholders'), sprintf('%s', new Name),
            sprintf('%d', '-7'), sprintf('%s-%s', $i, $i), hash('xxh128', sprintf('%s:%s:%s', $a, $b, $i))];
    }
    return $r;
});
t('literal format of an array', function ($n) {
    $r = null;
    for ($i = 0; $i < $n; $i++) { $r = sprintf('%s:%s', 'x', [1]); }
    return $r;
});
t('literal format arguments change a local', function ($n) {
    $r = null;
    for ($i = 0; $i < $n; $i++) { $a = 'one'; $r = sprintf('%s,%s', $a, $a = 'two'); }
    return $r;
});
t('interpolation', function ($n) {
    $a = 'x'; $b = 7; $r = null;
    for ($i = 0; $i < $n; $i++) { $s = "$a:$b:{$i}"; $t = "$a$a"; $u = "{$a}"; $r = [$s, $t, $u, "pre $a" . " post"]; }
    return $r;
});
t('integers', function ($n) {
    $r = [];
    for ($i = 0; $i < $n; $i++) {
        $r = [sprintf('%05d|%-5d|%+d|%+d|%x|%X|%o|%b|%u|%c', 42, 42, 42, -42, 255, 255, 8, 5, -1, 65),
            sprintf('%02d:%02d:%02d', $i % 24, $i % 60, 7), sprintf('%x-%X-%u', -$i, $i, $i), sprintf('%\'*10s|%-10s|%10.3s', 'pad', 'left', 'truncate'),
            sprintf('%-05d|%05s|%5.1d|%.3x', -3, 'ab', 7, 255), sprintf('%d', PHP_INT_MIN), sprintf('%u', PHP_INT_MIN), sprintf('%b', -1),
            sprintf('%s %s', PHP_INT_MAX, -17), sprintf('%5s|%-5s|%05s', 12, -3, -3)];
    }
    return $r;
});
t('floats', function ($n) {
    $r = [];
    for ($i = 0; $i < $n; $i++) {
        $r = [sprintf('%.2f', $i / 7), sprintf('%5.1f%%', 99.95), sprintf('%f|%F|%e|%E|%g|%G', 1234.5678, -0.5, 1234.5678, 0.000012345, 0.00001234, 1e20),
            sprintf('%.0f|%.1f|%.2f|%.3f', 0.5, 0.25, 1.005, 2.675), sprintf('%010.4f|%-10.2f|%+.1f|%+.1f', -3.14159, 2.5, 0.0, -0.0),
            sprintf('%.15g|%.17g|%g|%g|%g', 0.1, 0.1, 100000, 1000000, 1e-5), sprintf('%.3e|%.0e|%e', 0.0, 12345.678, -1e-300),
            sprintf('%f|%e|%g', INF, -INF, NAN), sprintf('%.2f', 1e15 + 0.3), sprintf('%.60f', 1 / 3), sprintf('%.50e', 0.1),
            sprintf('%5.2f|%-8.3e|%08.2f', 3.14159, 31415.9, -2.5), sprintf('%.1f', 1e300) === number_format(1e300, 1, '.', ''),
            sprintf('%h|%H|%.3h', 1e20, 1e-20, 123456), sprintf('%s', 0.1 + 0.2), sprintf('%d', 1e30)];
    }
    return $r;
});
t('positional, star and vsprintf', function ($n) {
    $r = [];
    for ($i = 0; $i < $n; $i++) {
        $r = [sprintf('%2$s %1$s %2$s', 'world', 'hello'), sprintf('%1$05.1f|%1$s', 3.14159), sprintf('%*d|%-*d|%.*f', 5, 42, 4, 7, 2, 3.14159),
            vsprintf('%s-%s', ['b' => 1, 'a' => 2]), vsprintf('%2$s/%1$d', [5, 'x']), vsprintf('%05.2f%%', [12.345]), vsprintf('', []),
            sprintf('%1$s %s %s', 'a', 'b'), sprintf('%3$s', 1, 2, 3)];
    }
    return $r;
});
foreach ([
    'too few' => fn() => sprintf('%s %s', 'a'),
    'too few positional' => fn() => sprintf('%3$s', 'a'),
    'vsprintf too few' => fn() => vsprintf('%s %s %s', [1]),
    'unknown specifier' => fn() => sprintf('%y', 1),
    'missing specifier' => fn() => sprintf('abc %', 1),
    'zero position' => fn() => sprintf('%0$s', 1),
    'star not int' => fn() => sprintf('%*d', 'x', 1),
    'star too large' => fn() => sprintf('%.*f', -2, 1.0),
    'precision -1' => fn() => sprintf('%.-1f', 1.0),
    'width too big' => fn() => sprintf('%9999999999d', 1),
    'precision notice' => fn() => sprintf('%.60e', 1.5),
    'array argument' => fn() => sprintf('%d|%s', [1], [2]),
] as $name => $case) {
    t($name, function ($n) use ($case) { $r = null; for ($i = 0; $i < $n; $i++) { $r = $case(); } return $r; });
}
