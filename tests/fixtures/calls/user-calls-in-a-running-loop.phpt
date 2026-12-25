--TEST--
Calls of functions, static methods and methods from a loop that runs in Tier 2: arguments, types, classes, errors and traces
--FILE--
<?php
$shapes = <<<'PHP'
class A { public $v = 2; function name() { return static::class; } }
class B extends A {}
function f0() { global $count; $count++; return $count; }
function f1($a) { if ($a === 'x') { return 'early'; } return $a; }
function f3($a, $b, $c) { $d = $a; $a = $c; $c = $d; return "$a-$b-$c"; }
function typed(int $x): int { if ($x == 7) { return 'x7'; } return $x; }
function texts(string $x): string { $y = $x; return $y . '!'; }
function real(float $x): float { if ($x < 0) { return -1; } return $x / 2; }
function flag(bool $x): bool { if ($x) { return false; } return true; }
function either(int|string|null $x): int|string|null { $y = $x; return $y; }
function whole(int|float $x): int|float { $y = $x; return $y; }
function who(A $a): string { $b = $a; return $b->name(); }
function maybe(?A $a, $else) { if ($a === null) { return $else; } return $a; }
function lists(array $x): array { $x[] = 1; return $x; }
function none($x): void { if ($x) { return; } }
function after($a, $b = 5, $c = 'literal', $d = [1, 'two']) { $e = $b; return [$a, $e, $c, $d]; }
function constant($a, $b = PHP_INT_SIZE, $c = new A) { $e = $b; return [$a, $e, $c->v]; }
function by_reference(&$x, $by) { $x = $x + $by; return $x; }
function rest($a, ...$more) { $b = $more; return [$a, $b]; }
function extra($a) { $b = func_get_args(); return count($b); }
function fib($n) { if ($n < 2) { return $n; } return fib($n - 1) + fib($n - 2); }
function down($n) { if ($n === 0) { return 0; } return 1 + down($n - 1); }
function trace($a, $b) { $c = $a; if ($c > 290) { return trail(new Exception); } return $b; }
function through($a) { $b = $a + 1; return trace($b, 'given'); }
function fails($a) { $b = $a; if ($b > 280) { throw new LogicException("at $b"); } return $b; }
function catches($a) { try { return fails($a); } catch (LogicException $e) { return $e->getMessage() . trail($e); } finally { $a = 0; } }
function trail($e) { $r = ''; foreach ($e->getTrace() as $t) { if (str_starts_with($t['function'], 'run')) { break; }
    $r .= ' < ' . ($t['class'] ?? '') . ($t['type'] ?? '') . $t['function'] . json_encode($t['args'] ?? null) . ':' . $t['line']; } return $r; }
abstract class Base {
    protected $n = 1; static $made = 0;
    static function add($a, $b) { if ($a < 0) { return -$b; } return $a + $b; }
    static function typed(int $x, float $y = 1.5): float { $z = $x; return $z + $y; }
    static function called($x) { $y = $x; return static::class . $y; }
    static function make($x) { $o = new static; $o->n = $x; return $o; }
    static function viaSelf($x) { $y = $x; return self::called($y); }
    static function viaStatic($x) { $y = $x; return static::called($y); }
    static function leaf() { return 3; }
    static function nothing() { }
    static function letter() { return 'letter'; }
    static function trace($x) { if ($x > 290) { return trail(new Exception); } return $x; }
    private static function hidden($x) { $y = $x; return "hidden$y"; }
    protected static function guarded($x) { $y = $x; return "guarded$y"; }
    static function open($x) { $y = $x; return self::hidden($y) . self::guarded($y); }
    abstract static function later($x);
    function own($x) { $y = $x; return $this->n + $y; }
    function viaOwn($x) { $y = $x; return self::own($y) + Base::own(1); }
    function chain($x) { $this->n = $x; return $this; }
    function get() { return $this->n; }
}
class Child extends Base {
    static function later($x) { $y = $x; return $y; }
    function own($x) { return 1000; }
    function up($x) { $y = $x; return parent::own($y) . parent::called($y) . self::called($y) . static::called($y); }
    static function names($x) { $y = $x; return parent::called($y) . Base::called($y) . static::called($y); }
}
class Magic {
    static function __callStatic($name, $args) { return $name . json_encode($args); }
    function __call($name, $args) { return 'object ' . $name . json_encode($args); }
    private static function secret($x) { return 'never'; }
    static function inside($x) { $y = $x; return self::secret($y) . static::other($y); }
}
class Loud { function __construct(public $v) {} function __destruct() { if ($this->v > 296) { echo '~', $this->v, ' '; } } }
PHP;

