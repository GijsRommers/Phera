--TEST--
__invoke() and call() of a closure in traces, with the arguments as they came
--FILE--
<?php
function show(): void
{
    foreach (array_slice(debug_backtrace(), 1) as $entry) {
        $function = str_contains($entry['function'], '{closure') ? '{closure}' : $entry['function'];
        echo $entry['class'] ?? '', $entry['type'] ?? '', $function, '(', json_encode($entry['args']), ') ';
        echo isset($entry['object']) ? $entry['object']::class : '-', ' ', $entry['line'] ?? 'no line', "\n";
    }
}
function plain($a, $b = 5) { $a = 'changed'; show(); }
class Service
{
    public function run($a, ...$rest) { $a = 'changed'; show(); }
    public static function make($a) { show(); }
}
$closure = function ($a) { $a = 'changed'; show(); };
$service = new Service;
for ($i = 0; $i < 2; ++$i) {
    $closure->__invoke($i);
    $closure->call($service, $i);
    $plain = plain(...);
    $plain->__invoke($i);
    plain(...)->__invoke($i);
    plain(...)->__invoke(...[$i]);
    $plain->__invoke(b: 1, a: $i);
    $service->run(...)->__invoke($i);
    $service->run(...)->__invoke($i, 2, 3);
    $service->run(...)->__invoke(a: $i);
    Service::make(...)->__invoke($i);
    $bound = Closure::bind($plain, new ArrayObject);
    $bound($i);
    $bound->__invoke($i);
}
$thrower = function (int $a) { throw new Exception("thrown $a"); };
foreach ([1, 'x'] as $argument) {
    foreach (['__invoke', 'call'] as $method) {
        try {
            $method === 'call' ? $thrower->call($service, $argument) : $thrower->__invoke($argument);
        } catch (Throwable $error) {
            echo $error::class, ' ', preg_replace(['~\{closure:[^}]*\}~', '~called in \S+~', '~ /\S+\((\d+)\)~'], ['{closure}', 'called', ' line $1'], $error->getMessage() . "\n" . $error->getTraceAsString()), "\n";
        }
    }
}
--EXPECT--
{closure}(["changed"]) - 19
Closure->__invoke([0]) Closure 19
Service->{closure}(["changed"]) Service no line
Closure->call([{},0]) Closure 20
plain(["changed"]) - 22
Closure->__invoke([0]) Closure 22
plain(["changed"]) - 23
Closure->__invoke([0]) Closure 23
plain(["changed"]) - 24
Closure->__invoke([0]) Closure 24
plain(["changed",1]) - 25
Closure->__invoke([0,1]) Closure 25
Service->run(["changed"]) Service 26
Closure->__invoke([0]) Closure 26
Service->run(["changed",2,3]) Service 27
Closure->__invoke([0,2,3]) Closure 27
Service->run(["changed"]) Service 28
Closure->__invoke([0]) Closure 28
Service::make([0]) - 29
Closure->__invoke([0]) Closure 29
Closure->plain(["changed"]) ArrayObject 31
Closure->plain(["changed"]) ArrayObject 32
Closure->__invoke([0]) Closure 32
{closure}(["changed"]) - 19
Closure->__invoke([1]) Closure 19
Service->{closure}(["changed"]) Service no line
Closure->call([{},1]) Closure 20
plain(["changed"]) - 22
Closure->__invoke([1]) Closure 22
plain(["changed"]) - 23
Closure->__invoke([1]) Closure 23
plain(["changed"]) - 24
Closure->__invoke([1]) Closure 24
plain(["changed",1]) - 25
Closure->__invoke([1,1]) Closure 25
Service->run(["changed"]) Service 26
Closure->__invoke([1]) Closure 26
Service->run(["changed",2,3]) Service 27
Closure->__invoke([1,2,3]) Closure 27
Service->run(["changed"]) Service 28
Closure->__invoke([1]) Closure 28
Service::make([1]) - 29
Closure->__invoke([1]) Closure 29
Closure->plain(["changed"]) ArrayObject 31
Closure->plain(["changed"]) ArrayObject 32
Closure->__invoke([1]) Closure 32
Exception thrown 1
#0 line 38: {closure}(1)
#1 line 38: Closure->__invoke(1)
#2 {main}
Exception thrown 1
#0 [internal function]: Service->{closure}(1)
#1 line 38: Closure->call(Object(Service), 1)
#2 {main}
TypeError {closure}(): Argument #1 ($a) must be of type int, string given
#0 line 38: {closure}('x')
#1 line 38: Closure->__invoke('x')
#2 {main}
TypeError Service::{closure}(): Argument #1 ($a) must be of type int, string given
#0 [internal function]: Service->{closure}('x')
#1 line 38: Closure->call(Object(Service), 'x')
#2 {main}
