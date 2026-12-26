--TEST--
foreach over SPL adapters and fixed arrays, with changes from the body
--FILE--
<?php
// Adapters and native iterators in foreach, with changes from the body.
function show(string $title, iterable $it, int $most = 8): void {
    echo "== $title\n"; $n = 0;
    try { foreach ($it as $k => $v) { echo json_encode($k), ' => ', json_encode($v), "\n"; if (++$n >= $most) break; } }
    catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n", $e->getTraceAsString(), "\n"; }
    $n = 0;
    try { foreach ($it as $v) { echo json_encode($v), "\n"; if (++$n >= $most) break; } }
    catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
}
$a = fn() => new ArrayIterator(['a' => 1, 'b' => 2, 'c' => 3, 'd' => 4]);
show('iterator', new IteratorIterator($a()));
show('aggregate', new IteratorIterator(new ArrayObject([1, 2, 3])));
show('limit', new LimitIterator($a(), 1, 2)); show('limit none', new LimitIterator($a(), 1, 0)); show('limit all', new LimitIterator($a(), 2)); show('limit past', new LimitIterator($a(), 9, 2));
show('nested', new LimitIterator(new IteratorIterator(new LimitIterator($a(), 1)), 1, 5));
show('no rewind', new NoRewindIterator($a())); show('infinite', new InfiniteIterator($a())); show('infinite limited', new LimitIterator(new InfiniteIterator($a()), 2, 5));
$ap = new AppendIterator; $ap->append($a()); $ap->append(new ArrayIterator([7, 8])); show('append', $ap); show('append limited', new LimitIterator($ap, 3, 2));
show('caching', new CachingIterator($a())); show('callback', new CallbackFilterIterator($a(), fn($v, $k) => $v != 2)); show('callback limited', new LimitIterator(new CallbackFilterIterator($a(), fn($v, $k) => $v != 2), 1, 5));
show('regex', new RegexIterator(new ArrayIterator(['apple', 'bob', 'avocado']), '/^a/'));
show('fixed', new IteratorIterator(SplFixedArray::fromArray([1, 2, 3]))); show('empty', new IteratorIterator(new EmptyIterator)); show('generator', new IteratorIterator((function () { yield 1; yield 'k' => 2; })()), 1);
class U implements Iterator { private $i = 0; function __construct(private $fail = null) {} function rewind(): void { $this->i = 0; } function valid(): bool { return $this->i < 3; } function current(): mixed { return "v$this->i"; } function key(): mixed { return "k$this->i"; } function next(): void { if (++$this->i == $this->fail) throw new Exception('failed'); } }
show('php iterator', new IteratorIterator(new U)); show('php iterator limited', new LimitIterator(new U, 1, 1)); show('php iterator throws', new LimitIterator(new IteratorIterator(new U(2)), 0));
class My extends IteratorIterator { function current(): mixed { return 'my ' . parent::current(); } } show('subclass', new My($a()));
class Mk extends LimitIterator { function next(): void { echo "next\n"; parent::next(); } } show('subclass of limit', new Mk($a(), 0, 2)); show('limit of subclass', new LimitIterator(new My($a()), 1, 2));
class Plain extends IteratorIterator { public $extra = 1; } show('plain subclass', new Plain($a()));
class Odd extends FilterIterator { function __construct($i) { IteratorIterator::__construct($i); } function accept(): bool { return $this->key() != 'b'; } } try { show('constructor of a grandparent', new Odd($a())); } catch (Throwable $e) { echo $e->getMessage(), "\n"; }
class NoCtor extends IteratorIterator { function __construct() {} } show('no constructor', new NoCtor);
echo "== the body looks at the adapter\n";
$l = new LimitIterator($i = $a(), 0, 3);
foreach ($l as $k => $v) { echo $l->getPosition(), json_encode([$l->valid(), $l->key(), $l->current(), $i->key(), $i->current()]), "\n"; }
echo json_encode([$l->getPosition(), $l->valid(), $l->key(), $l->current(), $i->key()]), "\n";
echo "== the body moves the inner iterator\n";
$l = new IteratorIterator($i = $a()); foreach ($l as $k => $v) { echo "$k $v\n"; if ($v == 1) $i->next(); }
$l = new IteratorIterator($i = $a()); $n = 0; foreach ($l as $k => $v) { echo "$k $v\n"; if ($v == 3 && !$n++) $i->rewind(); }
$l = new LimitIterator($i = $a(), 0, 3); $n = 0; foreach ($l as $k => $v) { echo "$k $v\n"; if ($v == 1 && !$n++) $l->seek(2); }
$l = new LimitIterator($i = $a(), 0, 3); $n = 0; foreach ($l as $k => $v) { echo "$k $v\n"; if ($v == 2 && !$n++) $l->next(); }
echo "== the body changes the array\n";
$l = new IteratorIterator($i = $a()); foreach ($l as $k => $v) { echo "$k $v\n"; if ($v == 2) { unset($i['c']); $i['e'] = 5; } }
$l = new IteratorIterator($i = $a()); foreach ($l as $k => $v) { echo "$k $v\n"; if ($v == 2) { unset($i['b']); } }
echo "== two loops over one adapter\n";
$l = new IteratorIterator($a()); $n = 0; foreach ($l as $v) { foreach ($l as $w) { echo "$v $w\n"; if (++$n > 5) break 2; if ($w == 3) break; } }
$l = new IteratorIterator($i = $a()); $m = new IteratorIterator($i); $n = 0; foreach ($l as $v) { echo $v; foreach ($m as $w) { echo " $w"; if ($w == 2) break; } echo "\n"; if (++$n > 3) break; }
echo "== destructors\n";
class D { function __construct(public $n) {} function __destruct() { echo "-$this->n\n"; } }
$i = new ArrayIterator([new D(1), new D(2), new D(3)]); $l = new LimitIterator($i, 0, 3);
foreach ($l as $k => $v) { echo "at $v->n\n"; $i[$k] = null; } echo "end\n"; unset($v); echo "unset\n"; unset($l, $i); echo "gone\n";
echo "== references as variables\n"; $x = 0; $r = &$x; foreach (new LimitIterator($a(), 1, 2) as $r) { echo "$x\n"; } unset($r);
echo "== fixed arrays\n";
$f = SplFixedArray::fromArray(['x', 'y', 'z']);
foreach ($f as $k => $v) { echo "$k $v\n"; if ($k == 0) { $f[1] = 'changed'; } if ($k == 1) $f->setSize(2); }
foreach ($f as $k => $v) { echo "$k:", json_encode($v), "\n"; if ($k == 1 && $f->getSize() < 4) $f->setSize(4); }
foreach ($f as $k => $v) foreach ($f as $w) echo $k, json_encode($w), ';'; echo "\n";
foreach (new SplFixedArray(2) as $k => $v) var_dump($k, $v); foreach (new SplFixedArray as $v) echo 'never';
class Fx extends SplFixedArray { public $p = 'prop'; function getIterator(): Iterator { echo "own\n"; return parent::getIterator(); } } $f = new Fx(1); $f[0] = 'e'; foreach ($f as $k => $v) echo "$k $v\n";
$it = (new SplFixedArray(3))->getIterator(); foreach ($it as $k => $v) { echo $k; if ($k == 1) break; } foreach ($it as $k => $v) echo $k; echo $it->key(), "\n";
echo "== functions that walk\n";
var_dump(iterator_to_array(new LimitIterator($a(), 1, 2)), iterator_count(new IteratorIterator($a())), [...new IteratorIterator(new ArrayIterator([1, 2]))]);
function g($it) { yield from $it; } foreach (g(new LimitIterator($a(), 1, 2)) as $k => $v) echo "$k $v\n";
--EXPECTF--
== iterator
"a" => 1
"b" => 2
"c" => 3
"d" => 4
1
2
3
4
== aggregate
0 => 1
1 => 2
2 => 3
1
2
3
== limit
"b" => 2
"c" => 3
2
3
== limit none
OutOfBoundsException: Cannot seek to 1 which is behind offset 1 plus count 0
#0 %s(5): LimitIterator->rewind()
#1 %s(14): show('limit none', Object(LimitIterator))
#2 {main}
OutOfBoundsException: Cannot seek to 1 which is behind offset 1 plus count 0
== limit all
"c" => 3
"d" => 4
3
4
== limit past
OutOfBoundsException: Seek position 9 is out of range
#0 [internal function]: ArrayIterator->seek(9)
#1 %s(5): LimitIterator->rewind()
#2 %s(14): show('limit past', Object(LimitIterator))
#3 {main}
OutOfBoundsException: Seek position 9 is out of range
== nested
"c" => 3
"d" => 4
3
4
== no rewind
"a" => 1
"b" => 2
"c" => 3
"d" => 4
== infinite
"a" => 1
"b" => 2
"c" => 3
"d" => 4
"a" => 1
"b" => 2
"c" => 3
"d" => 4
1
2
3
4
1
2
3
4
== infinite limited
"c" => 3
"d" => 4
"a" => 1
"b" => 2
"c" => 3
3
4
1
2
3
== append
"a" => 1
"b" => 2
"c" => 3
"d" => 4
0 => 7
1 => 8
1
2
3
4
7
8
== append limited
"d" => 4
0 => 7
4
7
== caching
"a" => 1
"b" => 2
"c" => 3
"d" => 4
1
2
3
4
== callback
"a" => 1
"c" => 3
"d" => 4
1
3
4
== callback limited
"c" => 3
"d" => 4
3
4
== regex
0 => "apple"
2 => "avocado"
"apple"
"avocado"
== fixed
0 => 1
1 => 2
2 => 3
1
2
3
== empty
== generator
0 => 1
1
== php iterator
"k0" => "v0"
"k1" => "v1"
"k2" => "v2"
"v0"
"v1"
"v2"
== php iterator limited
"k1" => "v1"
"v1"
== php iterator throws
"k0" => "v0"
"k1" => "v1"
Exception: failed
#0 [internal function]: U->next()
#1 [internal function]: IteratorIterator->next()
#2 %s(5): LimitIterator->next()
#3 %s(22): show('php iterator th...', Object(LimitIterator))
#4 {main}
"v0"
"v1"
Exception: failed
== subclass
"a" => "my 1"
"b" => "my 2"
"c" => "my 3"
"d" => "my 4"
"my 1"
"my 2"
"my 3"
"my 4"
== subclass of limit
"a" => 1
next
"b" => 2
next
1
next
2
next
== limit of subclass
"b" => "my 2"
"c" => "my 3"
"my 2"
"my 3"
== plain subclass
"a" => 1
"b" => 2
"c" => 3
"d" => 4
1
2
3
4
== constructor of a grandparent
"a" => 1
"c" => 3
"d" => 4
1
3
4
== no constructor
Error: The object is in an invalid state as the parent constructor was not called
#0 %s(5): IteratorIterator->rewind()
#1 %s(27): show('no constructor', Object(NoCtor))
#2 {main}
Error: The object is in an invalid state as the parent constructor was not called
== the body looks at the adapter
0[true,"a",1,"a",1]
1[true,"b",2,"b",2]
2[true,"c",3,"c",3]
[3,false,null,null,"d"]
== the body moves the inner iterator
a 1
c 3
d 4
a 1
b 2
c 3
b 2
c 3
d 4
a 1
a 1
b 2
== the body changes the array
a 1
b 2
d 4
e 5
a 1
b 2
d 4
== two loops over one adapter
1 1
1 2
1 3
4 1
4 2
4 3
1 1 2
3 1 2
3 1 2
3 1 2
== destructors
at 1
-1
at 2
-2
at 3
end
-3
unset
gone
== references as variables
2
3
== fixed arrays
0 x
1 changed
0:"x"
1:"changed"
2:null
3:null
0"x";0"changed";0null;0null;1"x";1"changed";1null;1null;2"x";2"changed";2null;2null;3"x";3"changed";3null;3null;
int(0)
NULL
int(1)
NULL
own
0 e
010123
== functions that walk
array(2) {
  ["b"]=>
  int(2)
  ["c"]=>
  int(3)
}
int(4)
array(2) {
  [0]=>
  int(1)
  [1]=>
  int(2)
}
b 2
c 3
