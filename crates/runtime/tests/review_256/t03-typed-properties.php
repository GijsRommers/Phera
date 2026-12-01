<?php
require __DIR__ . '/driver.php';

class T {
    public int $i = 0; public float $f = 0.0; public ?int $n = null; public string $s = '';
    public readonly int $r; public int $u; public $any = 0; public bool $b = false; public int|string $is = 0;
    function __construct() { $this->r = 7; }
    function bump() { $this->i++; return $this->i; }
    function addf($x) { $this->f += $x; return $this->f; }
}
function dump(T $o): string { return json_encode([$o->i, $o->f, $o->n, $o->s, $o->any, $o->b, $o->is]) . ' ' . gettype($o->f) . ' ' . gettype($o->any) . ' ' . gettype($o->is); }

t('int-from-float', function (int $n) { $o = new T; for ($i = 0; $i < $n; $i++) { $o->i = $i * 2.0; } return dump($o); });
t('int-from-fraction', function (int $n) { $o = new T; for ($i = 0; $i < $n; $i++) { $o->i = $i + 0.5; } return dump($o); });
t('float-plus-int', function (int $n) { $o = new T; for ($i = 0; $i < $n; $i++) { $o->f += $i; $o->f = $i; } return dump($o); });
t('float-method', function (int $n) { $o = new T; $s = 0; for ($i = 0; $i < $n; $i++) { $s = $o->addf($i); } return gettype($s) . dump($o); });
t('int-overflow-typed', function (int $n) { $o = new T; $o->i = PHP_INT_MAX - 2; for ($i = 0; $i < $n; $i++) { $o->i++; } return dump($o); });
t('int-overflow-typed-method', function (int $n) { $o = new T; $o->i = PHP_INT_MAX - 2; for ($i = 0; $i < $n; $i++) { $o->bump(); } return dump($o); });
t('int-overflow-add-typed', function (int $n) { $o = new T; $o->i = PHP_INT_MAX - 2; for ($i = 0; $i < $n; $i++) { $o->i += 1; } return dump($o); });
t('int-overflow-untyped', function (int $n) { $o = new T; $o->any = PHP_INT_MAX - 2; for ($i = 0; $i < $n; $i++) { $o->any++; } return dump($o); });
t('int-underflow-untyped', function (int $n) { $o = new T; $o->any = PHP_INT_MIN + 2; for ($i = 0; $i < $n; $i++) { $o->any--; $o->any -= 1; } return dump($o); });
t('readonly-write', function (int $n) { $o = new T; for ($i = 0; $i < $n; $i++) { if ($i == 2) { $o->r = 1; } } return $o->r; });
t('readonly-increment', function (int $n) { $o = new T; for ($i = 0; $i < $n; $i++) { if ($i == 2) { $o->r++; } } return $o->r; });
t('uninitialized-read', function (int $n) { $o = new T; $s = 0; for ($i = 0; $i < $n; $i++) { if ($i == 2) { $s += $o->u; } } return $s; });
t('uninitialized-increment', function (int $n) { $o = new T; for ($i = 0; $i < $n; $i++) { if ($i == 2) { $o->u++; } } return 1; });
t('string-coercion', function (int $n) { $o = new T; for ($i = 0; $i < $n; $i++) { $o->s = $i; $o->s .= $i; } return dump($o); });
t('bool-coercion', function (int $n) { $o = new T; for ($i = 0; $i < $n; $i++) { $o->b = $i; } return dump($o); });
t('nullable', function (int $n) { $o = new T; for ($i = 0; $i < $n; $i++) { $o->n = $i % 2 ? null : $i; $o->n += 1; } return dump($o); });
t('union', function (int $n) { $o = new T; for ($i = 0; $i < $n; $i++) { $o->is = $i; $o->is .= 'x'; $o->is = $i + 0.0; } return dump($o); });
t('int-from-string', function (int $n) { $o = new T; for ($i = 0; $i < $n; $i++) { $o->i = "$i"; $o->i += '2'; } return dump($o); });
t('int-from-bad-string', function (int $n) { $o = new T; for ($i = 0; $i < $n; $i++) { if ($i == 2) { $o->i = 'abc'; } } return dump($o); });
t('int-from-null', function (int $n) { $o = new T; for ($i = 0; $i < $n; $i++) { if ($i == 2) { $o->i = null; } } return dump($o); });
t('int-from-array', function (int $n) { $o = new T; for ($i = 0; $i < $n; $i++) { if ($i == 2) { $o->i = [1]; } } return dump($o); });
t('untyped-mixed', function (int $n) {
    $o = new T; $log = [];
    foreach ([null, '9', 'a', 'Az', 'zz', 1.5, true, '1e2', ' 5', '5 apples'] as $start) {
        $o->any = $start;
        try { for ($i = 0; $i < $n; $i++) { $o->any++; } } catch (\Throwable $e) { $log[] = get_class($e); }
        $log[] = var_export($o->any, true);
        $o->any = $start;
        try { for ($i = 0; $i < $n; $i++) { $o->any += 1; } } catch (\Throwable $e) { $log[] = get_class($e) . $e->getMessage(); }
        $log[] = var_export($o->any, true);
    }
    return md5(implode('|', $log)) . ' ' . implode('|', array_slice($log, 0, 8));
}, [1, 3, 40]);
t('unset-typed-then-read', function (int $n) { $o = new T; $s = 0; for ($i = 0; $i < $n; $i++) { if ($i == 2) { unset($o->i); } $s += $o->i; } return $s; });
echo "done\n";
