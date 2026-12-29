<?php
// The VM must complete every declaration before entering the return suffix.
var_dump(require __DIR__ . '/one.php', require __DIR__ . '/two.php');

class Meter {
    public int $n = 0;
    public array $history = [];
    function tick($peer) {
        ++$this->n;
        $peer->last = $this->n;
        $this->history[] = $peer->last;
        return $peer->last;
    }
}
class Peer { public int $last = 0; }
class Reverse extends Meter {
    function tick($peer) {
        --$this->n;
        $peer->last = $this->n;
        $this->history[] = $peer->last;
        return $peer->last;
    }
}
class Backwards {
    public int $x = 0;
    function step() { return --$this->x; }
}
function countDown($o) {
    $s = 0;
    for ($i = 0; $i < 155000; ++$i) { $s += $o->step(); }
    echo $s, '/', $o->x, "\n";
}
function collectTicks($m, $peer, $limit, $s = 0) {
    for ($i = 0; $i < $limit; ++$i) { $s += $m->tick($peer); }
    echo $s, '/', $m->n, '/', $peer->last, '/', count($m->history), '/',
        $m->history[0], '/', $m->history[$limit - 1], "\n";
}
countDown(new Backwards);
$m = new Meter;
$b = new Peer;
collectTicks($m, $b, 190000);
collectTicks(new Reverse, $b, 150000);
$original = $m->history;
$m->history = [];
$ref =& $m->n;
collectTicks($m, $b, 80000);
echo $ref, '/', $original[189999], "\n";
$m = new Meter;
$alias =& $b->last;
$history =& $m->history;
collectTicks($m, $b, 80000);
echo $alias, '/', $history[79999], "\n";
$m = new Meter;
$m->history = [0 => 78];
$before = $m->history;
collectTicks($m, new Peer, 160000, PHP_INT_MAX - 10000000000);
var_dump($before);
$m = new Meter;
$m->n = PHP_INT_MAX - 150000;
try { collectTicks($m, new Peer, 165000); }
catch (Throwable $e) {
    echo get_class($e), '/', $e->getMessage(), '/', $e->getTrace()[0]['function'], '/', count($m->history), "\n";
}
$m = new Meter;
$m->history = [PHP_INT_MAX - 150000 => 8];
try { collectTicks($m, new Peer, 165000); }
catch (Throwable $e) {
    echo get_class($e), '/', $e->getMessage(), '/', $m->n, '/', count($m->history), "\n";
}
class Watch {
    function __destruct() { echo "drop\n"; }
}
class Untyped { public $last; }
$peer = new Untyped;
$peer->last = new Watch;
collectTicks(new Meter, $peer, 74000);
class CallbackPeer {
    public $calls = 0;
    function __set($name, $value) {
        ++$this->calls;
        if ($value === 95000) { throw new Exception("in setter"); }
    }
    function __get($name) { return $this->calls; }
}
$peer = new CallbackPeer;
try { collectTicks(new Meter, $peer, 100000); }
catch (Throwable $e) { echo $e->getMessage(), '/', $peer->calls, "\n"; }
function writePeer($p, $n) { $p->last = $n; }
function replaceKey($a, $k, $v) { $a[$k] = $v; return $a; }
$peer = new Peer;
writePeer($peer, 51);
$xs = ['k' => 1];
var_dump($peer->last, replaceKey($xs, 'k', 88), $xs);
try { writePeer($peer, []); }
catch (Throwable $e) { echo get_class($e), '/', $e->getMessage(), '/', $peer->last, "\n"; }
set_error_handler(function ($level, $message) {
    echo $level, '/', $message, "\n";
    return true;
});
function missingInput($o) { $o->last = $missing; }
missingInput(new Untyped);
restore_error_handler();
