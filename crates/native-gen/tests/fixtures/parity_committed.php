<?php
declare(strict_types=1);

function inner(int $n): int { return $n + 1; }
function chain(int $n): int { return inner($n) * 2; }
function traceLeaf($box) {
    $box->total = $box->total + 1;
    return debug_backtrace(DEBUG_BACKTRACE_IGNORE_ARGS);
}
function traceMiddle($box) { return traceLeaf($box); }
function traceOuter($box) { return traceMiddle($box); }
function boom($box) {
    $box->total = $box->total + 1;
    throw new Exception('boom');
}
function forwardBoom($box) { return boom($box); }
function linesOf($frames) {
    foreach ($frames as $frame) {
        echo basename($frame['file']), ':', $frame['line'], ' ', $frame['function'], "\n";
    }
}
class Box {
    public int $total = 0;
    public function add(int $n): int {
        $this->total = $this->total + $n;
        return chain($n) + $this->total;
    }
    public static function called() { return static::class . '/' . get_called_class(); }
}
class Other extends Box {
    public function add(int $n): int { return $n * 3; }
}
function dispatch($box, $n) { return $box->add($n) + 1; }
function wrong($box): int {
    $box->total = $box->total + 1;
    return 'oops';
}
function badReturn($box) { return wrong($box); }
function badParam($n) { return inner($n); }
function callback($fn, $v) { return $fn($v); }
function mutate($a) {
    foreach ($a as $k => $v) { $a[] = $k + $v; }
    return $a;
}
function deep($n) { return $n === 0 ? 1 : deep($n - 1) + 1; }
$box = new Box;
$other = new Other;
foreach ([$box, $box, $other, $other, $box] as $b) echo dispatch($b, 3), "\n";
linesOf(traceOuter($box));
try { forwardBoom($box); }
catch (Exception $e) { echo $e->getLine(), "\n"; linesOf($e->getTrace()); }
finally { echo 'finally ', $box->total, "\n"; }
try { badReturn($box); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
try { badParam([]); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
echo $box->total, ' ', Other::called(), ' ', callback('chain', 8), "\n";
echo json_encode(mutate([2,4])), ' ', deep(100), "\n";
class D {
    function __construct(public int $id) {}
    function __destruct() { echo 'drop ', $this->id, "\n"; }
}
function lifetime() { $a = new D(1); $b = clone $a; $b->id = 2; unset($a); echo "between\n"; }
lifetime();
function regexLeaf($box, $pattern) {
    $box->total = $box->total + 1;
    return preg_match($pattern, 'a');
}
function regexCaller($box, $pattern) { return regexLeaf($box, $pattern); }
set_error_handler(function ($severity, $message) { echo "warning\n"; return true; });
foreach (['/a/', '/[/', '/a/'] as $pattern) {
    var_dump(regexCaller($box, $pattern));
    echo $box->total, "\n";
}
restore_error_handler();
