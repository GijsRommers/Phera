<?php
// A native loop takes over an object that only its variables hold. Here a
// property of it has no value, and the class may have something to say about
// that. Each way to use the property is in a loop of its own for each class.
// `crates/cli/tests/jit.rs` compares the output with PHP.
class Point { public $v; function __construct($v) { $this->v = $v; } function get() { return $this->v; } }

trait Counts { use Uses; public $x = 1; public $n = 0; function inc() { $this->n += 2; return 1; } }
trait Uses {
    function own_write($i) { $this->x = $i; return 1; }
    function own_read() { return $this->x; }
    function own_isset() { return isset($this->x) ? 1 : 2; }
    function own_known() { $known = isset($this->x); return $known; }
    function own_default() { return $this->x ?? 5; }
    function own_empty() { return empty($this->x) ? 1 : 2; }
    function own_first() { $this->x ??= 3; return 1; }
}
trait Gets { function __get($k) { $this->n += 1000; return 7; } }
trait Sets { function __set($k, $v) { $this->n += 3000; } }
trait Issets { function __isset($k) { $this->n += 5000; return true; } }
trait Unsets { function __unset($k) { $this->n += 7000; } }
class Plain { use Counts; }
class Typed { use Uses; public int $x = 1; public int $n = 0; function inc() { $this->n += 2; return 1; } }
class Nullable { use Uses; public ?int $x = 1; public int|float $n = 0; function inc() { $this->n += 2; return 1; } }
class Magic { use Counts, Gets, Sets, Issets, Unsets; }
class Heir extends Magic {}
class OnlyGet { use Counts, Gets; }
class OnlySet { use Counts, Sets; }
class OnlyIsset { use Counts, Issets; }
class Hooked { use Counts; public $h { get => $this->n + 1; set { $this->n += $value; } } }
class HookedX { use Uses; public $n = 0; public $x = 1 { get { $this->n += 10; return $this->x; } set { $this->n += 20; $this->x = $value; } } function inc() { $this->n += 2; return 1; } }
class HookedHeir extends HookedX {}
class Named { use Counts; function __toString() { return 'named'; } }
class Ends { use Counts; function __destruct() { echo "~{$this->n} "; } }
class Items extends ArrayObject { use Counts; }
class Moment extends DateTime { use Counts; }
class Failure extends Exception { use Counts; }
#[AllowDynamicProperties] class Open { use Counts; }

$classes = ['Plain', 'Typed', 'Nullable', 'Magic', 'Heir', 'OnlyGet', 'OnlySet', 'OnlyIsset', 'Hooked', 'HookedX', 'HookedHeir', 'Named', 'Ends', 'Items', 'Moment', 'Failure', 'Open'];
$uses = [
    'writes' => '$o->x = $i;',
    'reads' => '$s += $o->x;',
    'asks' => '$s += isset($o->x) ? 1 : 2;',
    'falls_back' => '$s += $o->x ?? 5;',
    'empties' => '$s += empty($o->x) ? 1 : 2;',
    'adds' => '$o->x += 2;',
    'counts' => '$o->x++;',
    'nothing' => '$s++;',
    'firsts' => '$o->x ??= 3;',
    'knows' => '$b = isset($o->x); $s += $b ? 1 : 2;',
    'own_write' => '$s += $o->own_write($i);',
    'own_read' => '$s += $o->own_read();',
    'own_isset' => '$s += $o->own_isset();',
    'own_known' => '$s += $o->own_known();',
    'own_default' => '$s += $o->own_default();',
    'own_empty' => '$s += $o->own_empty();',
    'own_first' => '$s += $o->own_first();',
];

function with(string $class) { $o = new $class; if (!$o instanceof HookedX) unset($o->x); return $o; }
function told($o) { $values = (array) $o; unset($values["\0Exception\0trace"], $values["\0Exception\0string"], $values["\0*\0file"], $values["\0*\0line"], $values['date']); return json_encode($values); }

foreach ($uses as $use => $code) {
    foreach ($classes as $class) {
        eval("function {$use}_{$class}(int \$n, int \$at) {
            \$o = with('$class'); \$q = null; \$s = 0;
            try { for (\$i = 0; \$i < \$n; \$i++) { \$p = new Point(\$i); \$s += \$p->get() + \$o->inc(); \$q = \$o; \$o = \$q; if (\$i >= \$at) { $code } } }
            catch (Error \$e) { echo \$e->getMessage(), ' ', \$i, ' '; unset(\$e); }
            return [\$s, \$o->n, \$o === \$q, told(\$o), \$o];
        }");
    }
}

set_error_handler(function (int $no, string $message) { static $told = []; $told[$message] ??= 0; if ($told[$message]++ < 3) echo "[$message]"; return true; });
foreach ($uses as $use => $code) {
    foreach ($classes as $class) {
        $name = "{$use}_{$class}";
        echo $name, ' ';
        $r = $name(300, 280); $r = $name(300, 280); $r = $name(300, 280); $r = $name(400, 200);
        $o = array_pop($r);
        echo json_encode($r), ' ', spl_object_id($o), ' ', isset($o->x) ? 'set' : 'not set', "\n";
        unset($o, $r);
    }
}

// The same loop gets an object of another class each time.
function mixed_up($o, int $n, int $at) {
    $q = null; $s = 0; $r = $o; $o = with(get_class($r)); unset($r);
    for ($i = 0; $i < $n; $i++) { $p = new Point($i); $s += $p->get() + $o->inc(); $q = $o; $o = $q; if ($i >= $at) { $o->x = $i; } }
    return [$s, $o->n, told($o)];
}
foreach ([1, 2, 3] as $pass) foreach ($classes as $class) { $r = mixed_up(new $class, 300, 250); $r = mixed_up(new $class, 301, 251); $r = mixed_up(new $class, 302, 252); echo $class, ' ', json_encode($r), "\n"; }
