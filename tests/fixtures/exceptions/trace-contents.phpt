--TEST--
Traces: arguments, built-ins, previous exceptions and their text
--FILE--
<?php
namespace App\Exc;
function out(\Throwable $e, $deep = 0) {
    echo str_repeat(' ', $deep), \preg_replace('/(@anonymous).*/s', '$1', \get_class($e)), '|', $e->getMessage(), '|', \var_export($e->getCode(), true), '|', \basename($e->getFile()), ':', $e->getLine(), "\n";
    echo \str_replace(__DIR__, '', $e->getTraceAsString()), "\n";
    foreach ($e->getTrace() as $f) { unset($f['file']); echo \json_encode($f, \JSON_UNESCAPED_SLASHES), "\n"; }
    if ($e->getPrevious()) out($e->getPrevious(), $deep + 1);
}
class MyError extends \RuntimeException {
    private $extra;
    function __construct(string $m, $extra, ?\Throwable $p = null) { parent::__construct($m, 7, $p); $this->extra = $extra; }
    function extra() { return $this->extra; }
}
class Base { protected function fail($x) { throw new MyError("fail $x", $this::class); }
  function run(...$a) { try { $this->fail(\count($a)); } catch (MyError $e) { throw new \LogicException('wrapped', 3, $e); } }
  static function st(int $i, $j = 5) { return (new static)->run($i, $j); }
  function __call($n, $a) { throw new \BadMethodCallException($n . \count($a)); }
  static function __callStatic($n, $a) { throw new \BadMethodCallException("static $n"); }
  function __get($n) { throw new \OutOfRangeException($n); }
  function __invoke($z) { return $this->$z; } }