// One function with one loop per case, so that a case that Tier 2 cannot run does not keep the others out of it.
$calls = [
    'f0()', 'f1($i)', 'f1(1.5)', 'f1(null)', 'f1("text")', 'f1($v)', 'f1([$i, "a"])', 'f3($i, "m", 2.5)', 'f3($i + 1, $i * 2, -$i)',
    'f1(f1(f1($i)))', 'f3(f1($i), f1("in"), f1($i + 1))', 'f3($i++, $i, $i++)', 'f3($v, $v = $i, $v)',
    'typed($i)', 'texts("a")', 'texts("a" . $i)', 'real(1.5)', 'real($i)', 'real(-1.0)', 'flag($i > 5)', 'flag(false)',
    'either($i)', 'either("s")', 'either(null)', 'whole($i)', 'whole(2.5)', 'lists([$i])', 'none($i)', 'none(0)',
    'who($a)', 'who($b)', 'maybe($a, $i)', 'maybe(null, $i)', 'maybe(null, $a)',
    'after($i)', 'after($i, $i)', 'after($i, "b", "c")', 'after($i, "b", "c", "d")', 'constant($i)', 'constant($i, 1)', 'rest($i)', 'rest($i, 1, "2")',
    'extra($i)', 'extra($i, 2, 3)', 'by_reference($v, $i)', 'fib(9)', 'down(50)', 'trace($i, 3)', 'through($i)', 'fails($i)', 'catches($i)',
    'Base::add($i, 2)', 'Base::add(-$i, $i)', 'Base::add(Base::add($i, 1), Base::add(1, $i))', 'Base::add(PHP_INT_MAX - 100, $i)', 'Base::add(4, $s) % 7',
    'Base::typed($i)', 'Base::typed($i, 2.5)', 'Base::typed($i, $i)', 'Child::called($i)', 'Child::viaSelf($i)', 'Child::viaStatic($i)', 'Base::viaStatic($i)',
    'Child::make($i)', 'Child::names($i)', 'Base::leaf()', 'Base::leaf($i)', 'Base::nothing()', 'Base::letter()', 'Child::leaf()', 'Base::trace($i)', 'Child::open($i)',
    'Child::later($i)', '$c->own($i)', '$c->viaOwn($i)', '$c->up($i)', '$c->chain($i)->get()', '$c::called($i)', '$c->called($i)', '$c->leaf()', '$name::called($i)',
    'Magic::other($i, "x")', 'Magic::secret($i)', 'Magic::inside($i)', '$m->other($i)', '$m->secret($i)',
    'f1(new Loud($i))', 'maybe(null, new Loud($i))', 'none(new Loud($i))', 'f3(1, 2, (new Loud($i))->v)', 'f0(new Loud($i))',
    // From here on every one of them ends in an error.
    'f1()', 'f3($i, 1)', 'after()', 'Base::add($i)', '$c->own()', 'typed("12")', 'typed("twelve")', 'typed(null)', 'typed(1.5)', 'typed(3.0)', 'typed(7)', 'typed([])',
    'texts($i)', 'real("1.5")', 'real("x")', 'flag(1)', 'flag([])', 'either(1.5)', 'either([])', 'whole("5")', 'who($c)', 'who($i)', 'who(null)', 'lists($i)', 'maybe($c, 1)',
    'Base::typed("1")', 'Base::typed($i, "a")', 'Base::hidden($i)', 'Base::guarded($i)', 'Base::later($i)', 'Base::missing($i)', 'Base::own($i)', 'Nowhere::own($i)', 'missing($i)',
    '$c->missing($i)', '$c->hidden($i)', '$v->own($i)',
];
// The same with an argument that changes in the last rounds, when Tier 2 has long been running the call.
$changes = [
    'f1' => ['"x"', '1.5', '[1]', '$a', 'null', '$gone'], 'typed' => ['"12"', '"twelve"', 'null', '1.5', '3.0', '7', 'true', '$a', '$gone'],
    'texts' => ['5', '1.5', 'null', '$a', '[]'], 'real' => ['2', '-3', '"2.5"', '"x"', 'null', 'false'], 'flag' => ['0', '1.5', '""', 'null', '[]'],
    'either' => ['1.5', '"s"', 'null', 'true', '[]'], 'whole' => ['1.5', '"5"', '"5.5"', '"x"'], 'who' => ['$b', '$c', 'null', '5'], 'none' => ['0', '[]'],
    'Base::called' => ['"text"', '[]', 'null'], 'Base::typed' => ['"12"', '1.5', '$a'], 'Child::later' => ['1.5', '$gone'], '$c->viaOwn' => ['1.5', '"7"', '"x"'],
    'lists' => ['[2]', '5', 'null'],
];

function run($label, $case) {
    $GLOBALS['count'] = 0;
    $told = [];
    set_error_handler(function ($number, $text) use (&$told) { $told[$text] = ($told[$text] ?? 0) + 1; return true; });
    echo $label, ': ';
    try { echo json_encode($case(300)), "\n"; }
    catch (Throwable $e) { echo get_class($e), ' at ', $e->getLine(), ': ', preg_replace('/ in \S+ : eval\(\).d code on line/', ' on line', $e->getMessage()), "\n"; }
    restore_error_handler();
    foreach ($told as $text => $times) { echo '  ', $times, ' times ', $text, "\n"; }
}

