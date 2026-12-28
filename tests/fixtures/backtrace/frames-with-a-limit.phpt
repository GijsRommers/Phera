--TEST--
debug_backtrace() with a limit: names, objects and arguments of every kind of call
--FILE--
<?php
namespace App;
function show(string $what, array $trace): void {
    echo "$what\n";
    foreach ($trace as $frame) {
        $frame['file'] = isset($frame['file']) ? basename($frame['file']) : '-';
        if (isset($frame['object'])) $frame['object'] = '#' . basename(str_replace('\\', '/', strstr($frame['object']::class, '@', true) ?: $frame['object']::class));
        if (isset($frame['args'])) $frame['args'] = array_map(fn ($a) => is_object($a) ? $a::class : $a, $frame['args']);
        echo '  ', preg_replace('~@anonymous.*?::~', '@anonymous::', preg_replace('~[^"]*@anonymous[^"]*~', 'anonymous', json_encode($frame, JSON_UNESCAPED_SLASHES))), "\n";
    }
}
trait Named { function fromTrait($a, $b = 2) { return debug_backtrace(DEBUG_BACKTRACE_PROVIDE_OBJECT, 2); } static function still() { return debug_backtrace(0, 2); } }
abstract class Base { function caller(...$x) { return $this->inner(...$x); } abstract function inner($p); }
class Model extends Base {
    use Named { fromTrait as renamed; }
    function inner($p, $q = null) { $q = 'changed'; return debug_backtrace(DEBUG_BACKTRACE_PROVIDE_OBJECT, 2); }
    function secret(#[\SensitiveParameter] $password, $user) { return debug_backtrace(0, 1); }
    function trait($x) { return $this->fromTrait($x); }
    function alias() { return $this->renamed(1, 2, 3); }
    static function make($n) { return static::made($n, [$n]); }
    static function made($n, array $list) { return debug_backtrace(DEBUG_BACKTRACE_PROVIDE_OBJECT, 2); }
    function ref(&$r) { $r++; return debug_backtrace(0, 1); }
    function named(int $a = 1, int $b = 2, ...$more) { return debug_backtrace(0, 1); }
    function name() { [, $caller] = debug_backtrace(DEBUG_BACKTRACE_IGNORE_ARGS, 2); return $caller['function']; }
    function __call($name, $arguments) { return debug_backtrace(DEBUG_BACKTRACE_PROVIDE_OBJECT, 2); }
    function closure() { return (function ($c) { return debug_backtrace(DEBUG_BACKTRACE_PROVIDE_OBJECT, 2); })('c'); }
    function mapped() { return array_map(fn ($v) => debug_backtrace(DEBUG_BACKTRACE_IGNORE_ARGS, 3), [1])[0]; }
}
function plain($a) { return debug_backtrace(0, 5); }
function none() { return debug_backtrace(); }
function test() {
    $m = new Model; $r = 1;
    show('surplus', $m->caller(1, 2, 3)); show('sensitive', $m->secret('hunter2', 'me')); show('trait', $m->trait('x')); show('alias', $m->alias());
    show('static', Model::make(5)); show('static of a trait', Model::still()); show('reference', $m->ref($r)); show('named', $m->named(b: 4)); show('named more', $m->named(1, 2, c: 3));
    show('magic', $m->missing(1, 'k')); show('closure', $m->closure()); show('mapped', $m->mapped());
    show('bound', \Closure::bind(fn ($z) => debug_backtrace(DEBUG_BACKTRACE_PROVIDE_OBJECT, 1), $m, Model::class)('z'));
    show('callable', (plain(...))('p')); show('named function', plain('q')); show('no arguments', none());
    show('anonymous', (new class extends Model { function inner($p, $q = 1) { return debug_backtrace(DEBUG_BACKTRACE_PROVIDE_OBJECT, 2); } })->caller('an'));
    echo $m->name(), "\n";
    $trace = plain([1, 2]); $trace[0]['args'][0][] = 3; $trace[] = 1; show('written', array_slice($trace, 0, 1)); show('again', array_slice(plain([1, 2]), 0, 1));
}
for ($i = 0; $i < 2; $i++) test();
--EXPECT--
surplus
  {"file":"frames-with-a-limit.php","line":13,"function":"inner","class":"App\\Model","object":"#Model","type":"->","args":[1,"changed",3]}
  {"file":"frames-with-a-limit.php","line":33,"function":"caller","class":"App\\Base","object":"#Model","type":"->","args":[1,2,3]}
sensitive
  {"file":"frames-with-a-limit.php","line":33,"function":"secret","class":"App\\Model","type":"->","args":["SensitiveParameterValue","me"]}
trait
  {"file":"frames-with-a-limit.php","line":18,"function":"fromTrait","class":"App\\Model","object":"#Model","type":"->","args":["x"]}
  {"file":"frames-with-a-limit.php","line":33,"function":"trait","class":"App\\Model","object":"#Model","type":"->","args":["x"]}
alias
  {"file":"frames-with-a-limit.php","line":19,"function":"renamed","class":"App\\Model","object":"#Model","type":"->","args":[1,2,3]}
  {"file":"frames-with-a-limit.php","line":33,"function":"alias","class":"App\\Model","object":"#Model","type":"->","args":[]}
static
  {"file":"frames-with-a-limit.php","line":20,"function":"made","class":"App\\Model","type":"::","args":[5,[5]]}
  {"file":"frames-with-a-limit.php","line":34,"function":"make","class":"App\\Model","type":"::","args":[5]}
static of a trait
  {"file":"frames-with-a-limit.php","line":34,"function":"still","class":"App\\Model","type":"::","args":[]}
  {"file":"frames-with-a-limit.php","line":42,"function":"App\\test","args":[]}
reference
  {"file":"frames-with-a-limit.php","line":34,"function":"ref","class":"App\\Model","type":"->","args":[2]}
named
  {"file":"frames-with-a-limit.php","line":34,"function":"named","class":"App\\Model","type":"->","args":[1,4]}
named more
  {"file":"frames-with-a-limit.php","line":34,"function":"named","class":"App\\Model","type":"->","args":{"0":1,"1":2,"c":3}}
magic
  {"file":"frames-with-a-limit.php","line":35,"function":"__call","class":"App\\Model","object":"#Model","type":"->","args":["missing",[1,"k"]]}
  {"file":"frames-with-a-limit.php","line":42,"function":"App\\test","args":[]}
closure
  {"file":"frames-with-a-limit.php","line":26,"function":"{closure:App\\Model::closure():26}","class":"App\\Model","object":"#Model","type":"->","args":["c"]}
  {"file":"frames-with-a-limit.php","line":35,"function":"closure","class":"App\\Model","object":"#Model","type":"->","args":[]}
mapped
  {"function":"{closure:App\\Model::mapped():27}","class":"App\\Model","type":"->","file":"-"}
  {"file":"frames-with-a-limit.php","line":27,"function":"array_map"}
  {"file":"frames-with-a-limit.php","line":35,"function":"mapped","class":"App\\Model","type":"->"}
bound
  {"file":"frames-with-a-limit.php","line":36,"function":"{closure:App\\test():36}","class":"App\\Model","object":"#Model","type":"->","args":["z"]}
callable
  {"file":"frames-with-a-limit.php","line":37,"function":"App\\plain","args":["p"]}
  {"file":"frames-with-a-limit.php","line":42,"function":"App\\test","args":[]}
named function
  {"file":"frames-with-a-limit.php","line":37,"function":"App\\plain","args":["q"]}
  {"file":"frames-with-a-limit.php","line":42,"function":"App\\test","args":[]}
no arguments
  {"file":"frames-with-a-limit.php","line":37,"function":"App\\none","args":[]}
  {"file":"frames-with-a-limit.php","line":42,"function":"App\\test","args":[]}
anonymous
  {"file":"frames-with-a-limit.php","line":13,"function":"inner","class":"anonymous","object":"#Model","type":"->","args":["an"]}
  {"file":"frames-with-a-limit.php","line":38,"function":"caller","class":"App\\Base","object":"#Model","type":"->","args":["an"]}
App\test
written
  {"file":"frames-with-a-limit.php","line":40,"function":"App\\plain","args":[[1,2,3]]}
again
  {"file":"frames-with-a-limit.php","line":40,"function":"App\\plain","args":[[1,2]]}
surplus
  {"file":"frames-with-a-limit.php","line":13,"function":"inner","class":"App\\Model","object":"#Model","type":"->","args":[1,"changed",3]}
  {"file":"frames-with-a-limit.php","line":33,"function":"caller","class":"App\\Base","object":"#Model","type":"->","args":[1,2,3]}
sensitive
  {"file":"frames-with-a-limit.php","line":33,"function":"secret","class":"App\\Model","type":"->","args":["SensitiveParameterValue","me"]}
trait
  {"file":"frames-with-a-limit.php","line":18,"function":"fromTrait","class":"App\\Model","object":"#Model","type":"->","args":["x"]}
  {"file":"frames-with-a-limit.php","line":33,"function":"trait","class":"App\\Model","object":"#Model","type":"->","args":["x"]}
alias
  {"file":"frames-with-a-limit.php","line":19,"function":"renamed","class":"App\\Model","object":"#Model","type":"->","args":[1,2,3]}
  {"file":"frames-with-a-limit.php","line":33,"function":"alias","class":"App\\Model","object":"#Model","type":"->","args":[]}
static
  {"file":"frames-with-a-limit.php","line":20,"function":"made","class":"App\\Model","type":"::","args":[5,[5]]}
  {"file":"frames-with-a-limit.php","line":34,"function":"make","class":"App\\Model","type":"::","args":[5]}
static of a trait
  {"file":"frames-with-a-limit.php","line":34,"function":"still","class":"App\\Model","type":"::","args":[]}
  {"file":"frames-with-a-limit.php","line":42,"function":"App\\test","args":[]}
reference
  {"file":"frames-with-a-limit.php","line":34,"function":"ref","class":"App\\Model","type":"->","args":[2]}
named
  {"file":"frames-with-a-limit.php","line":34,"function":"named","class":"App\\Model","type":"->","args":[1,4]}
named more
  {"file":"frames-with-a-limit.php","line":34,"function":"named","class":"App\\Model","type":"->","args":{"0":1,"1":2,"c":3}}
magic
  {"file":"frames-with-a-limit.php","line":35,"function":"__call","class":"App\\Model","object":"#Model","type":"->","args":["missing",[1,"k"]]}
  {"file":"frames-with-a-limit.php","line":42,"function":"App\\test","args":[]}
closure
  {"file":"frames-with-a-limit.php","line":26,"function":"{closure:App\\Model::closure():26}","class":"App\\Model","object":"#Model","type":"->","args":["c"]}
  {"file":"frames-with-a-limit.php","line":35,"function":"closure","class":"App\\Model","object":"#Model","type":"->","args":[]}
mapped
  {"function":"{closure:App\\Model::mapped():27}","class":"App\\Model","type":"->","file":"-"}
  {"file":"frames-with-a-limit.php","line":27,"function":"array_map"}
  {"file":"frames-with-a-limit.php","line":35,"function":"mapped","class":"App\\Model","type":"->"}
bound
  {"file":"frames-with-a-limit.php","line":36,"function":"{closure:App\\test():36}","class":"App\\Model","object":"#Model","type":"->","args":["z"]}
callable
  {"file":"frames-with-a-limit.php","line":37,"function":"App\\plain","args":["p"]}
  {"file":"frames-with-a-limit.php","line":42,"function":"App\\test","args":[]}
named function
  {"file":"frames-with-a-limit.php","line":37,"function":"App\\plain","args":["q"]}
  {"file":"frames-with-a-limit.php","line":42,"function":"App\\test","args":[]}
no arguments
  {"file":"frames-with-a-limit.php","line":37,"function":"App\\none","args":[]}
  {"file":"frames-with-a-limit.php","line":42,"function":"App\\test","args":[]}
anonymous
  {"file":"frames-with-a-limit.php","line":13,"function":"inner","class":"anonymous","object":"#Model","type":"->","args":["an"]}
  {"file":"frames-with-a-limit.php","line":38,"function":"caller","class":"App\\Base","object":"#Model","type":"->","args":["an"]}
App\test
written
  {"file":"frames-with-a-limit.php","line":40,"function":"App\\plain","args":[[1,2,3]]}
again
  {"file":"frames-with-a-limit.php","line":40,"function":"App\\plain","args":[[1,2]]}
