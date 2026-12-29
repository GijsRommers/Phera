--TEST--
SPL containers keep their order, errors, overrides and destructors on every path
--FILE--
<?php
class Loud { public function __construct(public string $name) {} public function __destruct() { echo "free {$this->name}\n"; } }
class HashStorage extends SplObjectStorage { public function getHash(object $o): string { echo "hash\n"; return get_class($o); } }
class CountedStorage extends SplObjectStorage { public function offsetExists($o): bool { echo "exists\n"; return parent::offsetExists($o); } }
class LoggedArray extends ArrayObject { public function offsetSet($k, $v): void { echo "set\n"; parent::offsetSet($k, $v); } }
class LowFirst extends SplPriorityQueue { public function compare(mixed $a, mixed $b): int { return $b <=> $a; } }
class PlainQueue extends SplPriorityQueue {}

function show(string $label, callable $f): void {
    try { $value = $f(); } catch (Throwable $e) { $value = get_class($e) . ': ' . $e->getMessage(); }
    echo $label, ': ', is_object($value) ? get_class($value) : json_encode($value), "\n";
}
function drain($heap): string {
    $all = [];
    while (!$heap->isEmpty()) { $all[] = $heap->count(); $all[] = $heap->top(); $all[] = $heap->extract(); }
    return json_encode($all);
}

// Integers, equal weights, and the limits in both directions.
foreach ([SplMinHeap::class, SplMaxHeap::class] as $class) {
    $heap = new $class;
    foreach ([3, 1, PHP_INT_MIN, 2, 3, PHP_INT_MAX, -1, 0, 1] as $n) $heap->insert($n);
    echo $class, ' ', json_encode($heap->__serialize()[1]), "\n", drain(clone $heap), "\n";
    $heap->insert('2'); $heap->insert(2.5); $heap->insert(null); $heap->insert([1]);
    echo json_encode($heap->__serialize()[1]), "\n", drain($heap), "\n";
    foreach ([5, 4, 6] as $n) $heap->insert($n);
    echo drain($heap), "\n";
}
// A queue goes from integers to other priorities and back once it is empty.
foreach ([SplPriorityQueue::class, PlainQueue::class, LowFirst::class] as $class) {
    $queue = new $class;
    foreach (['a' => 1, 'b' => 2, 'c' => 2, 'd' => 1, 'e' => 2] as $data => $priority) $queue->insert($data, $priority);
    $queue->setExtractFlags(SplPriorityQueue::EXTR_BOTH);
    show("$class top", fn() => $queue->top());
    show("$class current", fn() => $queue->current());
    $queue->insert('f', '10'); $queue->insert('g', [1, 2]); $queue->insert('h', 1.5); $queue->insert('i', 'x');
    var_dump($queue->count(), $queue->valid(), $queue->key());
    echo drain($queue), "\n";
    foreach (['a' => 1, 'b' => 3, 'c' => 3] as $data => $priority) $queue->insert($data, $priority);
    $queue->setExtractFlags(SplPriorityQueue::EXTR_PRIORITY);
    foreach ($queue as $key => $priority) echo $key, '=>', $priority, "\n";
    show("$class empty top", fn() => $queue->top());
    show("$class empty current", fn() => $queue->current());
    show("$class empty extract", fn() => $queue->extract());
    show("$class state", fn() => [$queue->isEmpty(), $queue->count(), $queue->valid(), $queue->key()]);
}
$queue = new SplPriorityQueue; $queue->insert(new Loud('low'), 1); $queue->insert(new Loud('high'), 2); $queue->insert(new Loud('mid'), 1);
$queue->extract(); echo "between\n"; $top = $queue->extract(); echo $top->name, "\n"; unset($queue); echo "after\n"; unset($top);