foreach (['weak' => '', 'strict' => 'declare(strict_types=1); '] as $mode => $declare) {
    $code = $declare . 'namespace ' . $mode . "; use Exception, LogicException;\n" . $shapes . "\n";
    $setup = '$r = null; $v = 0; $s = 0; $a = new A; $b = new B; $c = new Child; $m = new Magic; $name = "' . $mode . '\\\\Child";';
    $cases = [];
    foreach ($calls as $number => $call) {
        $code .= "function run_$number(\$n) { $setup for (\$i = 0; \$i < \$n; \$i++) { \$r = $call; } return \$r; }\n";
        $cases["$mode $call"] = "$mode\\run_$number";
    }
    foreach ($changes as $name => $values) {
        foreach ($values as $value) {
            $number++;
            $first = match ($name) { 'texts' => '"a"', 'real' => '0.5', 'flag' => 'true', 'who' => '$a', 'lists' => '[1]', default => '1' };
            $code .= "function run_$number(\$n) { $setup \$x = $first; for (\$i = 0; \$i < \$n; \$i++) { if (\$i == 297) { \$x = $value; } \$r = $name(\$x); } return \$r; }\n";
            $cases["$mode $name($first, then $value)"] = "$mode\\run_$number";
        }
    }
    eval($code);
    foreach ($cases as $label => $case) { run($label, $case); }
}

// A result may take the place of what the caller had there, and of the last holder of an object.
class Last { function __construct(public $v) {} function __destruct() { echo '~', $this->v, ' '; } }
class Quiet { static function pass($x, $n) { if ($n < 0) { return null; } return $x; } static function drop($x) { if (!$x) { return 1; } return 2; } }
function due($n) {
    $keep = new Last('keep'); $r = null;
    for ($i = 0; $i < $n; $i++) {
        $x = new Last($i); $r = Quiet::pass($x, $i); $x = null; echo Quiet::drop($r), ' ';
        $r = Quiet::pass(5, $i); echo $r, ' '; $k = Quiet::pass($keep, 1);
    }
    $k = null; echo 'end ';
    return $r;
}
echo due(6), "\n";

