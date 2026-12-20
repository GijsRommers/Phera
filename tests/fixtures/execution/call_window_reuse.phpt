--TEST--
Call windows preserve late declines, typed arguments, reference output and release order
--FILE--
<?php
declare(strict_types=1);
namespace WindowProbe;

class Handler {
    public function collect(array $items, int $n, float $weight, string $suffix = '!') {
        $items[] = $n;
        echo json_encode([$items, $weight, $suffix, func_num_args()]), "\n";
    }
    public function plain($one, $two, $three) {
        echo "$one,$two,$three\n";
    }
}
class Writer {
    public function plain($one, &$two, $three) {
        $two .= $three;
        echo "$one,$two\n";
    }
}
class Token {
    public function __construct(public string $name) {}
    public function __destruct() { echo "drop $this->name\n"; }
}
function dispatch($target, $arg) {
    $items = ['x'];
    try {
        $target->collect($items, $arg, 2.5);
    } catch (\TypeError $e) {
        echo explode(", called in ", $e->getMessage())[0], "\n";
    }
    echo count($items), "\n";
}
function callPlain($target, $first, &$second) {
    $target->plain($first, $second, '!');
}
function text($s, $i, $length) {
    echo \substr($s, $i, $length), ':', substr(strtoupper($s), $i, $length), "\n";
}
$h = new Handler;
foreach ([1, 2, 'bad', 3, PHP_INT_MAX] as $v) dispatch($h, $v);
$h->collect([0], 3, 5, 'wide');
(new Handler)->collect([1], 4, 6, 'taken');
$b = 'alias';
foreach ([$h, $h, new Writer, $h] as $target) callPlain($target, 'one', $b);
echo "$b\n";
$i = -3;
$alias =& $i;
text('abcd', $i, 2);
text('abcd', PHP_INT_MAX, 1);
try { text('abcd', 'x', 2); }
catch (\TypeError $e) { echo explode(", called in ", $e->getMessage())[0], "\n"; }
set_error_handler(function ($level, $message) {
    echo "warning: $message\n";
    return true;
});
$m = ['old'];
$alias =& $m;
for ($n = 0; $n < 2; ++$n) {
    $copy = $m;
    preg_match('/([a-z]+)/', strtolower('Foo'), $m);
    echo json_encode([$copy, $alias]), "\n";
}
preg_match('/[/', 'invalid', $m);
echo json_encode($alias), "\n";
restore_error_handler();
function release() {
    $value = new Token('result');
    $value = array_search('needle', [new Token('argument'), 'needle'], true);
    echo "after $value\n";
}
release();
--EXPECT--
[["x",1],2.5,"!",3]
1
[["x",2],2.5,"!",3]
1
WindowProbe\Handler::collect(): Argument #2 ($n) must be of type int, string given
1
[["x",3],2.5,"!",3]
1
[["x",9223372036854775807],2.5,"!",3]
1
[[0,3],5,"wide",4]
[[1,4],6,"taken",4]
one,alias,!
one,alias,!
one,alias!
one,alias!,!
alias!
bc:BC
:
substr(): Argument #2 ($offset) must be of type int, string given
[["old"],["foo","foo"]]
[["foo","foo"],["foo","foo"]]
warning: preg_match(): Compilation failed: missing terminating ] for character class at offset 1
["foo","foo"]
drop argument
drop result
after 1