// Whatever is left is freed in the order of the heap.
$queue = new SplPriorityQueue; foreach ([2, 9, 4, 7, 1, 8] as $n) $queue->insert(new Loud("p$n"), $n);
$queue->extract(); $queue->insert(new Loud('p5'), 5); $copy = clone $queue; unset($queue); echo "copy left\n"; unset($copy);
$queue = new SplPriorityQueue; foreach ([2, 9, 4] as $n) $queue->insert(new Loud("m$n"), $n);
$queue->insert('text', 'x'); unset($queue); echo "all freed\n";
$fresh = new SplObjectStorage; $fresh->offsetSet($fresh); echo count($fresh), "\n"; $fresh->offsetUnset($fresh);
$fresh = new ArrayObject; $fresh->append(1); $fresh = new ArrayIterator; $fresh['a'] = 1; echo count($fresh), "\n";

// The methods of a storage, with and without a getHash() of its own.
$a = new Loud('a'); $b = new Loud('b');
foreach ([SplObjectStorage::class, HashStorage::class, CountedStorage::class] as $class) {
    echo "== $class\n";
    $storage = new $class;
    show('missing', fn() => $storage->offsetGet($a));
    show('missing exists', fn() => $storage->offsetExists($a));
    $storage->offsetSet($a); $storage->offsetSet($b, 'info'); $storage->offsetSet($a, ['x']);
    show('state', fn() => [$storage->count(), count($storage), $storage->offsetGet($a), $storage->offsetExists($b), isset($storage[$b])]);
    $storage->rewind(); $storage->next();
    show('cursor', fn() => [$storage->key(), $storage->valid(), $storage->getInfo()]);
    show('current', fn() => $storage->current());
    unset($storage[$a]);
    show('after unset', fn() => [$storage->valid(), $storage->count()]);
    $storage->offsetUnset($b); $storage->offsetUnset($b); unset($storage[$b]);
    show('invalid', fn() => $storage->current());
    show('wrong offset', fn() => $storage->offsetExists('a'));
    show('wrong unset', function () use ($storage) { unset($storage['a']); });
}
unset($storage); $storage = new SplObjectStorage;
$storage[new Loud('key')] = new Loud('info'); $storage->rewind();
$storage->offsetSet($storage->current(), new Loud('new info')); echo "replaced\n";
$storage->offsetUnset($storage->current()); echo "removed\n";
$storage[$a] = new Loud('kept'); unset($storage[$a]); echo "unset\n";
foreach ([1, 2, 3, 4, 5] as $n) { $o[$n] = new stdClass; $storage[$o[$n]] = $n; }
foreach ([3, 1, 5, 3] as $n) { unset($storage[$o[$n]]); $left = []; foreach ($storage as $i => $x) $left[] = [$i, $storage[$x]]; echo json_encode($left), "\n"; }

// Array containers.
$array = [1, 2, 'k' => 3]; $object = new ArrayObject($array);
$object->append(4); $object->offsetSet('k', 5); $object->offsetSet(null, 6); $object->offsetUnset(0); unset($object[1], $object['none']);
echo json_encode([$array, $object->getArrayCopy()]), "\n";
$object['loud'] = new Loud('value'); unset($object['loud']); echo "gone\n";
$object['loud'] = new Loud('value'); $object->offsetUnset('loud'); echo "gone\n";
$logged = new LoggedArray; $logged->append(1); $logged->offsetSet('a', 2); echo json_encode($logged->getArrayCopy()), "\n";
$iterator = $object->getIterator(); echo get_class($iterator), ' ', $iterator->getFlags(), "\n";
foreach ($iterator as $key => $value) { if ($key === 'k') unset($object[3]); echo $key, '=>', $value, "\n"; }
show('end', fn() => [$iterator->valid(), $iterator->key(), $iterator->current()]);
$iterator->rewind(); $iterator->next(); show('second', fn() => [$iterator->valid(), $iterator->key(), $iterator->current()]);
class Own extends ArrayIterator { public function current(): mixed { return 'own ' . parent::current(); } }
$object = new ArrayObject([1, 2], ArrayObject::ARRAY_AS_PROPS, Own::class); foreach ($object as $value) echo $value, "\n";
echo $object->getIterator()->getFlags(), "\n";
$object = new ArrayObject([3, 1, 2]);
show('sorting', fn() => $object->uasort(function ($x, $y) use ($object) { $object->offsetUnset(0); return $x <=> $y; }));
show('bad key', fn() => $object->offsetUnset([]));
$item = 1; $shared = [&$item, 2]; $object = new ArrayObject($shared); $object->offsetSet(0, 9); echo $item, json_encode($object->getArrayCopy()), "\n";

