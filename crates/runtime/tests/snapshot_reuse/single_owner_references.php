<?php
// n <= 12
class Bag {
    public $items = ['b' => ' x ', 'a' => ' y ']; public int $count = 1; public ?string $name = 'n'; public array $list = [1, 2, 3];
    public $shared = 's'; public $static = 't'; public $global = 'g'; public $captured = 'c'; public $twin = 'w'; public $other = 'o'; public $deep;
    private $hidden = ['h'];
    function trim() { foreach ($this->items as &$item) $item = trim($item); }
    function sort() { $items = &$this->items; ksort($items); }
    function last() { foreach ($this->list as &$v) $v *= 2; }
    function hidden() { $h = &$this->hidden; $h[] = 'i'; return $this; }
    function show() { return json_encode(get_object_vars($this)); }
}
#[AllowDynamicProperties] class Loose { public $a = 1; }
class Small { public $one = 1; public int $two = 2; }
function kept(Bag $bag) { static $kept; $kept = &$bag->static; return function ($v) use (&$kept) { $kept = $v; }; }
$bag = new Bag; $bag->trim(); $bag->sort(); $bag->last(); $bag->hidden();
$c = &$bag->count; $c = 5; unset($c); $s = &$bag->name; unset($s);          // typed, one owner left
$local = &$bag->shared; $setStatic = kept($bag); $global = &$bag->global;
$capture = (function () use ($bag) { $x = &$bag->captured; return function ($v = null) use (&$x) { if ($v !== null) $x = $v; return $x; }; })();
$bag->other = &$bag->twin;                                                  // two properties of one object
$bag->deep = new Bag; $d = &$bag->deep; unset($d);
foreach ($bag->deep->list as &$left);                                       // $left stays bound to the last element
$loose = new Loose; $loose->dyn = [new Small]; $x = &$loose->dyn; $y = &$loose->a; unset($x, $y);
$small = new Small; $o = &$small->one; $t = &$small->two; unset($o, $t);
Phera\snapshot();
$n = $_GET['n'];
$try = function ($f) { try { $f(); echo "set\n"; } catch (TypeError $e) { echo $e->getMessage(), "\n"; } };
switch ($n) {
    case 1: $r = &$bag->items; $r['new'] = 1; $r2 = &$bag->count; $try(function () use (&$r2) { $r2 = 'text'; }); $r2 = '7'; break;
    case 2: $try(fn() => $bag->count = 'text'); $try(fn() => $bag->name = []); $bag->count = 9.0; break;
    case 3: $local = 'L'; $setStatic('T'); $global = 'G'; $capture('C'); $bag->other = 'O'; break;
    case 4: $left = 'last'; $bag->deep->list[0] = 'x'; break;
    case 5: foreach ($bag->list as &$v) $v++; $copy = $bag->list; $v = 100; break;
    case 6: $r = &$small->one; $r = 'changed'; $q = &$small->two; $q = '3'; break;
    case 7: $r = &$small->two; $try(function () use (&$r) { $r = 'text'; }); break;
    case 8: $loose->dyn[0]->one = 'dyn'; $r = &$loose->dyn; $r[] = 2; $k = &$loose->more; break;
    case 9: $clone = clone $bag; $clone->items['b'] = 'clone'; $clone->shared = 'through'; $clone->count++; break;
    case 10: $small->one++; $small->two--; $bag->count += 2; break;
    case 11: unset($bag->items, $bag->count); $bag->count = 3; $bag->items = &$bag->list; $bag->items[] = 4; break;
    case 12: $r = &$bag->items; unset($r); $w = &$bag->hidden()->name; $w = null; $bag->deep = null; break;
}
echo $bag->show(), "\n", json_encode([$local, $global, $capture(), $left, $small, $loose]), "\n";
var_dump($bag, $small, $loose);