function into_a_reference($n) { $r = 0; $q = &$r; for ($i = 0; $i < $n; $i++) { $r = Quiet::pass($i, 1); } return [$r, $q]; }
echo json_encode(into_a_reference(200)), "\n";
class Deep { static function down($n) { if ($n === 0) { return 0; } return 1 + self::down($n - 1); } }
echo Deep::down(20000), "\n";
--EXPECT--
weak f0(): 300
weak f1($i): 299
weak f1(1.5): 1.5
weak f1(null): null
weak f1("text"): "text"
weak f1($v): 0
weak f1([$i, "a"]): [299,"a"]
weak f3($i, "m", 2.5): "2.5-m-299"
weak f3($i + 1, $i * 2, -$i): "-299-598-300"
weak f1(f1(f1($i))): 299
weak f3(f1($i), f1("in"), f1($i + 1)): "300-in-299"
weak f3($i++, $i, $i++): "298-298-297"
weak f3($v, $v = $i, $v): "299-299-298"
weak typed($i): TypeError at 7: weak\typed(): Return value must be of type int, string returned
weak texts("a"): "a!"
weak texts("a" . $i): "a299!"
weak real(1.5): 0.75
weak real($i): 149.5
weak real(-1.0): -1
weak flag($i > 5): false
weak flag(false): true
weak either($i): 299
weak either("s"): "s"
weak either(null): null
weak whole($i): 299
weak whole(2.5): 2.5
weak lists([$i]): [299,1]
weak none($i): null
weak none(0): null
weak who($a): "weak\\A"
weak who($b): "weak\\B"
weak maybe($a, $i): {"v":2}
weak maybe(null, $i): 299
weak maybe(null, $a): {"v":2}
weak after($i): [299,5,"literal",[1,"two"]]
weak after($i, $i): [299,299,"literal",[1,"two"]]
weak after($i, "b", "c"): [299,"b","c",[1,"two"]]
weak after($i, "b", "c", "d"): [299,"b","c","d"]
weak constant($i): [299,8,2]
weak constant($i, 1): [299,1,2]
weak rest($i): [299,[]]
weak rest($i, 1, "2"): [299,[1,"2"]]
weak extra($i): 1
weak extra($i, 2, 3): 3
weak by_reference($v, $i): 44850
weak fib(9): 34
weak down(50): 50
weak trace($i, 3): " < weak\\trace[299,3]:111 < weak\\run_47[300]:102"
weak through($i): " < weak\\trace[300,\"given\"]:25 < weak\\through[299]:112 < weak\\run_48[300]:102"
weak fails($i): LogicException at 26: at 281
weak catches($i): "at 299 < weak\\fails[299]:27 < weak\\catches[299]:114 < weak\\run_50[300]:102"
weak Base::add($i, 2): 301
weak Base::add(-$i, $i): -299
weak Base::add(Base::add($i, 1), Base::add(1, $i)): 600
weak Base::add(PHP_INT_MAX - 100, $i): 9.223372036854776e+18
weak Base::add(4, $s) % 7: 4
weak Base::typed($i): 300.5
weak Base::typed($i, 2.5): 301.5
weak Base::typed($i, $i): 598
weak Child::called($i): "weak\\Child299"
weak Child::viaSelf($i): "weak\\Child299"
weak Child::viaStatic($i): "weak\\Child299"
weak Base::viaStatic($i): "weak\\Base299"
weak Child::make($i): {}
weak Child::names($i): "weak\\Child299weak\\Base299weak\\Child299"
weak Base::leaf(): 3
weak Base::leaf($i): 3
weak Base::nothing(): null
weak Base::letter(): "letter"
weak Child::leaf(): 3
weak Base::trace($i): " < weak\\Base::trace[299]:134 < weak\\run_70[300]:102"
weak Child::open($i): "hidden299guarded299"
weak Child::later($i): 299
weak $c->own($i): 1000
weak $c->viaOwn($i): 302
weak $c->up($i): "300weak\\Child299weak\\Child299weak\\Child299"
weak $c->chain($i)->get(): 299
weak $c::called($i): "weak\\Child299"
weak $c->called($i): "weak\\Child299"
weak $c->leaf(): 3
weak $name::called($i): "weak\\Child299"
weak Magic::other($i, "x"): "other[299,\"x\"]"
weak Magic::secret($i): "secret[299]"
weak Magic::inside($i): "neverother[299]"
weak $m->other($i): "object other[299]"
weak $m->secret($i): "object secret[299]"
weak f1(new Loud($i)): ~297 ~298 ~299 {"v":299}
weak maybe(null, new Loud($i)): ~297 ~298 ~299 {"v":299}
weak none(new Loud($i)): ~297 ~298 ~299 null
weak f3(1, 2, (new Loud($i))->v): ~297 ~298 ~299 "299-2-1"
weak f0(new Loud($i)): ~297 ~298 ~299 300
weak f1(): ArgumentCountError at 5: Too few arguments to function weak\f1(), 0 passed on line 155 and exactly 1 expected
weak f3($i, 1): ArgumentCountError at 6: Too few arguments to function weak\f3(), 2 passed on line 156 and exactly 3 expected
weak after(): ArgumentCountError at 17: Too few arguments to function weak\after(), 0 passed on line 157 and at least 1 expected
weak Base::add($i): ArgumentCountError at 32: Too few arguments to function weak\Base::add(), 1 passed on line 158 and exactly 2 expected
weak $c->own(): ArgumentCountError at 53: Too few arguments to function weak\Child::own(), 0 passed on line 159 and exactly 1 expected
weak typed("12"): 12
weak typed("twelve"): TypeError at 7: weak\typed(): Argument #1 ($x) must be of type int, string given, called on line 161
weak typed(null): TypeError at 7: weak\typed(): Argument #1 ($x) must be of type int, null given, called on line 162
weak typed(1.5): 1
  300 times Implicit conversion from float 1.5 to int loses precision
weak typed(3.0): 3
weak typed(7): TypeError at 7: weak\typed(): Return value must be of type int, string returned
weak typed([]): TypeError at 7: weak\typed(): Argument #1 ($x) must be of type int, array given, called on line 166
weak texts($i): "299!"
weak real("1.5"): 0.75
weak real("x"): TypeError at 9: weak\real(): Argument #1 ($x) must be of type float, string given, called on line 169
weak flag(1): false
weak flag([]): TypeError at 10: weak\flag(): Argument #1 ($x) must be of type bool, array given, called on line 171
weak either(1.5): 1
  300 times Implicit conversion from float 1.5 to int loses precision
weak either([]): TypeError at 11: weak\either(): Argument #1 ($x) must be of type string|int|null, array given, called on line 173
weak whole("5"): 5
weak who($c): TypeError at 13: weak\who(): Argument #1 ($a) must be of type weak\A, weak\Child given, called on line 175
weak who($i): TypeError at 13: weak\who(): Argument #1 ($a) must be of type weak\A, int given, called on line 176
weak who(null): TypeError at 13: weak\who(): Argument #1 ($a) must be of type weak\A, null given, called on line 177
weak lists($i): TypeError at 15: weak\lists(): Argument #1 ($x) must be of type array, int given, called on line 178
weak maybe($c, 1): TypeError at 14: weak\maybe(): Argument #1 ($a) must be of type ?weak\A, weak\Child given, called on line 179
weak Base::typed("1"): 2.5
weak Base::typed($i, "a"): TypeError at 33: weak\Base::typed(): Argument #2 ($y) must be of type float, string given, called on line 181
weak Base::hidden($i): Error at 182: Call to private method weak\Base::hidden() from global scope
weak Base::guarded($i): Error at 183: Call to protected method weak\Base::guarded() from global scope
weak Base::later($i): Error at 184: Cannot call abstract method weak\Base::later()
weak Base::missing($i): Error at 185: Call to undefined method weak\Base::missing()
weak Base::own($i): Error at 186: Non-static method weak\Base::own() cannot be called statically
weak Nowhere::own($i): Error at 187: Class "weak\Nowhere" not found
weak missing($i): Error at 188: Call to undefined function weak\missing()
weak $c->missing($i): Error at 189: Call to undefined method weak\Child::missing()
weak $c->hidden($i): Error at 190: Call to private method weak\Base::hidden() from global scope
weak $v->own($i): Error at 191: Call to a member function own() on int
weak f1(1, then "x"): "early"
weak f1(1, then 1.5): 1.5
weak f1(1, then [1]): [1]
weak f1(1, then $a): {"v":2}
weak f1(1, then null): null
weak f1(1, then $gone): null
  1 times Undefined variable $gone
