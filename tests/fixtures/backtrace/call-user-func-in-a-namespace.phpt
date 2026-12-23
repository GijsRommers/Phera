--TEST--
call_user_func() in a namespace is a call of the built-in, with its own frame
--FILE--
<?php
// In a namespace `call_user_func()` may mean `App\call_user_func()`, so PHP
// calls the built-in, which has its own frame. The global name is an operator.
namespace App;

class Text { public function __toString() { return '5'; } }
class Service
{
    public function run($value = null) { throw new \Exception('run'); }
    public static function make($value = null) { throw new \Exception('make'); }
    public function __invoke() { throw new \Exception('invoke'); }
    private function hidden($value) { trace(); return $value; }
    public function open() { return call_user_func([$this, 'hidden'], 3); }
}
function fail($value = null) { throw new \Exception('fail'); }
function trace() {
    foreach (array_slice(debug_backtrace(), 1) as $frame) {
        echo $frame['function'], '(', count($frame['args']), ')', isset($frame['line']) ? ':' . $frame['line'] : ' [internal]', ' ';
    }
    echo "\n";
}
function show(callable $call) {
    try {
        $call();
    } catch (\Throwable $error) {
        echo $error->getMessage(), "\n";
        foreach ($error->getTrace() as $index => $frame) {
            if ($frame['function'] === 'App\show') break;
            echo "  #$index ", $frame['function'], ' ', json_encode($frame['args']), ' ', isset($frame['line']) ? 'line ' . $frame['line'] : '[internal]', "\n";
        }
    }
}
function counted(int $first, ...$more) { $first = 9; trace(); return count($more); }
function chain($n) { if (!$n) { trace(); return 0; } return call_user_func('App\chain', $n - 1) + 1; }

$service = new Service;
show(function () { call_user_func('App\fail'); });
show(function () { return \call_user_func('App\fail', 1); });
show(function () { call_user_func('App\Service::make', 1); });
show(function () use ($service) { call_user_func([$service, 'run'], 1); });
show(function () use ($service) { call_user_func($service); });
show(function () { call_user_func(fn() => fail()); });
show(function () { call_user_func_array('App\fail', [1]); });
show(function () { call_user_func(callback: 'App\fail', value: 1); });
show(function () { \call_user_func(...['App\fail', 3]); });
show(function () { call_user_func('App\missing', 1); });
show(function () { call_user_func('App\counted', 'x'); });
show(function () { call_user_func('intdiv', 1, 0); });

echo call_user_func('App\counted', 1, 2, 3), call_user_func_array('App\counted', [1, 2]), "\n";
echo $service->open(), chain(2), "\n";
echo call_user_func(fn(string $text) => $text . '!', new Text), call_user_func('strrev', 'cba'), "\n";
foreach (call_user_func(function () { yield 1; trace(); yield 2; }) as $value) echo $value, "\n";
set_error_handler(function ($level, $message) { echo "[$message] "; trace(); return true; });
call_user_func(function () { echo $nowhere; });
call_user_func('trim', null);
call_user_func(function (&$value) { $value = 1; }, 2);
?>
--EXPECTF--
fail
  #0 App\fail [] [internal]
  #1 call_user_func ["App\\fail"] line 37
  #2 {closure:%s:37} [] line 24
fail
  #0 App\fail [1] line 38
  #1 {closure:%s:38} [] line 24
make
  #0 make [1] [internal]
  #1 call_user_func ["App\\Service::make",1] line 39
  #2 {closure:%s:39} [] line 24
run
  #0 run [1] [internal]
  #1 call_user_func [[{},"run"],1] line 40
  #2 {closure:%s:40} [] line 24
invoke
  #0 __invoke [] [internal]
  #1 call_user_func [{}] line 41
  #2 {closure:%s:41} [] line 24
fail
  #0 App\fail [] line 42
  #1 {closure:{closure:%s:42}:42} [] [internal]
  #2 call_user_func [{}] line 42
  #3 {closure:%s:42} [] line 24
fail
  #0 App\fail [1] [internal]
  #1 call_user_func_array ["App\\fail",[1]] line 43
  #2 {closure:%s:43} [] line 24
fail
  #0 App\fail [1] [internal]
  #1 call_user_func {"0":"App\\fail","value":1} line 44
  #2 {closure:%s:44} [] line 24
fail
  #0 App\fail [3] [internal]
  #1 call_user_func ["App\\fail",3] line 45
  #2 {closure:%s:45} [] line 24
call_user_func(): Argument #1 ($callback) must be a valid callback, function "App\missing" not found or invalid function name
  #0 call_user_func ["App\\missing",1] line 46
  #1 {closure:%s:46} [] line 24
App\counted(): Argument #1 ($first) must be of type int, string given
  #0 App\counted ["x"] [internal]
  #1 call_user_func ["App\\counted","x"] line 47
  #2 {closure:%s:47} [] line 24
Division by zero
  #0 intdiv [1,0] [internal]
  #1 call_user_func ["intdiv",1,0] line 48
  #2 {closure:%s:48} [] line 24
App\counted(3) [internal] call_user_func(4):50 
2App\counted(2) [internal] call_user_func_array(2):50 
1
hidden(1) [internal] call_user_func(2):13 open(0):51 
3App\chain(1) [internal] call_user_func(2):34 App\chain(1) [internal] call_user_func(2):34 App\chain(1):51 
2
5!abc
1
{closure:%s:53}(0):53 
2
[Undefined variable $nowhere] {closure:%s:54}(4):55 {closure:%s:55}(0) [internal] call_user_func(1):55 
[trim(): Passing null to parameter #1 ($string) of type string is deprecated] {closure:%s:54}(4) [internal] trim(1) [internal] call_user_func(2):56 
[{closure:%s:57}(): Argument #1 ($value) must be passed by reference, value given] {closure:%s:54}(4) [internal] call_user_func(2):57
