--TEST--
An error handler that replaces the variables on the way to the assigned place
--FILE--
<?php
// The error handler gives the variables on the way to the assigned place
// other values: the place that was found before still gets the converted one.
class Box { public int $n = 1; public ?Box $in = null; public static int $s = 1; public array $list = []; public ?string $text = 't'; public int|string $either = 0; public $any = 'any'; }
class Dying extends Box { function __destruct() { echo "[destroyed with n=$this->n]"; } }
function on(?callable $change) { set_error_handler($change === null ? null : function ($level, $message) use ($change) { echo '<', $message, '>'; $change(); return true; }); }
function show(string $what, ...$values) { echo $what, ': '; foreach ($values as $value) { echo json_encode($value), ' '; } echo "\n"; }

$b = $old = new Box; on(function () use (&$b) { $b = new Box; });
show('property', $b->n = 2.5, $old->n, $b->n);
$b = $old = new Box;
show('add', $b->n += 1.5, $old->n, $b->n);
$b = $old = new Box; $old->n = 4;
show('divide', $b->n /= 3, $old->n, $b->n);
$b = $old = new Box;
show('null instead', $b->n = 2.5, $old->n);
on(function () use (&$b) { $b = null; });
$b = $old = new Box;
show('gone', $b->n = 2.5, $old->n, $b);
on(function () use (&$b) { $b = [1]; });
$b = $old = new Box;
show('array instead', $b->n = 3.5, $old->n, $b);

on(function () use (&$b) { $b->in = new Box; });
$b = new Box; $b->in = $old = new Box;
show('nested', $b->in->n = 2.5, $old->n, $b->in->n);
$b = new Box; $b->in = $old = new Box;
show('nested add', $b->in->n += 2.5, $old->n, $b->in->n);

on(function () use (&$a) { $a = [99]; });
$b = new Box; $a = [&$b->n];
show('element', $a[0] = 2.5, $b->n, $a[0]);
$b = new Box; $a = [&$b->n];
show('element add', $a[0] += 2.5, $b->n, $a[0]);
$b = new Box; $a = ['x' => ['y' => &$b->n]];
show('deep element', $a['x']['y'] = 2.5, $b->n, $a);
$b = new Box; $a = [$b];
show('property of element', $a[0]->n = 2.5, $b->n, $a);
$key = 0; on(function () use (&$key) { $key = 1; });
$b = new Box; $c = new Box; $a = [&$b->n, &$c->n];
show('key', $a[$key] = 2.5, $b->n, $c->n, $key);
$name = 'n'; on(function () use (&$name) { $name = 'any'; });
$b = new Box;
show('name', $b->$name = 2.5, $b->n, $b->any);

on(function () use (&$a) { unset($a[0]); });
$b = new Box; $a = [&$b->n];
show('element unset', $a[0] = 2.5, $b->n, $a);
on(function () use (&$b) { unset($b->n); });
$b = new Box;
show('property unset', $b->n = 2.5, $b->n ?? 'unset');
on(function () use (&$b) { $b->n = 7; });
$b = new Box;
show('property written', $b->n = 2.5, $b->n);
$b = new Box;
show('property written, add', $b->n += 2.5, $b->n);
$other = 5; on(function () use (&$b, &$other) { $b->n = &$other; });
$b = new Box;
show('property bound', $b->n = 2.5, $b->n, $other);

function local(Box $b, Box $c) {
    $r = &$b->n;
    set_error_handler(function () use (&$r, $c) { return true; });
    show('local', $r = 2.5, $b->n);
    show('local add', $r += 2.5, $b->n);
    show('local text', $r = '6.0', $b->n);
}
local(new Box, new Box);
function rebound() {
    global $bound, $boxes; $boxes = [new Box, new Box]; $bound = &$boxes[0]->n;
    on(function () { $GLOBALS['boxes'][] = 1; $GLOBALS['bound'] = 50; });
    show('global', $bound = 2.5, $boxes[0]->n);
}
rebound();

on(function () { Box::$s = 40; });
show('static', Box::$s = 2.5, Box::$s);
show('static add', Box::$s += 2.5, Box::$s);
$s = &Box::$s;
show('static by reference', $s = 6.5, Box::$s);

class Magic { private int $n = 1; public $log = []; function __set($name, $value) { $this->log[] = $value; $this->n = $value; } function __get($name) { return $this->n; } }
$b = $old = new Magic; on(function () use (&$b) { $b = new Magic; });
show('through __set', $b->n = 2.5, $old->n, $b->n);
class WithThis { public int $n = 1; public ?Box $in; function set() { $this->in = $was = new Box; $this->in->n = 2.5; return $was->n; } }
$b = new WithThis; on(function () use (&$b) { $b->in = null; $b = null; });
show('$this', $b->set());

// A handler that throws leaves the place as it was.
on(function () use (&$b) { $b = new Box; throw new Exception('no'); });
$b = $old = new Box; try { $b->n = 2.5; } catch (Exception $e) { show('thrown', $e->getMessage(), $old->n, $b->n); }
--EXPECT--
<Implicit conversion from float 2.5 to int loses precision>property: 2 2 1 
<Implicit conversion from float 2.5 to int loses precision>add: 2 2 1 
<Implicit conversion from float 1.3333333333333333 to int loses precision>divide: 1 1 1 
<Implicit conversion from float 2.5 to int loses precision>null instead: 2 2 
<Implicit conversion from float 2.5 to int loses precision>gone: 2 2 null 
<Implicit conversion from float 3.5 to int loses precision>array instead: 3 3 [1] 
<Implicit conversion from float 2.5 to int loses precision>nested: 2 2 1 
<Implicit conversion from float 3.5 to int loses precision>nested add: 3 3 1 
<Implicit conversion from float 2.5 to int loses precision>element: 2 2 99 
<Implicit conversion from float 3.5 to int loses precision>element add: 3 3 99 
<Implicit conversion from float 2.5 to int loses precision>deep element: 2 2 [99] 
<Implicit conversion from float 2.5 to int loses precision>property of element: 2 2 [99] 
<Implicit conversion from float 2.5 to int loses precision>key: 2 2 1 1 
<Implicit conversion from float 2.5 to int loses precision>name: 2 2 "any" 
<Implicit conversion from float 2.5 to int loses precision>element unset: 2 2 [] 
<Implicit conversion from float 2.5 to int loses precision>property unset: 2 2 
<Implicit conversion from float 2.5 to int loses precision>property written: 2 2 
<Implicit conversion from float 3.5 to int loses precision>property written, add: 3 3 
<Implicit conversion from float 2.5 to int loses precision>property bound: 2 2 2 
local: 2 2 
local add: 4 4 
local text: 6 6 
<Implicit conversion from float 2.5 to int loses precision>global: 2 2 
<Implicit conversion from float 2.5 to int loses precision>static: 2 2 
<Implicit conversion from float 4.5 to int loses precision>static add: 4 4 
<Implicit conversion from float 6.5 to int loses precision>static by reference: 6 6 
<Implicit conversion from float 2.5 to int loses precision>through __set: 2.5 2 1 
<Implicit conversion from float 2.5 to int loses precision>$this: 2 
<Implicit conversion from float 2.5 to int loses precision>thrown: "no" 1 1 