weak typed(1, then "12"): 12
weak typed(1, then "twelve"): TypeError at 7: weak\typed(): Argument #1 ($x) must be of type int, string given, called on line 199
weak typed(1, then null): TypeError at 7: weak\typed(): Argument #1 ($x) must be of type int, null given, called on line 200
weak typed(1, then 1.5): 1
  3 times Implicit conversion from float 1.5 to int loses precision
weak typed(1, then 3.0): 3
weak typed(1, then 7): TypeError at 7: weak\typed(): Return value must be of type int, string returned
weak typed(1, then true): 1
weak typed(1, then $a): TypeError at 7: weak\typed(): Argument #1 ($x) must be of type int, weak\A given, called on line 205
weak typed(1, then $gone): TypeError at 7: weak\typed(): Argument #1 ($x) must be of type int, null given, called on line 206
  1 times Undefined variable $gone
weak texts("a", then 5): "5!"
weak texts("a", then 1.5): "1.5!"
weak texts("a", then null): TypeError at 8: weak\texts(): Argument #1 ($x) must be of type string, null given, called on line 209
weak texts("a", then $a): TypeError at 8: weak\texts(): Argument #1 ($x) must be of type string, weak\A given, called on line 210
weak texts("a", then []): TypeError at 8: weak\texts(): Argument #1 ($x) must be of type string, array given, called on line 211
weak real(0.5, then 2): 1
weak real(0.5, then -3): -1
weak real(0.5, then "2.5"): 1.25
weak real(0.5, then "x"): TypeError at 9: weak\real(): Argument #1 ($x) must be of type float, string given, called on line 215
weak real(0.5, then null): TypeError at 9: weak\real(): Argument #1 ($x) must be of type float, null given, called on line 216
weak real(0.5, then false): 0
weak flag(true, then 0): true
weak flag(true, then 1.5): false
weak flag(true, then ""): true
weak flag(true, then null): TypeError at 10: weak\flag(): Argument #1 ($x) must be of type bool, null given, called on line 221
weak flag(true, then []): TypeError at 10: weak\flag(): Argument #1 ($x) must be of type bool, array given, called on line 222
weak either(1, then 1.5): 1
  3 times Implicit conversion from float 1.5 to int loses precision
weak either(1, then "s"): "s"
weak either(1, then null): null
weak either(1, then true): 1
weak either(1, then []): TypeError at 11: weak\either(): Argument #1 ($x) must be of type string|int|null, array given, called on line 227
weak whole(1, then 1.5): 1.5
weak whole(1, then "5"): 5
weak whole(1, then "5.5"): 5.5
weak whole(1, then "x"): TypeError at 12: weak\whole(): Argument #1 ($x) must be of type int|float, string given, called on line 231
weak who($a, then $b): "weak\\B"
weak who($a, then $c): TypeError at 13: weak\who(): Argument #1 ($a) must be of type weak\A, weak\Child given, called on line 233
weak who($a, then null): TypeError at 13: weak\who(): Argument #1 ($a) must be of type weak\A, null given, called on line 234
weak who($a, then 5): TypeError at 13: weak\who(): Argument #1 ($a) must be of type weak\A, int given, called on line 235
weak none(1, then 0): null
weak none(1, then []): null
weak Base::called(1, then "text"): "weak\\Basetext"
weak Base::called(1, then []): "weak\\BaseArray"
  3 times Array to string conversion
weak Base::called(1, then null): "weak\\Base"
weak Base::typed(1, then "12"): 13.5
weak Base::typed(1, then 1.5): 2.5
  3 times Implicit conversion from float 1.5 to int loses precision
weak Base::typed(1, then $a): TypeError at 33: weak\Base::typed(): Argument #1 ($x) must be of type int, weak\A given, called on line 243
weak Child::later(1, then 1.5): 1.5
weak Child::later(1, then $gone): null
  1 times Undefined variable $gone
