<?php
// A site that changes between classes writes its cell more often than a request remembers.
namespace App;

class A { public $x = 1; public $list = []; public function __get($n) { return "A$n"; } }
class B { public $y = 1; public $x = 2; public function __get($n) { return "B$n"; } }
class Loop
{
    public function run(array $objects, int $times)
    {
        $sum = 0; $length = 0;
        for ($i = 0; $i < $times; $i++) {
            $object = $objects[$i % 2];
            $sum += $object->x;
            $object->x = $i % 7;
            $length += strlen($object->gone);
        }
        return "$sum $length " . label($times);
    }
}
$loop = new Loop;
$objects = [new A, new B];
\Phera\snapshot();
$n = (int) $_GET['n'];
if ($n === 2) {
    eval('namespace App; function label($x) { return "own $x"; } function strlen($x) { return 10; }');
} else {
    eval('function label($x) { return "global $x"; }');
}
if ($n === 3) {
    $objects[1] = eval('return new class { public $first; public $x = 3; public $gone = "abc"; };');
}
echo $loop->run($objects, $n === 0 ? 10 : 90000), "\n", $loop->run([$objects[1], $objects[0]], 3), "\n";