$list = new SplQueue; show('list empty', fn() => [$list->isEmpty(), $list->count()]); show('list top', fn() => $list->top()); show('list bottom', fn() => $list->bottom());
$list[] = 'first'; $list[] = null; show('list', fn() => [$list->isEmpty(), $list->count(), $list->top(), $list->bottom()]);

--EXPECT--
SplMinHeap {"flags":0,"heap_elements":[-9223372036854775808,0,-1,1,3,9223372036854775807,1,3,2]}
[9,-9223372036854775808,-9223372036854775808,8,-1,-1,7,0,0,6,1,1,5,1,1,4,2,2,3,3,3,2,3,3,1,9223372036854775807,9223372036854775807]
{"flags":0,"heap_elements":[null,0,-9223372036854775808,1,"2",-1,1,3,2,3,2.5,9223372036854775807,[1]]}
[13,null,null,12,-9223372036854775808,-9223372036854775808,11,-1,-1,10,0,0,9,1,1,8,1,1,7,2,2,6,"2","2",5,2.5,2.5,4,3,3,3,3,3,2,9223372036854775807,9223372036854775807,1,[1],[1]]
[3,4,4,2,5,5,1,6,6]
SplMaxHeap {"flags":0,"heap_elements":[9223372036854775807,3,3,1,2,-9223372036854775808,-1,0,1]}
[9,9223372036854775807,9223372036854775807,8,3,3,7,3,3,6,2,2,5,1,1,4,1,1,3,0,0,2,-1,-1,1,-9223372036854775808,-9223372036854775808]
{"flags":0,"heap_elements":[[1],3,9223372036854775807,1,2.5,3,-1,0,1,"2",2,null,-9223372036854775808]}
[13,[1],[1],12,9223372036854775807,9223372036854775807,11,3,3,10,3,3,9,2.5,2.5,8,"2","2",7,2,2,6,1,1,5,1,1,4,null,null,3,0,0,2,-1,-1,1,-9223372036854775808,-9223372036854775808]
[3,6,6,2,5,5,1,4,4]
SplPriorityQueue top: {"data":"b","priority":2}
SplPriorityQueue current: {"data":"b","priority":2}
int(9)
bool(true)
int(8)
[9,{"data":"g","priority":[1,2]},{"data":"g","priority":[1,2]},8,{"data":"i","priority":"x"},{"data":"i","priority":"x"},7,{"data":"f","priority":"10"},{"data":"f","priority":"10"},6,{"data":"b","priority":2},{"data":"b","priority":2},5,{"data":"e","priority":2},{"data":"e","priority":2},4,{"data":"c","priority":2},{"data":"c","priority":2},3,{"data":"h","priority":1.5},{"data":"h","priority":1.5},2,{"data":"a","priority":1},{"data":"a","priority":1},1,{"data":"d","priority":1},{"data":"d","priority":1}]
2=>3
1=>3
0=>1
SplPriorityQueue empty top: "RuntimeException: Can't peek at an empty heap"
SplPriorityQueue empty current: null
SplPriorityQueue empty extract: "RuntimeException: Can't extract from an empty heap"
SplPriorityQueue state: [true,0,false,-1]
PlainQueue top: {"data":"b","priority":2}
PlainQueue current: {"data":"b","priority":2}
int(9)
bool(true)
int(8)
[9,{"data":"g","priority":[1,2]},{"data":"g","priority":[1,2]},8,{"data":"i","priority":"x"},{"data":"i","priority":"x"},7,{"data":"f","priority":"10"},{"data":"f","priority":"10"},6,{"data":"b","priority":2},{"data":"b","priority":2},5,{"data":"e","priority":2},{"data":"e","priority":2},4,{"data":"c","priority":2},{"data":"c","priority":2},3,{"data":"h","priority":1.5},{"data":"h","priority":1.5},2,{"data":"a","priority":1},{"data":"a","priority":1},1,{"data":"d","priority":1},{"data":"d","priority":1}]
2=>3
1=>3
0=>1
PlainQueue empty top: "RuntimeException: Can't peek at an empty heap"
PlainQueue empty current: null
PlainQueue empty extract: "RuntimeException: Can't extract from an empty heap"
PlainQueue state: [true,0,false,-1]
LowFirst top: {"data":"a","priority":1}
LowFirst current: {"data":"a","priority":1}
int(9)
bool(true)
int(8)
[9,{"data":"a","priority":1},{"data":"a","priority":1},8,{"data":"d","priority":1},{"data":"d","priority":1},7,{"data":"h","priority":1.5},{"data":"h","priority":1.5},6,{"data":"b","priority":2},{"data":"b","priority":2},5,{"data":"e","priority":2},{"data":"e","priority":2},4,{"data":"c","priority":2},{"data":"c","priority":2},3,{"data":"f","priority":"10"},{"data":"f","priority":"10"},2,{"data":"i","priority":"x"},{"data":"i","priority":"x"},1,{"data":"g","priority":[1,2]},{"data":"g","priority":[1,2]}]
2=>1
1=>3
0=>3
LowFirst empty top: "RuntimeException: Can't peek at an empty heap"
LowFirst empty current: null
LowFirst empty extract: "RuntimeException: Can't extract from an empty heap"
LowFirst state: [true,0,false,-1]
free high
between
mid
free low
after
free mid
free p9
copy left
free p8
free p7
free p5
free p2
free p1
free p4
free m9
free m4
free m2
all freed
1
1
== SplObjectStorage
missing: "UnexpectedValueException: Object not found"
missing exists: false
state: [2,2,["x"],true,true]
cursor: [1,true,"info"]
current: Loud
after unset: [true,1]
invalid: "RuntimeException: Called current() on invalid iterator"
wrong offset: "TypeError: SplObjectStorage::offsetExists(): Argument #1 ($object) must be of type object, string given"
wrong unset: "TypeError: SplObjectStorage::offsetUnset(): Argument #1 ($object) must be of type object, string given"
== HashStorage
hash
missing: "UnexpectedValueException: Object not found"
hash
missing exists: false
hash
hash
hash
hash
hash
hash
state: [1,1,["x"],true,true]
cursor: [1,false,null]
current: "RuntimeException: Called current() on invalid iterator"
hash
after unset: [false,0]
hash
hash
hash
invalid: "RuntimeException: Called current() on invalid iterator"
wrong offset: "TypeError: SplObjectStorage::offsetExists(): Argument #1 ($object) must be of type object, string given"
wrong unset: "TypeError: SplObjectStorage::offsetUnset(): Argument #1 ($object) must be of type object, string given"
== CountedStorage
missing: "UnexpectedValueException: Object not found"
exists
missing exists: false
exists
exists
state: [2,2,["x"],true,true]
cursor: [1,true,"info"]
current: Loud
after unset: [true,1]
invalid: "RuntimeException: Called current() on invalid iterator"
exists
wrong offset: "TypeError: SplObjectStorage::offsetExists(): Argument #1 ($object) must be of type object, string given"
wrong unset: "TypeError: SplObjectStorage::offsetUnset(): Argument #1 ($object) must be of type object, string given"
free info
replaced
free new info
free key
removed
free kept
unset
[[0,1],[1,2],[2,4],[3,5]]
[[0,2],[1,4],[2,5]]
[[0,2],[1,4]]
[[0,2],[1,4]]
[{"0":1,"1":2,"k":3},{"k":5,"2":4,"3":6}]
free value
gone
free value
gone
set
set
{"0":1,"a":2}
ArrayIterator 0
k=>5
2=>4
end: [false,null,null]
second: [true,2,4]
own 1
own 2
2
sorting: "Error: Modification of ArrayObject during sorting is prohibited"
bad key: "TypeError: Cannot unset offset of type array on ArrayObject"
1[9,2]
list empty: [true,0]
list top: "RuntimeException: Can't peek at an empty datastructure"
list bottom: "RuntimeException: Can't peek at an empty datastructure"
list: [false,2,null,"first"]
free b
free a
