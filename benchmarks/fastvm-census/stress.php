<?php
declare(strict_types=1);
class Marker {
    public function __construct(public string $id) {}
    public function __destruct() { echo "drop $this->id\n"; }
}
class DynamicTarget {
    public int $n = 0;
    public function __get(string $name): int { return ++$this->n; }
    public function __call(string $name, array $args): int {
        echo implode('/', array_column(debug_backtrace(DEBUG_BACKTRACE_IGNORE_ARGS), 'function')), "\n";
        return $args[0] + $this->n;
    }
}
function mixedLoop(DynamicTarget $obj, array &$shared, bool $fail = false): int {
    $local = 0;
    $marker = new Marker("first");
    set_error_handler(function(int $level, string $msg) use (&$local, $obj) {
        $local += 7;
        $obj->n += 2;
        return true;
    });
    try {
        $saved = $shared;
        $ref =& $shared[0];
        $name = 'compute';
        for ($i=0; $i<40; ++$i) {
            $s = mb_substr('ab12cd', 1, 4);
            preg_match('/([0-9]+)/', $s, $matches);
            $local += (int)$matches[1];
            if ($i === 6) { $unused = $saved[97]; }
            if ($i === 8) { $marker = new Marker("second"); }
            $ref += $obj->magic;
            if ($i === 19) {
                $local += $obj->$name($i);
                if ($fail) { throw new RuntimeException("at $i"); }
            }
        }
        return $local;
    } finally {
        restore_error_handler();
        echo "finally $local $ref $saved[0]\n";
    }
}
function recur(int $n): int {
    if ($n >= 100) throw new OverflowException('depth');
    return recur($n+1);
}
$seed = [new DynamicTarget, [1]];
if (function_exists("Phera\\snapshot")) { Phera\snapshot(); }
for ($round=0; $round<2; ++$round) {
    $obj = $seed[0];
    $a = $seed[1];
    foreach ([true,false] as $fail) {
        try { var_dump(mixedLoop($obj,$a,$fail)); }
        catch (RuntimeException $e) { echo $e->getMessage(), "\n"; }
        finally { echo "outer $obj->n $a[0]\n"; }
    }
    try { recur(0); } catch (OverflowException $e) { echo count($e->getTrace()), "\n"; }
    try { recur("2"); } catch (TypeError $e) { echo get_class($e), "\n"; }
}