weak $c->viaOwn(1, then 1.5): 4.5
weak $c->viaOwn(1, then "7"): 10
weak $c->viaOwn(1, then "x"): TypeError at 46: Unsupported operand types: int + string
weak lists([1], then [2]): [2,1]
weak lists([1], then 5): TypeError at 15: weak\lists(): Argument #1 ($x) must be of type array, int given, called on line 250
weak lists([1], then null): TypeError at 15: weak\lists(): Argument #1 ($x) must be of type array, null given, called on line 251
strict f0(): 300
strict f1($i): 299
strict f1(1.5): 1.5
strict f1(null): null
strict f1("text"): "text"
strict f1($v): 0
strict f1([$i, "a"]): [299,"a"]
strict f3($i, "m", 2.5): "2.5-m-299"
strict f3($i + 1, $i * 2, -$i): "-299-598-300"
strict f1(f1(f1($i))): 299
strict f3(f1($i), f1("in"), f1($i + 1)): "300-in-299"
strict f3($i++, $i, $i++): "298-298-297"
strict f3($v, $v = $i, $v): "299-299-298"
strict typed($i): TypeError at 7: strict\typed(): Return value must be of type int, string returned
strict texts("a"): "a!"
strict texts("a" . $i): "a299!"
strict real(1.5): 0.75
strict real($i): 149.5
strict real(-1.0): -1
strict flag($i > 5): false
strict flag(false): true
strict either($i): 299
strict either("s"): "s"
strict either(null): null
strict whole($i): 299
strict whole(2.5): 2.5
strict lists([$i]): [299,1]
strict none($i): null
strict none(0): null
strict who($a): "strict\\A"
strict who($b): "strict\\B"
strict maybe($a, $i): {"v":2}
strict maybe(null, $i): 299
strict maybe(null, $a): {"v":2}
strict after($i): [299,5,"literal",[1,"two"]]
strict after($i, $i): [299,299,"literal",[1,"two"]]
strict after($i, "b", "c"): [299,"b","c",[1,"two"]]
strict after($i, "b", "c", "d"): [299,"b","c","d"]
strict constant($i): [299,8,2]
strict constant($i, 1): [299,1,2]
strict rest($i): [299,[]]
strict rest($i, 1, "2"): [299,[1,"2"]]
strict extra($i): 1
strict extra($i, 2, 3): 3
strict by_reference($v, $i): 44850
strict fib(9): 34
strict down(50): 50
strict trace($i, 3): " < strict\\trace[299,3]:111 < strict\\run_47[300]:102"
strict through($i): " < strict\\trace[300,\"given\"]:25 < strict\\through[299]:112 < strict\\run_48[300]:102"
strict fails($i): LogicException at 26: at 281
strict catches($i): "at 299 < strict\\fails[299]:27 < strict\\catches[299]:114 < strict\\run_50[300]:102"
strict Base::add($i, 2): 301
strict Base::add(-$i, $i): -299
strict Base::add(Base::add($i, 1), Base::add(1, $i)): 600
strict Base::add(PHP_INT_MAX - 100, $i): 9.223372036854776e+18
strict Base::add(4, $s) % 7: 4
strict Base::typed($i): 300.5
strict Base::typed($i, 2.5): 301.5
strict Base::typed($i, $i): 598
strict Child::called($i): "strict\\Child299"
strict Child::viaSelf($i): "strict\\Child299"
strict Child::viaStatic($i): "strict\\Child299"
strict Base::viaStatic($i): "strict\\Base299"
strict Child::make($i): {}
strict Child::names($i): "strict\\Child299strict\\Base299strict\\Child299"
strict Base::leaf(): 3
strict Base::leaf($i): 3
strict Base::nothing(): null
strict Base::letter(): "letter"
strict Child::leaf(): 3
strict Base::trace($i): " < strict\\Base::trace[299]:134 < strict\\run_70[300]:102"
strict Child::open($i): "hidden299guarded299"
strict Child::later($i): 299
strict $c->own($i): 1000
strict $c->viaOwn($i): 302
strict $c->up($i): "300strict\\Child299strict\\Child299strict\\Child299"
strict $c->chain($i)->get(): 299
strict $c::called($i): "strict\\Child299"
strict $c->called($i): "strict\\Child299"
strict $c->leaf(): 3
strict $name::called($i): "strict\\Child299"
strict Magic::other($i, "x"): "other[299,\"x\"]"
strict Magic::secret($i): "secret[299]"
strict Magic::inside($i): "neverother[299]"
strict $m->other($i): "object other[299]"
strict $m->secret($i): "object secret[299]"
strict f1(new Loud($i)): ~297 ~298 ~299 {"v":299}
strict maybe(null, new Loud($i)): ~297 ~298 ~299 {"v":299}
strict none(new Loud($i)): ~297 ~298 ~299 null
strict f3(1, 2, (new Loud($i))->v): ~297 ~298 ~299 "299-2-1"
strict f0(new Loud($i)): ~297 ~298 ~299 300
strict f1(): ArgumentCountError at 5: Too few arguments to function strict\f1(), 0 passed on line 155 and exactly 1 expected
strict f3($i, 1): ArgumentCountError at 6: Too few arguments to function strict\f3(), 2 passed on line 156 and exactly 3 expected
strict after(): ArgumentCountError at 17: Too few arguments to function strict\after(), 0 passed on line 157 and at least 1 expected
strict Base::add($i): ArgumentCountError at 32: Too few arguments to function strict\Base::add(), 1 passed on line 158 and exactly 2 expected
strict $c->own(): ArgumentCountError at 53: Too few arguments to function strict\Child::own(), 0 passed on line 159 and exactly 1 expected
strict typed("12"): TypeError at 7: strict\typed(): Argument #1 ($x) must be of type int, string given, called on line 160
strict typed("twelve"): TypeError at 7: strict\typed(): Argument #1 ($x) must be of type int, string given, called on line 161
strict typed(null): TypeError at 7: strict\typed(): Argument #1 ($x) must be of type int, null given, called on line 162
strict typed(1.5): TypeError at 7: strict\typed(): Argument #1 ($x) must be of type int, float given, called on line 163
strict typed(3.0): TypeError at 7: strict\typed(): Argument #1 ($x) must be of type int, float given, called on line 164
strict typed(7): TypeError at 7: strict\typed(): Return value must be of type int, string returned
strict typed([]): TypeError at 7: strict\typed(): Argument #1 ($x) must be of type int, array given, called on line 166
strict texts($i): TypeError at 8: strict\texts(): Argument #1 ($x) must be of type string, int given, called on line 167
strict real("1.5"): TypeError at 9: strict\real(): Argument #1 ($x) must be of type float, string given, called on line 168
strict real("x"): TypeError at 9: strict\real(): Argument #1 ($x) must be of type float, string given, called on line 169
strict flag(1): TypeError at 10: strict\flag(): Argument #1 ($x) must be of type bool, int given, called on line 170
strict flag([]): TypeError at 10: strict\flag(): Argument #1 ($x) must be of type bool, array given, called on line 171
strict either(1.5): TypeError at 11: strict\either(): Argument #1 ($x) must be of type string|int|null, float given, called on line 172
strict either([]): TypeError at 11: strict\either(): Argument #1 ($x) must be of type string|int|null, array given, called on line 173
strict whole("5"): TypeError at 12: strict\whole(): Argument #1 ($x) must be of type int|float, string given, called on line 174
strict who($c): TypeError at 13: strict\who(): Argument #1 ($a) must be of type strict\A, strict\Child given, called on line 175
strict who($i): TypeError at 13: strict\who(): Argument #1 ($a) must be of type strict\A, int given, called on line 176
strict who(null): TypeError at 13: strict\who(): Argument #1 ($a) must be of type strict\A, null given, called on line 177
strict lists($i): TypeError at 15: strict\lists(): Argument #1 ($x) must be of type array, int given, called on line 178
strict maybe($c, 1): TypeError at 14: strict\maybe(): Argument #1 ($a) must be of type ?strict\A, strict\Child given, called on line 179
strict Base::typed("1"): TypeError at 33: strict\Base::typed(): Argument #1 ($x) must be of type int, string given, called on line 180
strict Base::typed($i, "a"): TypeError at 33: strict\Base::typed(): Argument #2 ($y) must be of type float, string given, called on line 181
strict Base::hidden($i): Error at 182: Call to private method strict\Base::hidden() from global scope
strict Base::guarded($i): Error at 183: Call to protected method strict\Base::guarded() from global scope
strict Base::later($i): Error at 184: Cannot call abstract method strict\Base::later()
strict Base::missing($i): Error at 185: Call to undefined method strict\Base::missing()
strict Base::own($i): Error at 186: Non-static method strict\Base::own() cannot be called statically
strict Nowhere::own($i): Error at 187: Class "strict\Nowhere" not found
strict missing($i): Error at 188: Call to undefined function strict\missing()
strict $c->missing($i): Error at 189: Call to undefined method strict\Child::missing()
strict $c->hidden($i): Error at 190: Call to private method strict\Base::hidden() from global scope
strict $v->own($i): Error at 191: Call to a member function own() on int
strict f1(1, then "x"): "early"
strict f1(1, then 1.5): 1.5
strict f1(1, then [1]): [1]
strict f1(1, then $a): {"v":2}
strict f1(1, then null): null
strict f1(1, then $gone): null
  1 times Undefined variable $gone
