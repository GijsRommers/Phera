--TEST--
foreach over PHP iterator methods: order, destructors, exceptions, lines, fibers
--FILE--
<?php
// Every step of a foreach over PHP iterator methods, as PHP orders them.
class It implements Iterator {
    public int $i = 0;
    public function __construct(public array $items, public string $tag = 'it', public ?string $throws = null) {}
    protected function log(string $m): void {
        echo $this->tag, '.', $m, '(', $this->i, ")\n";
        if ($this->throws === $m) { throw new RuntimeException("$this->tag $m"); }
    }
    public function rewind(): void { $this->i = 0; $this->log('rewind'); }
    public function valid(): bool { $this->log('valid'); return $this->i < count($this->items); }
    public function current(): mixed { $this->log('current'); return $this->items[$this->i]; }
    public function key(): mixed { $this->log('key'); return "k$this->i"; }
    public function next(): void { $this->log('next'); ++$this->i; }
    public function __destruct() { echo $this->tag, " gone\n"; }
}
class Untyped implements Iterator {
    private $n = 0;
    #[ReturnTypeWillChange] public function rewind() { return new Noisy('rewind'); }
    #[ReturnTypeWillChange] public function valid() { $n = $this->n; return $n < 2 ? new Noisy("valid$n") : ($n == 2 ? '0' : 1); }
    #[ReturnTypeWillChange] public function current() { return new Noisy("current$this->n"); }
    #[ReturnTypeWillChange] public function key() { return new Noisy("key$this->n"); }
    #[ReturnTypeWillChange] public function next() { $this->n++; return new Noisy("next$this->n"); }
}
class Noisy {
    public function __construct(public string $n) { echo "+$n\n"; }
    public function __destruct() { echo "-$this->n\n"; }
}
class Agg implements IteratorAggregate {
    public function __construct(private mixed $inner, private bool $loud = true) {}
    public function getIterator(): Traversable {
        if ($this->loud) echo "getIterator\n";
        return $this->inner instanceof Closure ? ($this->inner)() : $this->inner;
    }
    public function __destruct() { echo "agg gone\n"; }
}
function section(string $s) { echo "== $s\n"; }

