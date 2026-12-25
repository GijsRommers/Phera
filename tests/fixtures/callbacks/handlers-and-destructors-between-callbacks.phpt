--TEST--
Error handlers and destructors run before a built-in goes on
--FILE--
<?php
// A warning of the built-in reaches the handler before the next callback,
// and a destructor runs before the built-in takes the result.
class Noisy
{
    public function __construct(public string $name) {}
    public function __destruct()
    {
        echo '~', $this->name;
        foreach (debug_backtrace() as $frame) { echo ' ', preg_replace('/:.*/', '', $frame['function']); }
        echo "\n";
    }
}
function attempt(Closure $call): void
{
    try {
        echo json_encode($call()), "\n";
    } catch (Throwable $error) {
        echo $error->getMessage(), "\n";
        foreach ($error->getTrace() as $frame) {
            echo '  ', isset($frame['line']) ? 'line' : 'internal', ' ', preg_replace('/:.*/', '', $frame['function']), "\n";
        }
    }
}
$throws = false;
set_error_handler(function (int $level, string $message) use (&$throws) {
    echo "[$message]";
    foreach (debug_backtrace() as $frame) { echo ' ', preg_replace('/:.*/', '', $frame['function']); }
    echo "\n";
    if ($throws) { throw new RuntimeException('from the handler'); }
    return true;
});
foreach ([false, true] as $throws) {
    foreach (['array_filter', 'array_find', 'array_any', 'array_all'] as $name) {
        attempt(fn () => $name([1, 2], function ($value) { echo "call $value\n"; $local = new Noisy("local $value"); return NAN; }));
    }
    attempt(function () {
        $list = [2, 1, 3];
        usort($list, function ($left, $right) { echo "$left-$right "; return $left > $right; });
        return $list;
    });
}
$throws = false;
attempt(fn () => array_map(function ($value) { $local = new Noisy("map $value"); return $value; }, [1, 2]));
attempt(fn () => array_reduce([1, 2], function ($carry, $value) { echo "reduce $value\n"; return new Noisy("carry $value"); }, new Noisy('initial'))->name);
attempt(function () {
    $list = [new Noisy('first'), new Noisy('second')];
    array_walk($list, function (&$value, $key) { $value = $key; echo "walked $key\n"; });
    return $list;
});
--EXPECT--
call 1
~local 1 __destruct array_filter {closure attempt
[unexpected NAN value was coerced to bool] {closure array_filter {closure attempt
call 2
~local 2 __destruct array_filter {closure attempt
[unexpected NAN value was coerced to bool] {closure array_filter {closure attempt
[1,2]
call 1
~local 1 __destruct array_find {closure attempt
[unexpected NAN value was coerced to bool] {closure array_find {closure attempt
1
call 1
~local 1 __destruct array_any {closure attempt
[unexpected NAN value was coerced to bool] {closure array_any {closure attempt
true
call 1
~local 1 __destruct array_all {closure attempt
[unexpected NAN value was coerced to bool] {closure array_all {closure attempt
call 2
~local 2 __destruct array_all {closure attempt
[unexpected NAN value was coerced to bool] {closure array_all {closure attempt
true
2-1 [usort(): Returning bool from comparison function is deprecated, return an integer less than, equal to, or greater than zero] {closure usort {closure attempt
3-1 2-3 3-2 [1,2,3]
call 1
~local 1 __destruct array_filter {closure attempt
[unexpected NAN value was coerced to bool] {closure array_filter {closure attempt
from the handler
  internal {closure
  line array_filter
  line {closure
  line attempt
call 1
~local 1 __destruct array_find {closure attempt
[unexpected NAN value was coerced to bool] {closure array_find {closure attempt
from the handler
  internal {closure
  line array_find
  line {closure
  line attempt
call 1
~local 1 __destruct array_any {closure attempt
[unexpected NAN value was coerced to bool] {closure array_any {closure attempt
from the handler
  internal {closure
  line array_any
  line {closure
  line attempt
call 1
~local 1 __destruct array_all {closure attempt
[unexpected NAN value was coerced to bool] {closure array_all {closure attempt
from the handler
  internal {closure
  line array_all
  line {closure
  line attempt
2-1 [usort(): Returning bool from comparison function is deprecated, return an integer less than, equal to, or greater than zero] {closure usort {closure attempt
from the handler
  internal {closure
  line usort
  line {closure
  line attempt
~map 1 __destruct array_map {closure attempt
~map 2 __destruct array_map {closure attempt
[1,2]
reduce 1
reduce 2
~carry 1 __destruct array_reduce {closure attempt
~initial __destruct {closure attempt
~carry 2 __destruct {closure attempt
"carry 2"
~first __destruct {closure array_walk {closure attempt
walked 0
~second __destruct {closure array_walk {closure attempt
walked 1
[0,1]
