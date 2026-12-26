<?php
// n <= 9
class Key { public $n = 0; function __construct(public $id) {} }
class Loud extends Key { function __destruct() { echo '~', $this->id; } }
function forget($set) { $last = $GLOBALS['keys'][4]; unset($GLOBALS['keys'][4], $set[$last]); }
$keys = []; $map = new WeakMap; $other = new WeakMap;
for ($i = 0; $i < 6; $i++) { $keys[$i] = $i == 5 ? new Loud($i) : new Key($i); if ($i < 5) $map[$keys[$i]] = ['id' => $i]; if ($i % 2) $other[$keys[$i]] = $keys[0]; }
$weak = array_map(fn($k) => WeakReference::create($k), $keys);
$mapRef = WeakReference::create($map);
$list = new ArrayObject(['a' => $keys[1], 'b' => [1, [$keys[2]]]]);
$plain = new ArrayObject(['hits' => 0]);
$walk = $list->getIterator();
$props = new ArrayObject($keys[3]);
$set = new SplObjectStorage; $set[$keys[1]] = 'one'; $set[$keys[4]] = [$keys[0]];
$queue = new SplQueue; $queue[] = $keys[2]; $queue[] = 'x';
$heap = new SplMinHeap; $heap->insert(3); $heap->insert(1);
$ranked = new SplPriorityQueue; $ranked->insert($keys[1], 2); $ranked->insert('low', 1);
$fixed = SplFixedArray::fromArray([$keys[3], 2, null]);
Phera\snapshot();
$n = $_GET['n'];
switch ($n) {
    case 1: $n .= isset($map[$keys[3]]) . $map[$keys[4]]['id'] . count($other) . $plain['hits'] . isset($set[$keys[2]]); break;   // only reads
    case 2: $keys[1]->n = 5; $map[$keys[2]] = 'new'; break;         // keys change, the map does not
    case 3: unset($map[$keys[0]]); $map[new Key(9)] = 'gone'; $late = new Key(10); $map[$late] = 'late'; break;
    case 4: unset($keys[5]); forget($set); break;                   // keys die, one with a destructor
    case 5: $list['a'] = 'other'; $plain['hits']++; $walk->next(); $props['n'] = 7; break;
    case 6: $queue->dequeue(); $heap->extract(); $ranked->extract(); $fixed[1] = 'two'; $fixed[2] = $keys[0]; break;
    case 7: $map = null; $keys[0] = null; break;                    // the map dies, its keys live
    case 8: $list = $set = $queue = $fixed = $ranked = null; $keys = [$keys[3]]; break;
    case 9: foreach ($map as $k => $v) { if ($k->id == 2) { $kept = $v; break; } } $list['b'][1][] = 'deep'; $clone = clone $map; $clone[$keys[1]] = 'clone'; break;
}
$show = function ($v) use (&$show) {
    if (is_array($v)) return '[' . implode(',', array_map($show, $v)) . ']';
    return is_object($v) ? get_class($v) . '#' . spl_object_id($v) . ':' . ($v->id ?? '') . ':' . ($v->n ?? '') : var_export($v, true);
};
echo "request $n", PHP_EOL;
// Walking a map changes it, so the first two requests only look things up.
if ($n < 1 || $_GET['n'] == 1) {
    foreach ($keys as $k) echo $show($k), $show($map[$k] ?? null), $show($other[$k] ?? null), ' ';
    foreach ($weak as $i => $w) echo $w->get() === $keys[$i] ? '=' : '!';
    echo $mapRef->get() === $map ? 'same' : 'other', $show($plain['hits']), count($set), count($queue), count($heap), $show($fixed[0]), PHP_EOL;
    exit;
}
foreach (['map' => $map, 'other' => $other, 'clone' => $clone ?? null] as $name => $m) {
    echo $name, ' ', $m ? count($m) : '-', ': ';
    foreach ($m ?? [] as $k => $v) echo $show($k), '=>', $show($v), ' ';
    echo PHP_EOL;
}
foreach ($weak as $i => $w) { $o = $w->get(); echo $o ? $show($o) : 'dead', $o && $map && isset($map[$o]) ? '+' : '-', isset($keys[$i]) && $keys[$i] === $o ? '=' : '', ' '; }
unset($o);
echo $mapRef->get() === $map ? 'same' : 'other', PHP_EOL;
foreach ([$list, $plain, $walk, $props] as $a) echo $a ? $show($a->getArrayCopy()) : '-', ' ';
echo $walk->key(), PHP_EOL;
foreach ($set ?? [] as $i => $o) echo $i, $show($o), $show($set[$o]), ' ';
foreach ([$queue, $fixed] as $l) foreach ($l ?? [] as $v) echo $show($v), ' ';
echo count($heap), $heap->top(), ' ', $ranked ? $show($ranked->top()) . count($ranked) : '-', PHP_EOL;