section('plain'); foreach (new It([1, 2]) as $v) { echo "body $v\n"; } var_dump($v);
section('keyed'); foreach (new It([1, 2]) as $k => $v) { echo "body $k $v\n"; } var_dump($k, $v);
section('empty'); foreach (new It([]) as $k => $v) { echo "body\n"; }
section('variable'); $it = new It([1, 2, 3]); foreach ($it as $v) { echo "body $v\n"; if ($v == 2) break; } echo "after\n"; unset($it);
section('continue'); foreach (new It([1, 2, 3]) as $k => $v) { if ($v == 2) continue; echo "body $v\n"; }
section('function'); 
function f() { foreach (new It([1, 2, 3], 'f') as $k => $v) { if ($v == 2) return "$k=$v"; } }
var_dump(f());
section('nested');
foreach (new It(['a', 'b'], 'out') as $a) foreach (new It(['x', 'y'], 'in') as $k => $b) echo "body $a $k $b\n";
section('same object');
$c = 0; $it = new It([1, 2, 3, 4]); foreach ($it as $a) { echo "a $a\n"; if (++$c > 2) break; foreach ($it as $b) { echo "b $b\n"; if ($b == 2) break; } } unset($it);
section('results with destructors'); foreach (new Untyped as $k => $v) { echo "body $k->n $v->n\n"; } unset($k, $v);
section('results with destructors, no key'); foreach (new Untyped as $v) { echo "body $v->n\n"; } unset($v);
section('old value is destroyed at the assignment');
$v = new Noisy('old v'); $k = new Noisy('old k'); foreach (new It([1]) as $k => $v) { echo "body\n"; }
section('references as variables');
$x = 1; $r = &$x; $y = 1; $q = &$y; foreach (new It([5, 6]) as $q => $r) { echo "body $x $y\n"; } unset($r, $q);
section('same variable'); foreach (new It([5, 6]) as $z => $z) { echo "body $z\n"; }
section('list'); foreach (new It([[1, 2], [3, 4]]) as [$p, $q]) { echo "body $p $q\n"; }
section('into elements and properties'); $o = new stdClass; $arr = []; foreach (new It([5, 6]) as $arr[] => $o->p) { echo "body\n"; } var_dump($arr, $o);
section('by reference');
try { foreach (new It([1]) as &$ref) { } } catch (Error $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; } unset($ref);
section('exceptions');
foreach (['rewind', 'valid', 'current', 'key', 'next'] as $m) {
    try { foreach (new It([1, 2], 'x', $m) as $k => $v) { echo "body $v\n"; } } catch (Exception $e) { echo $e->getMessage(), ' at ', $e->getLine(), "\n", $e->getTraceAsString(), "\n"; }
    unset($e);
    $v = 'before'; $k = 'before';
    try { $it = new It([1, 2], 'y', $m); foreach ($it as $k => $v) { echo "body $v\n"; } } catch (Exception $e) { echo $e->getMessage(), " k=$k v=$v\n"; } finally { echo "finally\n"; }
    unset($e, $it);
}
section('exception in the body');
try { foreach (new It([1, 2], 'z') as $v) { throw new Exception('body'); } } catch (Exception $e) { echo $e->getMessage(), "\n"; } unset($e);
section('try in the body');
foreach (new It([1, 2], 'z') as $v) { try { throw new Exception("body $v"); } catch (Exception $e) { echo $e->getMessage(), "\n"; } } unset($e);
section('aggregate'); foreach (new Agg(new It([1, 2])) as $k => $v) { echo "body $k $v\n"; }
section('aggregate of array iterator'); foreach (new Agg(new ArrayIterator(['a' => 1, 'b' => 2])) as $k => $v) { echo "body $k $v\n"; }
section('aggregate of generator'); foreach (new Agg(function () { yield 'a' => 1; yield 'b' => 2; }) as $k => $v) { echo "body $k $v\n"; }
section('aggregate of aggregate'); foreach (new Agg(new Agg(new It([1]))) as $k => $v) { echo "body $k $v\n"; }
section('aggregate of itself');
class Selfish implements IteratorAggregate { function getIterator(): Traversable { return $this; } }
try { foreach (new Selfish as $v) {} } catch (Exception $e) { echo get_class($e), ': ', $e->getMessage(), ' ', $e->getLine(), "\n", $e->getTraceAsString(), "\n"; }
class Wrong implements IteratorAggregate { #[ReturnTypeWillChange] function getIterator() { return [1]; } }
try { foreach (new Wrong as $v) {} } catch (Exception $e) { echo get_class($e), ': ', $e->getMessage(), ' ', $e->getLine(), "\n"; }
class Throws implements IteratorAggregate { function getIterator(): Traversable { throw new Exception('no'); } }
try {
    foreach (
        new Throws
        as $v
    ) {}
} catch (Exception $e) { echo $e->getMessage(), ' ', $e->getLine(), "\n", $e->getTraceAsString(), "\n"; }
unset($e);
section('lines');
class Lines extends It { protected function log(string $m): void { echo $m, ' '; foreach (debug_backtrace() as $f) echo $f['function'], ':', $f['line'] ?? '-', ' '; echo "\n"; } }
foreach (
    new Lines([1, 2])
    as
    $k
    =>
    $v
) {
    echo "body\n";

}
$l = new Lines([1, 2]);
foreach (
    $l
    as $v) {
    echo "body\n";
}
foreach ($l
    as $k =>
       $v) { echo "body\n"; }
unset($l);
section('generator around it');
function g() { foreach (new It([1, 2], 'g') as $k => $v) { yield $k => $v; } }
foreach (g() as $k => $v) echo "body $k $v\n";
$g = g(); $g->current(); unset($g); echo "dropped\n";
section('fiber in a method');
class Sus extends It { public function current(): mixed { return Fiber::suspend("s$this->i") . parent::current(); } }
$f = new Fiber(function () { foreach (new Sus([1, 2], 'sus') as $k => $v) echo "body $k $v\n"; });
$s = $f->start(); while (!$f->isTerminated()) { echo "suspended $s\n"; $s = $f->resume('r'); } unset($f);
section('methods with parameters');
class Opt implements Iterator { private $i = 0;
 function rewind($a = 1): void { echo "rewind $a ", func_num_args(), "\n"; } function valid(...$a): bool { return $this->i < 2 && !$a; }
 function current(int $x = 3): int { return $x + $this->i; } function key(): int { return func_num_args(); } function next(): void { $this->i++; } }
foreach (new Opt as $k => $v) echo "body $k $v\n";
section('references returned');
class Refs implements Iterator { private $i = 0; public $a = [1, 2];
 function rewind(): void {} function valid(): bool { return $this->i < 2; } #[ReturnTypeWillChange] function &current() { return $this->a[$this->i]; } function key(): int { return $this->i; } function next(): void { $this->i++; } }
$o = new Refs; foreach ($o as $k => $v) { $v++; echo "body $k $v\n"; } var_dump($o->a);
section('wrong types');
class Bad implements Iterator { function rewind(): void {} function valid(): bool { return true; } #[ReturnTypeWillChange] function current(): int { return 'x'; } function key(): int { return 1; } function next(): void {} }
try { foreach (new Bad as $v) {} } catch (TypeError $e) { echo $e->getMessage(), ' ', $e->getLine(), "\n"; }
section('generator methods');
class Gen implements Iterator { private $i = 0; function rewind(): void {} function valid(): bool { return $this->i < 2; } function current(): Generator { yield $this->i; yield 'z'; } function key(): mixed { return null; } function next(): void { $this->i++; } }
foreach (new Gen as $k => $v) { var_dump($k); foreach ($v as $w) echo "$w\n"; }
section('static and trait');
trait T { private int $p = 0; public function next(): void { static::step($this); } public function key(): int { return $this->p; } private static function step($t) { $t->p++; echo static::class, "\n"; } }
abstract class Base implements Iterator { use T; public function rewind(): void { $this->p = 0; } public function valid(): bool { return $this->p < 2; } }
final class Kid extends Base { public function current(): string { return self::class . $this->key(); } }
foreach (new Kid as $k => $v) echo "body $k $v\n";
section('global scope function using compact and extract');
function dyn() { $name = 'v'; foreach (new It([1]) as $k => $$name) { echo "body $v\n"; } var_dump(compact('k', 'v')); }
dyn();
section('exit in a method');
class Exits extends It { public function next(): void { echo "exit\n"; exit; } }
foreach (new Exits([1, 2], 'e') as $v) echo "body $v\n";
--EXPECTF--
== plain
it.rewind(0)
it.valid(0)
it.current(0)
body 1
it.next(0)
it.valid(1)
it.current(1)
body 2
it.next(1)
it.valid(2)
it gone
int(2)
== keyed
it.rewind(0)
it.valid(0)
it.current(0)
it.key(0)
body k0 1
it.next(0)
it.valid(1)
it.current(1)
it.key(1)
body k1 2
it.next(1)
it.valid(2)
it gone
string(2) "k1"
int(2)
== empty
it.rewind(0)
it.valid(0)
it gone
== variable
it.rewind(0)
it.valid(0)
it.current(0)
body 1
it.next(0)
it.valid(1)
it.current(1)
body 2
after
it gone
== continue
it.rewind(0)
it.valid(0)
it.current(0)
it.key(0)
body 1
it.next(0)
it.valid(1)
it.current(1)
it.key(1)
it.next(1)
it.valid(2)
it.current(2)
it.key(2)
body 3
it.next(2)
it.valid(3)
it gone
== function
f.rewind(0)
f.valid(0)
f.current(0)
f.key(0)
f.next(0)
f.valid(1)
f.current(1)
f.key(1)
f gone
string(4) "k1=2"
== nested
out.rewind(0)
out.valid(0)
out.current(0)
in.rewind(0)
in.valid(0)
in.current(0)
in.key(0)
body a k0 x
in.next(0)
in.valid(1)
in.current(1)
in.key(1)
body a k1 y
in.next(1)
in.valid(2)
in gone
out.next(0)
out.valid(1)
out.current(1)
in.rewind(0)
in.valid(0)
in.current(0)
in.key(0)
body b k0 x
in.next(0)
in.valid(1)
in.current(1)
in.key(1)
body b k1 y
in.next(1)
in.valid(2)
in gone
out.next(1)
out.valid(2)
out gone
== same object
it.rewind(0)
it.valid(0)
it.current(0)
a 1
it.rewind(0)
it.valid(0)
it.current(0)
b 1
it.next(0)
it.valid(1)
it.current(1)
b 2
it.next(1)
it.valid(2)
it.current(2)
a 3
it.rewind(0)
it.valid(0)
it.current(0)
b 1
it.next(0)
it.valid(1)
it.current(1)
b 2
it.next(1)
it.valid(2)
it.current(2)
a 3
it gone
== results with destructors
+rewind
-rewind
+valid0
-valid0
+current0
+key0
body key0 current0
+next1
-next1
+valid1
-valid1
+current1
+key1
-current0
-key0
body key1 current1
+next2
-next2
-key1
-current1
== results with destructors, no key
+rewind
-rewind
+valid0
-valid0
+current0
body current0
+next1
-next1
+valid1
-valid1
+current1
-current0
body current1
+next2
-next2
-current1
== old value is destroyed at the assignment
+old v
+old k
it.rewind(0)
it.valid(0)
it.current(0)
it.key(0)
-old v
-old k
body
it.next(0)
it.valid(1)
it gone
== references as variables
it.rewind(0)
it.valid(0)
it.current(0)
it.key(0)
body 5 k0
it.next(0)
it.valid(1)
it.current(1)
it.key(1)
body 6 k1
it.next(1)
it.valid(2)
it gone
== same variable
it.rewind(0)
it.valid(0)
it.current(0)
it.key(0)
body k0
it.next(0)
it.valid(1)
it.current(1)
it.key(1)
body k1
it.next(1)
it.valid(2)
it gone
== list
it.rewind(0)
it.valid(0)
it.current(0)
body 1 2
it.next(0)
it.valid(1)
it.current(1)
body 3 4
it.next(1)
it.valid(2)
it gone
== into elements and properties
it.rewind(0)
it.valid(0)
it.current(0)
it.key(0)
body
it.next(0)
it.valid(1)
it.current(1)
it.key(1)
body
it.next(1)
it.valid(2)
it gone
array(2) {
  [0]=>
  string(2) "k0"
  [1]=>
  string(2) "k1"
}
object(stdClass)#5 (1) {
  ["p"]=>
  int(6)
}
== by reference
it gone
Error: An iterator cannot be used with foreach by reference
== exceptions
x.rewind(0)
x gone
x rewind at 8
#0 %s(10): It->log('rewind')
#1 %s(64): It->rewind()
#2 {main}
y.rewind(0)
y rewind k=before v=before
finally
y gone
x.rewind(0)
x.valid(0)
x gone
x valid at 8
#0 %s(11): It->log('valid')
#1 %s(64): It->valid()
#2 {main}
y.rewind(0)
y.valid(0)
y valid k=before v=before
finally
y gone
x.rewind(0)
x.valid(0)
x.current(0)
x gone
x current at 8
#0 %s(12): It->log('current')
#1 %s(64): It->current()
#2 {main}
y.rewind(0)
y.valid(0)
y.current(0)
y current k=before v=before
finally
y gone
x.rewind(0)
x.valid(0)
x.current(0)
x.key(0)
x gone
x key at 8
#0 %s(13): It->log('key')
#1 %s(64): It->key()
#2 {main}
y.rewind(0)
y.valid(0)
y.current(0)
y.key(0)
y key k=before v=before
finally
y gone
x.rewind(0)
x.valid(0)
x.current(0)
x.key(0)
body 1
x.next(0)
x gone
x next at 8
#0 %s(14): It->log('next')
#1 %s(64): It->next()
#2 {main}
y.rewind(0)
y.valid(0)
y.current(0)
y.key(0)
body 1
y.next(0)
y next k=k0 v=1
finally
y gone
== exception in the body
z.rewind(0)
z.valid(0)
z.current(0)
z gone
body
== try in the body
z.rewind(0)
z.valid(0)
z.current(0)
body 1
z.next(0)
z.valid(1)
z.current(1)
body 2
z.next(1)
z.valid(2)
z gone
== aggregate
getIterator
it.rewind(0)
it.valid(0)
agg gone
it.current(0)
it.key(0)
body k0 1
it.next(0)
it.valid(1)
it.current(1)
it.key(1)
body k1 2
it.next(1)
it.valid(2)
it gone
== aggregate of array iterator
getIterator
agg gone
body a 1
body b 2
== aggregate of generator
getIterator
agg gone
body a 1
body b 2
== aggregate of aggregate
getIterator
getIterator
it.rewind(0)
it.valid(0)
agg gone
agg gone
it.current(0)
it.key(0)
body k0 1
it.next(0)
it.valid(1)
it gone
== aggregate of itself
Exception: Objects returned by Selfish::getIterator() must be traversable or implement interface Iterator 80
#0 {main}
Exception: Objects returned by Wrong::getIterator() must be traversable or implement interface Iterator 82
no 83
#0 %s(86): Throws->getIterator()
#1 {main}
== lines
rewind log:10 rewind:94 
valid log:11 valid:94 
current log:12 current:94 
key log:13 key:94 
body
next log:14 next:94 
valid log:11 valid:94 
current log:12 current:94 
key log:13 key:94 
body
next log:14 next:94 
valid log:11 valid:94 
it gone
rewind log:10 rewind:105 
valid log:11 valid:105 
current log:12 current:105 
body
next log:14 next:105 
valid log:11 valid:105 
current log:12 current:105 
body
next log:14 next:105 
valid log:11 valid:105 
rewind log:10 rewind:109 
valid log:11 valid:109 
current log:12 current:109 
key log:13 key:109 
body
next log:14 next:109 
valid log:11 valid:109 
current log:12 current:109 
key log:13 key:109 
body
next log:14 next:109 
valid log:11 valid:109 
it gone
== generator around it
g.rewind(0)
g.valid(0)
g.current(0)
g.key(0)
body k0 1
g.next(0)
g.valid(1)
g.current(1)
g.key(1)
body k1 2
g.next(1)
g.valid(2)
g gone
g.rewind(0)
g.valid(0)
g.current(0)
g.key(0)
g gone
dropped
== fiber in a method
sus.rewind(0)
sus.valid(0)
suspended s0
sus.current(0)
sus.key(0)
body k0 r1
sus.next(0)
sus.valid(1)
suspended s1
sus.current(1)
sus.key(1)
body k1 r2
sus.next(1)
sus.valid(2)
sus gone
== methods with parameters
rewind 1 0
body 0 3
body 0 4
== references returned
body 0 2
body 1 3
array(2) {
  [0]=>
  int(1)
  [1]=>
  int(2)
}
== wrong types
Bad::current(): Return value must be of type int, string returned 131
== generator methods
NULL
0
z
NULL
1
z
== static and trait
body 0 Kid0
Kid
body 1 Kid1
Kid
== global scope function using compact and extract
it.rewind(0)
it.valid(0)
it.current(0)
it.key(0)
body 1
it.next(0)
it.valid(1)
it gone
array(2) {
  ["k"]=>
  string(2) "k0"
  ["v"]=>
  int(1)
}
== exit in a method
e.rewind(0)
e.valid(0)
e.current(0)
body 1
exit
e gone