class Child extends Base {}
trait T { function viaTrait($q = 'd') { throw new \DomainException(__METHOD__ . __FUNCTION__ . __CLASS__); } }
class UsesT { use T; use T { viaTrait as renamed; } }
function thrower($n, $arr, $o) { $n = 'changed'; if ($n) throw new \Exception('msg', -4); }
function byRef(&$r) { $r = [1]; throw new \Exception('ref'); }
function defaults($a, $b = 2, $c = null) { throw new \Exception('def'); }
function secret(#[\SensitiveParameter] $pw, $user) { throw new \Exception('s'); }
$tests = [
    fn() => thrower(1, [1, 2], new \stdClass),
    fn() => (new Base)->run(1, 'two', 3.5, null, true, 'a long string argument'),
    fn() => Child::st(4),
    fn() => (new Child)->nope(1, 2),
    fn() => Child::nope2(1),
    fn() => (new Child)->prop,
    fn() => (new Child)('dyn'),
    fn() => (new UsesT)->viaTrait(),
    fn() => (new UsesT)->renamed(9),
    function () { $x = 5; byRef($x); },
    fn() => defaults(1),
    fn() => defaults(1, 2, 3, 4, 5),
    fn() => defaults(c: 3, a: 1),
    fn() => secret('pw', 'me'),
    fn() => \array_map(function ($v) { throw new \Exception("map $v"); }, [1]),
    fn() => \call_user_func_array('App\Exc\thrower', [1, 2, 3]),
    fn() => \usort($GLOBALS['list'], fn($a, $b) => throw new \Exception('sort')),
    fn() => \intdiv(1, 0),
    fn() => \strlen(),
    fn() => \strlen([]),
    fn() => typed('x'),
    fn() => 1 % 0,
    fn() => \undefined_fn(),
    fn() => new Missing,
    fn() => [] > new \stdClass ? \array_chunk([1], 0) : \array_chunk([1], 0),
    fn() => eval('throw new \Exception("in eval");'),
    fn() => throw new class('anon') extends \Exception {},
    fn() => (function () { static $s; throw new \ErrorException('ee', 1, \E_WARNING, 'file.php', 42); })(),
    fn() => \json_decode('{', flags: \JSON_THROW_ON_ERROR),
    fn() => (new \ReflectionMethod(Base::class, 'fail'))->invoke(new Child, 'refl'),
    fn() => \iterator_to_array((function () { yield 1; throw new \Exception('gen'); })()),
];
$list = [3, 1, 2];
function typed(int $i) {}
foreach ($tests as $i => $t) { echo "--- $i\n"; try { $t(); echo "none\n"; } catch (\Throwable $e) { out($e); } }
--EXPECTF--
--- 0
Exception|msg|-4|trace-contents.php:24
#0 /trace-contents.php(29): App\Exc\thrower('changed', Array, Object(stdClass))
#1 /trace-contents.php(63): {closure:/trace-contents.php:29}()
#2 {main}
{"line":29,"function":"App\\Exc\\thrower","args":["changed",[1,2],{}]}
{"line":63,"function":"{closure:%s:29}","args":[]}
--- 1
LogicException|wrapped|3|trace-contents.php:15
#0 /trace-contents.php(30): App\Exc\Base->run(1, 'two', 3.5, NULL, true, 'a long string a...')
#1 /trace-contents.php(63): {closure:/trace-contents.php:30}()
#2 {main}
{"line":30,"function":"run","class":"App\\Exc\\Base","type":"->","args":[1,"two",3.5,null,true,"a long string argument"]}
{"line":63,"function":"{closure:%s:30}","args":[]}
 App\Exc\MyError|fail 6|7|trace-contents.php:14
#0 /trace-contents.php(15): App\Exc\Base->fail(6)
#1 /trace-contents.php(30): App\Exc\Base->run(1, 'two', 3.5, NULL, true, 'a long string a...')
#2 /trace-contents.php(63): {closure:/trace-contents.php:30}()
#3 {main}
{"line":15,"function":"fail","class":"App\\Exc\\Base","type":"->","args":[6]}
{"line":30,"function":"run","class":"App\\Exc\\Base","type":"->","args":[1,"two",3.5,null,true,"a long string argument"]}
{"line":63,"function":"{closure:%s:30}","args":[]}
--- 2
LogicException|wrapped|3|trace-contents.php:15
#0 /trace-contents.php(16): App\Exc\Base->run(4, 5)
#1 /trace-contents.php(31): App\Exc\Base::st(4)
#2 /trace-contents.php(63): {closure:/trace-contents.php:31}()
#3 {main}
{"line":16,"function":"run","class":"App\\Exc\\Base","type":"->","args":[4,5]}
{"line":31,"function":"st","class":"App\\Exc\\Base","type":"::","args":[4]}
{"line":63,"function":"{closure:%s:31}","args":[]}
 App\Exc\MyError|fail 2|7|trace-contents.php:14
#0 /trace-contents.php(15): App\Exc\Base->fail(2)
#1 /trace-contents.php(16): App\Exc\Base->run(4, 5)
#2 /trace-contents.php(31): App\Exc\Base::st(4)
#3 /trace-contents.php(63): {closure:/trace-contents.php:31}()
#4 {main}
{"line":15,"function":"fail","class":"App\\Exc\\Base","type":"->","args":[2]}
{"line":16,"function":"run","class":"App\\Exc\\Base","type":"->","args":[4,5]}
{"line":31,"function":"st","class":"App\\Exc\\Base","type":"::","args":[4]}
{"line":63,"function":"{closure:%s:31}","args":[]}
--- 3
BadMethodCallException|nope2|0|trace-contents.php:17
#0 /trace-contents.php(32): App\Exc\Base->__call('nope', Array)
#1 /trace-contents.php(63): {closure:/trace-contents.php:32}()
#2 {main}
{"line":32,"function":"__call","class":"App\\Exc\\Base","type":"->","args":["nope",[1,2]]}
{"line":63,"function":"{closure:%s:32}","args":[]}
--- 4
BadMethodCallException|static nope2|0|trace-contents.php:18
#0 /trace-contents.php(33): App\Exc\Base::__callStatic('nope2', Array)
#1 /trace-contents.php(63): {closure:/trace-contents.php:33}()
#2 {main}
{"line":33,"function":"__callStatic","class":"App\\Exc\\Base","type":"::","args":["nope2",[1]]}
{"line":63,"function":"{closure:%s:33}","args":[]}
--- 5
OutOfRangeException|prop|0|trace-contents.php:19
#0 /trace-contents.php(34): App\Exc\Base->__get('prop')
#1 /trace-contents.php(63): {closure:/trace-contents.php:34}()
#2 {main}
{"line":34,"function":"__get","class":"App\\Exc\\Base","type":"->","args":["prop"]}
{"line":63,"function":"{closure:%s:34}","args":[]}
--- 6
OutOfRangeException|dyn|0|trace-contents.php:19
#0 /trace-contents.php(20): App\Exc\Base->__get('dyn')
#1 /trace-contents.php(35): App\Exc\Base->__invoke('dyn')
#2 /trace-contents.php(63): {closure:/trace-contents.php:35}()
#3 {main}
{"line":20,"function":"__get","class":"App\\Exc\\Base","type":"->","args":["dyn"]}
{"line":35,"function":"__invoke","class":"App\\Exc\\Base","type":"->","args":["dyn"]}
{"line":63,"function":"{closure:%s:35}","args":[]}
--- 7
DomainException|App\Exc\T::viaTraitviaTraitApp\Exc\UsesT|0|trace-contents.php:22
#0 /trace-contents.php(36): App\Exc\UsesT->viaTrait()
#1 /trace-contents.php(63): {closure:/trace-contents.php:36}()
#2 {main}
{"line":36,"function":"viaTrait","class":"App\\Exc\\UsesT","type":"->","args":[]}
{"line":63,"function":"{closure:%s:36}","args":[]}
--- 8
DomainException|App\Exc\T::viaTraitviaTraitApp\Exc\UsesT|0|trace-contents.php:22
#0 /trace-contents.php(37): App\Exc\UsesT->renamed(9)
#1 /trace-contents.php(63): {closure:/trace-contents.php:37}()
#2 {main}
{"line":37,"function":"renamed","class":"App\\Exc\\UsesT","type":"->","args":[9]}
{"line":63,"function":"{closure:%s:37}","args":[]}
--- 9
Exception|ref|0|trace-contents.php:25
#0 /trace-contents.php(38): App\Exc\byRef(Array)
#1 /trace-contents.php(63): {closure:/trace-contents.php:38}()
#2 {main}
{"line":38,"function":"App\\Exc\\byRef","args":[[1]]}
{"line":63,"function":"{closure:%s:38}","args":[]}
--- 10
Exception|def|0|trace-contents.php:26
#0 /trace-contents.php(39): App\Exc\defaults(1)
#1 /trace-contents.php(63): {closure:/trace-contents.php:39}()
#2 {main}
{"line":39,"function":"App\\Exc\\defaults","args":[1]}
{"line":63,"function":"{closure:%s:39}","args":[]}
--- 11
Exception|def|0|trace-contents.php:26
#0 /trace-contents.php(40): App\Exc\defaults(1, 2, 3, 4, 5)
#1 /trace-contents.php(63): {closure:/trace-contents.php:40}()
#2 {main}
{"line":40,"function":"App\\Exc\\defaults","args":[1,2,3,4,5]}
{"line":63,"function":"{closure:%s:40}","args":[]}
--- 12
Exception|def|0|trace-contents.php:26
#0 /trace-contents.php(41): App\Exc\defaults(1, 2, 3)
#1 /trace-contents.php(63): {closure:/trace-contents.php:41}()
#2 {main}
{"line":41,"function":"App\\Exc\\defaults","args":[1,2,3]}
{"line":63,"function":"{closure:%s:41}","args":[]}
--- 13
Exception|s|0|trace-contents.php:27
#0 /trace-contents.php(42): App\Exc\secret(Object(SensitiveParameterValue), 'me')
#1 /trace-contents.php(63): {closure:/trace-contents.php:42}()
#2 {main}
{"line":42,"function":"App\\Exc\\secret","args":[{},"me"]}
{"line":63,"function":"{closure:%s:42}","args":[]}
--- 14
Exception|map 1|0|trace-contents.php:43
#0 [internal function]: {closure:{closure:/trace-contents.php:43}:43}(1)
#1 /trace-contents.php(43): array_map(Object(Closure), Array)
#2 /trace-contents.php(63): {closure:/trace-contents.php:43}()
#3 {main}
{"function":"{closure:{closure:%s:43}:43}","args":[1]}
{"line":43,"function":"array_map","args":[{},[1]]}
{"line":63,"function":"{closure:%s:43}","args":[]}
--- 15
Exception|msg|-4|trace-contents.php:24
#0 /trace-contents.php(44): App\Exc\thrower('changed', 2, 3)
#1 /trace-contents.php(63): {closure:/trace-contents.php:44}()
#2 {main}
{"line":44,"function":"App\\Exc\\thrower","args":["changed",2,3]}
{"line":63,"function":"{closure:%s:44}","args":[]}
--- 16
Exception|sort|0|trace-contents.php:45
#0 [internal function]: {closure:{closure:/trace-contents.php:45}:45}(3, 1)
#1 /trace-contents.php(45): usort(Array, Object(Closure))
#2 /trace-contents.php(63): {closure:/trace-contents.php:45}()
#3 {main}
{"function":"{closure:{closure:%s:45}:45}","args":[3,1]}
{"line":45,"function":"usort","args":[[3,1,2],{}]}
{"line":63,"function":"{closure:%s:45}","args":[]}
--- 17
DivisionByZeroError|Division by zero|0|trace-contents.php:46
#0 /trace-contents.php(46): intdiv(1, 0)
#1 /trace-contents.php(63): {closure:/trace-contents.php:46}()
#2 {main}
{"line":46,"function":"intdiv","args":[1,0]}
{"line":63,"function":"{closure:%s:46}","args":[]}
--- 18
ArgumentCountError|strlen() expects exactly 1 argument, 0 given|0|trace-contents.php:47
#0 /trace-contents.php(47): strlen()
#1 /trace-contents.php(63): {closure:/trace-contents.php:47}()
#2 {main}
{"line":47,"function":"strlen","args":[]}
{"line":63,"function":"{closure:%s:47}","args":[]}
--- 19
TypeError|strlen(): Argument #1 ($string) must be of type string, array given|0|trace-contents.php:48
#0 /trace-contents.php(63): {closure:/trace-contents.php:48}()
#1 {main}
{"line":63,"function":"{closure:%s:48}","args":[]}
--- 20
TypeError|App\Exc\typed(): Argument #1 ($i) must be of type int, string given, called in %s on line 49|0|trace-contents.php:62
#0 /trace-contents.php(49): App\Exc\typed('x')
#1 /trace-contents.php(63): {closure:/trace-contents.php:49}()
#2 {main}
{"line":49,"function":"App\\Exc\\typed","args":["x"]}
{"line":63,"function":"{closure:%s:49}","args":[]}
--- 21
DivisionByZeroError|Modulo by zero|0|trace-contents.php:50
#0 /trace-contents.php(63): {closure:/trace-contents.php:50}()
#1 {main}
{"line":63,"function":"{closure:%s:50}","args":[]}
--- 22
Error|Call to undefined function undefined_fn()|0|trace-contents.php:51
#0 /trace-contents.php(63): {closure:/trace-contents.php:51}()
#1 {main}
{"line":63,"function":"{closure:%s:51}","args":[]}
--- 23
Error|Class "App\Exc\Missing" not found|0|trace-contents.php:52
#0 /trace-contents.php(63): {closure:/trace-contents.php:52}()
#1 {main}
{"line":63,"function":"{closure:%s:52}","args":[]}
--- 24
ValueError|array_chunk(): Argument #2 ($length) must be greater than 0|0|trace-contents.php:53
#0 /trace-contents.php(53): array_chunk(Array, 0)
#1 /trace-contents.php(63): {closure:/trace-contents.php:53}()
#2 {main}
{"line":53,"function":"array_chunk","args":[[1],0]}
{"line":63,"function":"{closure:%s:53}","args":[]}
--- 25
Exception|in eval|0|trace-contents.php(54) : eval()'d code:1
#0 /trace-contents.php(54): eval()
#1 /trace-contents.php(63): {closure:/trace-contents.php:54}()
#2 {main}
{"line":54,"function":"eval"}
{"line":63,"function":"{closure:%s:54}","args":[]}
--- 26
Exception@anonymous|anon|0|trace-contents.php:55
#0 /trace-contents.php(63): {closure:/trace-contents.php:55}()
#1 {main}
{"line":63,"function":"{closure:%s:55}","args":[]}
--- 27
ErrorException|ee|1|file.php:42
#0 /trace-contents.php(56): {closure:{closure:/trace-contents.php:56}:56}()
#1 /trace-contents.php(63): {closure:/trace-contents.php:56}()
#2 {main}
{"line":56,"function":"{closure:{closure:%s:56}:56}","args":[]}
{"line":63,"function":"{closure:%s:56}","args":[]}
--- 28
JsonException|Syntax error|4|trace-contents.php:57
#0 /trace-contents.php(57): json_decode('{', NULL, 512, 4194304)
#1 /trace-contents.php(63): {closure:/trace-contents.php:57}()
#2 {main}
{"line":57,"function":"json_decode","args":["{",null,512,4194304]}
{"line":63,"function":"{closure:%s:57}","args":[]}
--- 29
App\Exc\MyError|fail refl|7|trace-contents.php:14
#0 [internal function]: App\Exc\Base->fail('refl')
#1 /trace-contents.php(58): ReflectionMethod->invoke(Object(App\Exc\Child), 'refl')
#2 /trace-contents.php(63): {closure:/trace-contents.php:58}()
#3 {main}
{"function":"fail","class":"App\\Exc\\Base","type":"->","args":["refl"]}
{"line":58,"function":"invoke","class":"ReflectionMethod","type":"->","args":[{},"refl"]}
{"line":63,"function":"{closure:%s:58}","args":[]}
--- 30
Exception|gen|0|trace-contents.php:59
#0 [internal function]: {closure:{closure:/trace-contents.php:59}:59}()
#1 /trace-contents.php(59): iterator_to_array(Object(Generator))
#2 /trace-contents.php(63): {closure:/trace-contents.php:59}()
#3 {main}
{"function":"{closure:{closure:%s:59}:59}","args":[]}
{"line":59,"function":"iterator_to_array","args":[{}]}
{"line":63,"function":"{closure:%s:59}","args":[]}
