--TEST--
Generators that go on without a frame while a destructor is due
--FILE--
<?php
// Generators go on without a frame while objects with a destructor live.
class Lock {
    public function __construct(public string $name) {}
    public function __destruct() { echo "~{$this->name} "; }
}
function numbers(int $n) { for ($i = 0; $i < $n; $i++) yield $i; }
function assigned(array $locks) {
    $last = null;
    foreach ($locks as $key => $name) {
        $last = new Lock($name);
        yield $key;
        $last = $key;
        yield $last;
    }
}
function elements() { foreach (['a', 'b', 'c'] as $name) yield $name => new Lock($name); }
function held(array $items) { foreach ($items as $k => $v) yield $k => $v; }
function sums() {
    $all = [0];
    while (true) {
        $more = yield count($all);
        if ($more === null) return $all;
        $all += $more;
        $more = 1;
    }
}
function received() { $n = 0; while (true) { $x = yield $n; $n++; } }
function discards() { $n = 0; while (true) { yield $n; $n++; } }
function indexed(array $rows) { for ($i = 0; $i < count($rows); $i++) { $row = $rows[$i]; yield $row; } }

$kept = new Lock('kept');
foreach (numbers(4) as $n) echo $n, ' ';
echo "\n";
foreach (assigned(['x', 'y']) as $step) echo $step, ' ';
echo "\n";
foreach (elements() as $name => $lock) echo $name, ' ';
echo "| ";
unset($lock);
echo "\n";
foreach (elements() as $name => $_) { $_ = null; echo $name, ' '; }
echo "\n";
$items = [new Lock('i1'), new Lock('i2'), [new Lock('i3')]];
$g = held($items);
unset($items);
foreach ($g as $k => $v) { echo $k, ' '; }
unset($g);
echo "| ";
unset($v);
echo "\n";
$g = sums();
$g->current();
echo $g->send([new Lock('dropped')]), ' ', $g->send([1 => new Lock('stays')]), ' ', $g->send([1 => new Lock('again'), 2 => 5]), ' ';
$g->next();
echo count($g->getReturn()), ' ';
unset($g);
echo "\n";
$g = received();
$g->current();
for ($i = 0; $i < 3; $i++) echo $g->send(new Lock("r$i")), ' ';
$g->next();
echo $g->current(), ' ';
unset($g);
echo "\n";
$g = discards();
$g->current();
for ($i = 0; $i < 3; $i++) echo $g->send(new Lock("d$i")), ' ';
unset($g);
echo "\n";
foreach (indexed([[new Lock('row0')], [new Lock('row1')], [2]]) as $row) echo count($row), ' ';
echo "\n";
class Thrower { public function __destruct() { throw new Exception('from destructor'); } }
function throwing() { $t = 0; for ($i = 0; $i < 3; $i++) { $t = $i === 1 ? new Thrower : $i; yield $i; } }
try { foreach (throwing() as $v) echo $v, ' '; } catch (Exception $e) { echo $e->getMessage(), ' ', count($e->getTrace()), ' ', $e->getTrace()[1]['function'] ?? '-'; }
echo "\nend ";
--EXPECT--
0 1 2 3 
0 ~x 0 1 ~y 1 
a ~a b ~b c | ~c 
a ~a b ~b c ~c 
0 1 2 ~i1 ~i2 | ~i3 
~dropped 1 2 ~again 3 3 ~stays 
1 ~r0 2 ~r1 3 ~r2 4 
~d0 1 ~d1 2 ~d2 3 
1 1 1 ~row0 ~row1 
0 1 from destructor 2 throwing
end ~kept
