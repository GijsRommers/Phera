--TEST--
Nested method calls preserve wrapper scope, argument order, types and exception frames
--FILE--
<?php
class Arithmetic {
    function apply(int $a, int $b): int { return $this->calc($a, $b); }
    function calc(int $a, int $b): int { return $a - $b; }
    function reversed(int $a, int $b): int { return $this->calc($b, $a); }
}
class Product extends Arithmetic {
    function calc(int $a, int $b): int { return $a * $b; }
}
class PrivateBase {
    private function calc(int $a, int $b): int { return $a + $b; }
    function apply(int $a, int $b): int { return $this->calc($a, $b); }
}
class Shadow extends PrivateBase {
    public function calc(int $a, int $b): int { return $a - $b; }
}
function invoke($obj, $a, $b) { return $obj->apply($a, $b); }
$a = new Arithmetic;
$p = new Product;
$s = new Shadow;
for ($i = 0; $i < 3; ++$i) {
    echo invoke($a, 6, 2), " ", invoke($p, 6, 2), " ", invoke($s, 6, 2), "\n";
}
echo $a->reversed(6, 2), " ", invoke($p, "6", "2"), "\n";

class Checked {
    function mod(int $a, int $b): int { return $a % $b; }
    function remainder(int $a, int $b): int { return $this->mod($a, $b); }
    function add(int $a, int $b) { return $a + $b; }
    function sum(int $a, int $b) { return $this->add($a, $b); }
}
$c = new Checked;
foreach ([2, 2, 0, 3] as $n) {
    try {
        echo $c->remainder(5, $n), "\n";
    } catch (DivisionByZeroError $e) {
        echo implode(',', array_column($e->getTrace(), 'function')), "\n";
    }
}
foreach ([1, 2, PHP_INT_MAX] as $n) {
    echo gettype($c->sum($n, 1)), "\n";
}
class RefOperation {
    function calc(int &$a, int $b): int { return $a += $b; }
    function apply(int &$a, int $b): int { return $this->calc($a, $b); }
}
$n = 5;
$r = new RefOperation;
for ($i = 0; $i < 4; ++$i) $r->apply($n, 3);
echo $n, "\n";
function repeat($obj) {
    $sum = 0;
    for ($i = 0; $i < 70000; ++$i) $sum += $obj->apply($i, 1);
    return $sum;
}
echo repeat($a), "\n";

class Store {
    private string $name = 'abc';
    function read(): string { return $this->name; }
    function get(): string { return $this->read(); }
    function length(string $text): int { return strlen($text); }
    function measure(string $text): int { return $this->length($text); }
    function size(array $items): int { return count($items); }
    function total(array $items): int { return $this->size($items); }
    function wrong(): int { return $this->read(); }
    function &alias() { return $this->name; }
}
$obj = new Store;
for ($i = 0; $i < 4; ++$i) {
    $text = $obj->get();
    echo $text, ' ', $obj->measure($text . '!'), ' ', $obj->total([$text, $i]), "\n";
    if ($i === 1) {
        $ref =& $obj->alias();
        $ref = 'rebound';
    }
}
foreach (['a', 'b', []] as $text) {
    try {
        echo $obj->measure($text), "\n";
    } catch (TypeError $e) {
        echo implode(',', array_column($e->getTrace(), 'function')), "\n";
    }
}
try {
    $obj->wrong();
} catch (TypeError $e) {
    echo implode(',', array_column($e->getTrace(), 'function')), "\n";
}

class Reduce {
    function fold(int $a, int $b, int $c = 5): int { return $a - $b - $c; }
    function pair(int $a, int $b): int { return $this->fold($a, $b); }
    function group(int $a, int $b, int $c): int { return $a - ($b - $c); }
    function skip(int $a, int $b, int $c): int { return $a + $a + $c; }
    function divide(int $a, int $b, int $c): int { return $a % $b % $c; }
}
$reduce = new Reduce;
for ($i = 0; $i < 3; ++$i) {
    echo $reduce->pair(10, 4), ' ', $reduce->fold(10, 4, 3), ' ',
         $reduce->group(10, 4, 3), ' ', $reduce->skip(10, 4, 3), "\n";
}
foreach ([3, 3, 0] as $last) {
    try { echo $reduce->divide(20, 7, $last), "\n"; }
    catch (DivisionByZeroError $e) { echo $e->getMessage(), "\n"; }
}

class Pricing {
    function amount(int $low, int $high, int $rate = 3, int $fee = 4) {
        return ($high - $low) * $rate + $fee;
    }
    function quote(int $low, int $high) { return $this->amount($low, $high); }
}
$price = new Pricing;
for ($i = 1; $i <= 3; ++$i) {
    echo $price->quote($i, 12), " ", $price->amount($i, 12, 5), " ",
        $price->amount($i, 12, 5, -1), "\n";
}

class Sizes {
    function items($in) { return count($in); }
    function check($in) { return $this->items($in); }
    function kind(float $in) { return gettype($in); }
    function lower(string $in): string { return strtolower($in); }
}
class Watch implements Countable {
    function count(): int {
        echo implode(',', array_column(debug_backtrace(), 'function')), "\n";
        return 12;
    }
}
$sizes = new Sizes;
foreach ([[], [1,2], [1], new Watch] as $input) {
    echo $sizes->items($input), ' ', $sizes->check($input), "\n";
}
foreach ([3.5, 1.0, 3] as $v) echo $sizes->kind($v), "\n";
foreach (["Ab", "X\0Y", "normal"] as $v) echo bin2hex($sizes->lower($v)), "\n";
--EXPECT--
4 12 8
4 12 8
4 12 8
-4 12
1
1
mod,remainder
2
integer
integer
double
17
2449895000
abc 4 2
abc 4 2
rebound 8 2
rebound 8 2
1
1
measure
wrong
1 3 9 23
1 3 9 23
1 3 9 23
0
0
Modulo by zero
37 59 54
34 54 49
31 49 44
0 0
2 2
1 1
count,items
12 count,items,check
12
double
double
double
6162
780079
6e6f726d616c
