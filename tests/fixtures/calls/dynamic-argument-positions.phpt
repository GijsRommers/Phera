--TEST--
Named arguments rebind at one dynamic call site across parameter order, defaults, references and variadics
--FILE--
<?php
function first($left, $right = 7, $a = 1, $b = 2, $c = 3) { echo "$left $right\n"; }
function reversed($right, &$left, $a = 1, $b = 2, $c = 3) { echo "$right $left\n"; $left++; }
function neither($a, $b) {}
function extras(...$xs) { echo json_encode([$xs,func_num_args(),func_get_args()]), "\n"; }
function need($left, $mandatory, $right = 4) {}
function take($item, ...$args) {
    $tr = debug_backtrace()[0]["args"];
    echo json_encode([$tr, $args, func_num_args(), func_get_args()]), "\n";
}
class Magic {
    function __call($method, $args) { echo $method, ' ', json_encode($args), "\n"; }
}
function mark($n) { echo "mark $n\n"; return $n; }
function run() {
    $i = 10;
    foreach (['first', 'reversed', 'extras', 'first', 'neither', 'need', [new Magic, 'test'], 'reversed'] as $f) {
        try { $f(right:mark(2), left:$i); }
        catch (Error $e) { echo $e->getMessage(), "\n"; }
    }
    echo "end $i\n";
    foreach (['first', 'extras'] as $f) {
        try { $f(...['left' => 3], left:mark(1), right:mark(4)); }
        catch (Error $e) { echo $e->getMessage(), "\n"; }
    }
    $a = 1; $b = 2;
    extras(left:$a, right:$b);
    extras($b, left:$a, right:$b);
    extras(a:$a, b:$a, c:$a, d:$a, e:$a);
    $a = 10; $b = 11;
    take($a, second:$a, third:$b);
    take($a, $b, second:$a, third:$b);
}
run();
?>
--EXPECT--
mark 2
10 2
mark 2
2 10
mark 2
[{"right":2,"left":11},0,[]]
mark 2
11 2
mark 2
Unknown named parameter $right
mark 2
need(): Argument #2 ($mandatory) not passed
mark 2
test {"right":2,"left":11}
mark 2
2 11
end 12
mark 1
Named parameter $left overwrites previous argument
mark 1
Named parameter $left overwrites previous argument
[{"left":1,"right":2},0,[]]
[{"0":2,"left":1,"right":2},1,[2]]
[{"a":1,"b":1,"c":1,"d":1,"e":1},0,[]]
[{"0":10,"second":10,"third":11},{"second":10,"third":11},1,[10]]
[{"0":10,"1":11,"second":10,"third":11},{"0":11,"second":10,"third":11},2,[10,11]]
