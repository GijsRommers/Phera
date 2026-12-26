--TEST--
A call that lacks an argument shows the others in its trace
--FILE--
<?php
function rest($a, ...$rest) {}
function plain($a, $b, $c = 3) {}
function typed(int $a, int ...$rest) {}
class Shape {
    function __construct($a, ...$rest) {}
    function __call($name, $arguments) { plain(...$arguments); }
}
$calls = [
    fn() => rest(...['zz' => 1]),
    fn() => rest(...['zz' => 1, 'yy' => [2]]),
    fn() => rest(),
    fn() => plain(1),
    fn() => plain(1, c: 5),
    fn() => plain(c: 5),
    fn() => plain(b: 5),
    fn() => typed(...['b' => 1]),
    fn() => typed('x', 1, 2),
    fn() => typed(1, 2, 'x'),
    fn() => new Shape(...['k' => 'v']),
    fn() => (new Shape(1))->nothing(7),
];
foreach ($calls as $call) {
    try {
        $call();
        echo "no error\n";
    } catch (Error $error) {
        echo preg_replace('/, called in.*| passed in .* expected/', '', $error->getMessage()), "\n";
        $frame = $error->getTrace()[0];
        echo '  ', $frame['function'], ' ', json_encode($frame['args'] ?? null), "\n";
        echo '  ', preg_replace('/^#0 .*?: /', '', explode("\n", $error->getTraceAsString())[0]), "\n";
    }
}
--EXPECT--
Too few arguments to function rest(), 0
  rest {"zz":1}
  rest(zz: 1)
Too few arguments to function rest(), 0
  rest {"zz":1,"yy":[2]}
  rest(zz: 1, yy: Array)
Too few arguments to function rest(), 0
  rest []
  rest()
Too few arguments to function plain(), 1
  plain [1]
  plain(1)
plain(): Argument #2 ($b) not passed
  plain [1,null,5]
  plain(1, NULL, 5)
plain(): Argument #1 ($a) not passed
  plain [null,null,5]
  plain(NULL, NULL, 5)
plain(): Argument #1 ($a) not passed
  plain [null,5]
  plain(NULL, 5)
Too few arguments to function typed(), 0
  typed {"b":1}
  typed(b: 1)
typed(): Argument #1 ($a) must be of type int, string given
  typed ["x",1,2]
  typed('x', 1, 2)
typed(): Argument #3 must be of type int, string given
  typed [1,2,"x"]
  typed(1, 2, 'x')
Too few arguments to function Shape::__construct(), 0
  __construct {"k":"v"}
  Shape->__construct(k: 'v')
Too few arguments to function plain(), 1
  plain [7]
  plain(7)
