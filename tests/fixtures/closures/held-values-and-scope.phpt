--TEST--
what a closure holds is freed in order, and what it is bound to
--FILE--
<?php
// What a closure holds is freed in PHP's order: the captured variables,
// then `$this`; what other closures hold goes with the closure that does.
class Noisy {
    public $held;
    public function __construct(public string $name, $held = null) { $this->held = $held; }
    public function __destruct() { echo "~{$this->name}\n"; }
    public function closure(...$captured) { return function () use ($captured) { return $this->name; }; }
    public function chain($next) { return function ($v) use ($next) { return $next($v . $this->name); }; }
    public function own($a, $b) { return fn() => [$a, $b, $this]; }
    public static function make() { return function () { return [static::class, self::class, isset($this)]; }; }
    public function nested() { return function () { return function () { return [static::class, self::class, $this->name]; }; }; }
    public function fixed() { return static function () { return [static::class, isset($this)]; }; }
}
class Loud extends Noisy {}

echo "-- captures, then this\n";
$f = (new Noisy('this'))->own(new Noisy('a'), new Noisy('b'));
$f = null;
echo "-- a chain\n";
$next = fn($v) => $v;
foreach (['x', 'y', 'z'] as $name) { $next = (new Noisy($name))->chain($next); }
echo $next('>'), "\n";
$next = null;
echo "-- a captured closure before another capture\n";
$inner = (function () { $x = new Noisy('inner'); return fn() => $x; })();
$f = (function ($inner) { $y = new Noisy('second'); return function () use ($inner, $y) {}; })($inner);
unset($inner); $f = null;
echo "-- shared captures stay\n";
$shared = new Noisy('shared');
$f = function () use ($shared) {}; $g = function () use ($shared, $f) {};
$f = null; echo "kept\n"; $g = null; echo "still\n"; $shared = null;
echo "-- a captured value that is the last owner of this\n";
$object = new Noisy('self');
$f = $object->closure($object); $object = null; $f = null;
gc_collect_cycles();
echo "-- references\n";
$r = new Noisy('ref');
$f = function () use (&$r) { return $r; }; $r2 = &$r; unset($r);
$f = null; echo "ref kept\n"; unset($r2);
$make = function () { $only = new Noisy('only'); return function () use (&$only) { $only = null; echo "set\n"; }; };
$f = $make(); $f = null; $f = $make(); $f(); $f = null;
echo "-- arrays and holders\n";
$f = (function () { $list = [new Noisy('l1'), new Noisy('l2')]; $h = new Noisy('holder', new Noisy('held')); return fn() => [$h, $list]; })();
$f = null;
echo "-- six captures\n";
$a = 1; $b = 'b' . $a; $c = [1]; $d = null; $e = 2.5; $n = new Noisy('six');
$f = function () use ($a, $b, $c, $d, $e, $n) { return [$a, $b, $c, $d, $e, $n->name]; };
$n = null; echo json_encode($f()), "\n"; $f = null;
$f = function () use ($a, $b, $c, $d) { return [$a, $b, $c, $d]; }; echo json_encode($f()), "\n";
echo "-- ids\n";
$f = (function () { $x = new stdClass; $g = fn() => $x; return fn() => $g; })();
$f = null; var_dump(spl_object_id(new stdClass) === spl_object_id(new stdClass));
echo "-- scope and called class\n";
echo json_encode([(Noisy::make())(), (Loud::make())()]), "\n";
$loud = new Loud('loud');
echo json_encode([($loud->nested())()(), ($loud->fixed())()]), "\n";
$bound = Closure::bind(($loud->nested()), new Noisy('other'), Loud::class);
echo json_encode($bound()()), "\n"; $bound = null;
$unbound = Closure::bind(function () { return function () { return isset($this); }; }, null, Loud::class);
var_dump($unbound()());
echo "-- binding frees the old receiver last\n";
$f = (new Noisy('old'))->own(1, 2); $g = $f->bindTo(new Noisy('new')); $f = null; echo "old gone\n"; $g = null;
echo "-- statics\n";
$f = function () { static $kept; $kept ??= new Noisy('static'); return $kept->name; };
echo $f(), "\n"; $g = clone $f; $f = null; echo "clone keeps\n"; $g = null;
echo "-- deep\n";
$deep = new Noisy('deep'); $deep = (fn() => fn() => $deep)(); 
for ($i = 0; $i < 50000; $i++) { $deep = fn() => $deep; }
$deep = null; echo "done\n";
$loud = null;
--EXPECT--
-- captures, then this
~a
~b
~this
-- a chain
>zyx
~x
~y
~z
-- a captured closure before another capture
~inner
~second
-- shared captures stay
kept
still
~shared
-- a captured value that is the last owner of this
~self
-- references
ref kept
~ref
~only
~only
set
-- arrays and holders
~holder
~held
~l1
~l2
-- six captures
[1,"b1",[1],null,2.5,"six"]
~six
[1,"b1",[1],null]
-- ids
bool(true)
-- scope and called class
[["Noisy","Noisy",false],["Loud","Noisy",false]]
[["Loud","Noisy","loud"],["Loud",false]]
["Noisy","Loud","other"]
~other
bool(false)
-- binding frees the old receiver last
~old
old gone
~new
-- statics
static
clone keeps
~static
-- deep
~deep
done
~loud
