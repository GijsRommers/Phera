--TEST--
Arguments that a function only reads keep their value and are destroyed on time
--FILE--
<?php
class Item {
    public $n = 1;
    public $other;
    public function __construct(public string $id) {}
}
class Loud extends Item {
    public function __destruct() { echo "~{$this->id} "; }
}
class Calls {
    public $kept;
    public array $list = [];
    public function nothing($x) {}
    public function same($x) { return $x; }
    public function number(Item $x) { return $x->n; }
    public function through(Item $x) { return $this->number($x); }
    public function sameThrough($x) { return $this->same($x); }
    public function keep($x) { $this->kept = $x; }
    public function push($x) { $this->list[] = $x; }
    public function replace($x) { $x = null; return 1; }
    public function link(Item $x, Item $y) { $x->other = $y; $y->n = $x->n + 1; $x->other = null; return $y; }
    public function both(Item $x, $y, $i) { $y = $i; return $x->n + $y; }
    public function name(string $s, $i) { return $s; }
    public function first(array $a) { return $a[0]; }
    public function hold(array $a) { $this->list = $a; $this->list[] = 9; return 1; }
    public function down(Item $x, $n) { if ($n == 0) { return $x; } return $this->down($x, $n - 1); }
    // At one round these do what only the interpreter does.
    public function late(Item $x, string $s, array $a, $i) {
        if ($i == 40) { echo $x->id, $s, count($a), count(func_get_args()), get_debug_type($x), "\n"; }
        return $x->n;
    }
    public function lateBelow(Item $x, string $s, array $a, $i) { return $this->late($x, $s, $a, $i) + $x->n; }
    public function fails(Item $x, array $a, $i) {
        if ($i == 45) { throw new Exception("at $i"); }
        return $x->n;
    }
    public function failsBelow(Item $x, array $a, $i) { return $this->fails($x, $a, $i); }
    public function traced(Item $x, $i) {
        if ($i == 40) {
            foreach (debug_backtrace() as $frame) {
                echo $frame['function'], '(', implode(',', array_map('get_debug_type', $frame['args'])), ') ';
            }
            echo "\n";
        }
    }
    public function tracedBelow(Item $x, $i) { $this->traced($x, $i); }
    public function reference($x, $i) {
        if ($i == 40) { $r = &$x; $r = 'changed'; return $x; }
        return $x;
    }
}
function reads(Calls $c, $item, $text, $list) {
    $sum = 0;
    for ($i = 0; $i < 50; $i++) {
        $c->nothing($item); $c->nothing($text); $c->nothing($list);
        $sum += $c->number($item) + $c->through($item) + $c->both($item, $list, $i) + $c->first($list);
    }
    return $sum;
}
function results(Calls $c, $item, $text, $list) {
    $sum = 0;
    for ($i = 0; $i < 50; $i++) {
        $a = $c->same($item); $a->n = 2; $a = $c->sameThrough($item); $a = null;
        $b = $c->same($list); $b[] = 4; $b = $c->sameThrough($list); $b[] = 5;
        $s = $c->name($text, $i); $s .= 'x';
        $d = $c->down($item, 3); $sum += $d->n; $d = null;
        $e = $c->link($item, $c->same($item)); $sum += $e->n; $e->n = 2;
    }
    return [$sum, $list, $b, $text, $s];
}
function stores(Calls $c, $item, $list) {
    $sum = 0;
    for ($i = 0; $i < 50; $i++) {
        $c->keep($item); $c->keep(null); $c->push($item); $c->push($list);
        $sum += $c->hold($list) + $c->replace($item) + $c->number($item);
    }
    return [$sum, $list];
}
function late(Calls $c, $item, $text, $list) {
    $sum = 0;
    for ($i = 0; $i < 50; $i++) { $sum += $c->late($item, $text, $list, $i) + $c->lateBelow($item, $text, $list, $i); }
    return [$sum, $item->id, $text, $list];
}
function fails(Calls $c, $item, $list) {
    for ($i = 0; $i < 50; $i++) { $c->failsBelow($item, $list, $i); }
}
function traced(Calls $c, $item) {
    for ($i = 0; $i < 50; $i++) { $c->tracedBelow($item, $i); }
    return $item->id;
}
function reference(Calls $c, $text) {
    for ($i = 0; $i < 50; $i++) { $c->reference($text, $i); }
    return $text;
}
function destroyed(Calls $c) {
    for ($i = 0; $i < 8; $i++) {
        $x = new Loud("a$i"); $c->nothing($x); $c->nothing($c->same($x));
        $x = $c->sameThrough(new Loud("b$i")); $c->number($x); $x = $c->same($x);
    }
    return 'left';
}
foreach (['Item', 'Loud'] as $class) {
    $c = new Calls; $item = new $class('i'); $text = str_repeat('ab', 2); $list = [1, 2, 3];
    echo $class, "\n", reads($c, $item, $text, $list), "\n";
    echo json_encode(results($c, $item, $text, $list)), "\n";
    echo json_encode(stores($c, $item, $list)), "\n";
    echo json_encode(late($c, $item, $text, $list)), "\n";
    try { fails($c, $item, $list); } catch (Exception $e) { echo $e->getMessage(), "\n", $e->getTraceAsString(), "\n"; }
    echo traced($c, $item), ' ', reference($c, $text), "\n";
    echo destroyed($c), "\n";
    $c = $e = null; $seen = WeakReference::create($item); $item = null; var_dump($seen->get());
}
?>
--EXPECTF--
Item
1425
[250,[1,2,3],[1,2,3,5],"abab","ababx"]
[200,[1,2,3]]
iabab34Item
iabab34Item
[300,"i","abab",[1,2,3]]
at 45
#0 %s(37): Calls->fails(Object(Item), Array, 45)
#1 %s(85): Calls->failsBelow(Object(Item), Array, 45)
#2 %s(108): fails(Object(Calls), Object(Item), Array)
#3 {main}
traced(Item,int) tracedBelow(Item,int) traced(Calls,Item) 
i abab
~a0 ~b0 ~a1 ~b1 ~a2 ~b2 ~a3 ~b3 ~a4 ~b4 ~a5 ~b5 ~a6 ~b6 ~a7 ~b7 left
NULL
Loud
1425
[250,[1,2,3],[1,2,3,5],"abab","ababx"]
[200,[1,2,3]]
iabab34Loud
iabab34Loud
[300,"i","abab",[1,2,3]]
at 45
#0 %s(37): Calls->fails(Object(Loud), Array, 45)
#1 %s(85): Calls->failsBelow(Object(Loud), Array, 45)
#2 %s(108): fails(Object(Calls), Object(Loud), Array)
#3 {main}
traced(Loud,int) tracedBelow(Loud,int) traced(Calls,Loud) 
i abab
~a0 ~b0 ~a1 ~b1 ~a2 ~b2 ~a3 ~b3 ~a4 ~b4 ~a5 ~b5 ~a6 ~b6 ~a7 ~b7 left
~i NULL
