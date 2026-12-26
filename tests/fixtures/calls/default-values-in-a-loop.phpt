--TEST--
Default values of functions and methods that run often
--FILE--
<?php
ob_start(fn($text) => str_replace([__FILE__, __DIR__ . '/'], ['FILE', ''], $text));
// Prints what `$body` writes on the first round, and how many of 300 rounds wrote it.
function rounds(callable $body) {
    $same = 0;
    for ($i = 0; $i < 300; $i++) {
        ob_start();
        try { $body(); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), ' on line ', $e->getLine(), "\n", $e->getTraceAsString(), "\n"; }
        $text = ob_get_clean();
        $first ??= $text;
        $same += $text === $first;
    }
    echo $first, "-- $same\n";
}

const LIMIT = 10; class K { const SIZE = 4; static $n = 0; static function next() { return ++self::$n; } }
function literals($a, $b = 2, $c = 'text', $d = null, $e = true, $f = 1.5) { return [$a, $b, $c, $d, $e, $f]; }
function typed(int $a, float $b = 1, ?array $c = null, int|string $d = 'x', iterable $e = []) { return [$a, $b, $c, $d, $e]; }
function computed($a, $b = LIMIT * 2, $c = [K::SIZE, LIMIT], $d = K::SIZE . 'x') { return [$a, $b, $c, $d]; }
function created($a, $b = new ArrayObject([1])) { $b[] = $a; return count($b); }
function changed($a, $b = 1, $c = []) { $b++; $c[] = $a; return [$b, $c, func_get_args()]; }
function byref($a, &$b = 5) { $b++; return $b; }
function deep($n, $sum = 0) { return $n ? deep($n - 1, $sum + $n) : $sum; }
function thrower($a, $b = 2) { throw new Exception('thrown'); }
class O { function m($a = 1, ...$rest) { return [$a, $rest]; } static function s($a = 1, $b = self::class) { return "$a$b"; } }
function run($n) { for ($i = 0; $i < $n; $i++) { $r = [literals($i), literals($i, 3), literals($i, 3, d: 4), typed($i), typed($i, 2), computed($i), created($i), changed($i), changed($i, 5), deep(5), deep(5, 1), O::s(), O::s(2)]; } return $r; }
echo json_encode(run(300)), "\n";
rounds(function () { $x = 1; $o = new O; echo json_encode([byref(1), byref(1, $x), $x, $o->m(), $o->m(2, 3), (fn($a, $b = 7) => $a + $b)(1)]), "\n"; });
rounds(function () { thrower(1); });
rounds(function () { typed('x'); });
rounds(function () { typed(1, 'x'); });
rounds(function () { literals(); });
--EXPECT--
[[299,2,"text",null,true,1.5],[299,3,"text",null,true,1.5],[299,3,"text",4,true,1.5],[299,1,null,"x",[]],[299,2,null,"x",[]],[299,20,[4,10],"4x"],2,[2,[299],[299]],[6,[299],[299,6]],15,16,"1O","2O"]
[6,2,2,[1,[]],[2,[3]],8]
-- 300
Exception: thrown on line 24
#0 FILE(29): thrower(1)
#1 FILE(8): {closure:FILE:29}()
#2 FILE(29): rounds(Object(Closure))
#3 {main}
-- 300
TypeError: typed(): Argument #1 ($a) must be of type int, string given, called in FILE on line 30 on line 18
#0 FILE(30): typed('x')
#1 FILE(8): {closure:FILE:30}()
#2 FILE(30): rounds(Object(Closure))
#3 {main}
-- 300
TypeError: typed(): Argument #2 ($b) must be of type float, string given, called in FILE on line 31 on line 18
#0 FILE(31): typed(1, 'x')
#1 FILE(8): {closure:FILE:31}()
#2 FILE(31): rounds(Object(Closure))
#3 {main}
-- 300
ArgumentCountError: Too few arguments to function literals(), 0 passed in FILE on line 32 and at least 1 expected on line 17
#0 FILE(32): literals()
#1 FILE(8): {closure:FILE:32}()
#2 FILE(32): rounds(Object(Closure))
#3 {main}
-- 300