strict typed(1, then "12"): TypeError at 7: strict\typed(): Argument #1 ($x) must be of type int, string given, called on line 198
strict typed(1, then "twelve"): TypeError at 7: strict\typed(): Argument #1 ($x) must be of type int, string given, called on line 199
strict typed(1, then null): TypeError at 7: strict\typed(): Argument #1 ($x) must be of type int, null given, called on line 200
strict typed(1, then 1.5): TypeError at 7: strict\typed(): Argument #1 ($x) must be of type int, float given, called on line 201
strict typed(1, then 3.0): TypeError at 7: strict\typed(): Argument #1 ($x) must be of type int, float given, called on line 202
strict typed(1, then 7): TypeError at 7: strict\typed(): Return value must be of type int, string returned
strict typed(1, then true): TypeError at 7: strict\typed(): Argument #1 ($x) must be of type int, true given, called on line 204
strict typed(1, then $a): TypeError at 7: strict\typed(): Argument #1 ($x) must be of type int, strict\A given, called on line 205
strict typed(1, then $gone): TypeError at 7: strict\typed(): Argument #1 ($x) must be of type int, null given, called on line 206
  1 times Undefined variable $gone
strict texts("a", then 5): TypeError at 8: strict\texts(): Argument #1 ($x) must be of type string, int given, called on line 207
strict texts("a", then 1.5): TypeError at 8: strict\texts(): Argument #1 ($x) must be of type string, float given, called on line 208
strict texts("a", then null): TypeError at 8: strict\texts(): Argument #1 ($x) must be of type string, null given, called on line 209
strict texts("a", then $a): TypeError at 8: strict\texts(): Argument #1 ($x) must be of type string, strict\A given, called on line 210
strict texts("a", then []): TypeError at 8: strict\texts(): Argument #1 ($x) must be of type string, array given, called on line 211
strict real(0.5, then 2): 1
strict real(0.5, then -3): -1
strict real(0.5, then "2.5"): TypeError at 9: strict\real(): Argument #1 ($x) must be of type float, string given, called on line 214
strict real(0.5, then "x"): TypeError at 9: strict\real(): Argument #1 ($x) must be of type float, string given, called on line 215
strict real(0.5, then null): TypeError at 9: strict\real(): Argument #1 ($x) must be of type float, null given, called on line 216
strict real(0.5, then false): TypeError at 9: strict\real(): Argument #1 ($x) must be of type float, false given, called on line 217
strict flag(true, then 0): TypeError at 10: strict\flag(): Argument #1 ($x) must be of type bool, int given, called on line 218
strict flag(true, then 1.5): TypeError at 10: strict\flag(): Argument #1 ($x) must be of type bool, float given, called on line 219
strict flag(true, then ""): TypeError at 10: strict\flag(): Argument #1 ($x) must be of type bool, string given, called on line 220
strict flag(true, then null): TypeError at 10: strict\flag(): Argument #1 ($x) must be of type bool, null given, called on line 221
strict flag(true, then []): TypeError at 10: strict\flag(): Argument #1 ($x) must be of type bool, array given, called on line 222
strict either(1, then 1.5): TypeError at 11: strict\either(): Argument #1 ($x) must be of type string|int|null, float given, called on line 223
strict either(1, then "s"): "s"
strict either(1, then null): null
strict either(1, then true): TypeError at 11: strict\either(): Argument #1 ($x) must be of type string|int|null, true given, called on line 226
strict either(1, then []): TypeError at 11: strict\either(): Argument #1 ($x) must be of type string|int|null, array given, called on line 227
strict whole(1, then 1.5): 1.5
strict whole(1, then "5"): TypeError at 12: strict\whole(): Argument #1 ($x) must be of type int|float, string given, called on line 229
strict whole(1, then "5.5"): TypeError at 12: strict\whole(): Argument #1 ($x) must be of type int|float, string given, called on line 230
strict whole(1, then "x"): TypeError at 12: strict\whole(): Argument #1 ($x) must be of type int|float, string given, called on line 231
strict who($a, then $b): "strict\\B"
strict who($a, then $c): TypeError at 13: strict\who(): Argument #1 ($a) must be of type strict\A, strict\Child given, called on line 233
strict who($a, then null): TypeError at 13: strict\who(): Argument #1 ($a) must be of type strict\A, null given, called on line 234
strict who($a, then 5): TypeError at 13: strict\who(): Argument #1 ($a) must be of type strict\A, int given, called on line 235
strict none(1, then 0): null
strict none(1, then []): null
strict Base::called(1, then "text"): "strict\\Basetext"
strict Base::called(1, then []): "strict\\BaseArray"
  3 times Array to string conversion
strict Base::called(1, then null): "strict\\Base"
strict Base::typed(1, then "12"): TypeError at 33: strict\Base::typed(): Argument #1 ($x) must be of type int, string given, called on line 241
strict Base::typed(1, then 1.5): TypeError at 33: strict\Base::typed(): Argument #1 ($x) must be of type int, float given, called on line 242
strict Base::typed(1, then $a): TypeError at 33: strict\Base::typed(): Argument #1 ($x) must be of type int, strict\A given, called on line 243
strict Child::later(1, then 1.5): 1.5
strict Child::later(1, then $gone): null
  1 times Undefined variable $gone
strict $c->viaOwn(1, then 1.5): 4.5
strict $c->viaOwn(1, then "7"): 10
strict $c->viaOwn(1, then "x"): TypeError at 46: Unsupported operand types: int + string
strict lists([1], then [2]): [2,1]
strict lists([1], then 5): TypeError at 15: strict\lists(): Argument #1 ($x) must be of type array, int given, called on line 250
strict lists([1], then null): TypeError at 15: strict\lists(): Argument #1 ($x) must be of type array, null given, called on line 251
2 ~0 5 2 ~1 5 2 ~2 5 2 ~3 5 2 ~4 5 2 ~5 5 end ~keep 5
[199,199]
20000
