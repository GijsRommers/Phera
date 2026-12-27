--TEST--
Guarded returns keep exceptional frames, effects, and PHP integer conversions
--FILE--
<?php
function checked($n) {
    if ($n % 3 === 1) {
        echo "throw\n";
        throw new RuntimeException("bad");
    }
    return 17;
}
foreach ([0, 1, "4", 5] as $n) {
    try {
        var_dump(checked($n));
    } catch (RuntimeException $e) {
        $frame = $e->getTrace()[0];
        echo $frame["function"], "\n";
        var_dump($frame["args"][0]);
    } finally {
        echo "finally\n";
    }
}
function limit($n) {
    if ($n < 0) return $n;
    echo "slow\n";
    return $n + 1;
}
var_dump(limit(-3), limit(2));
function over($n) {
    if ($n + 1 < 0) echo "negative\n";
    return false;
}
var_dump(over(PHP_INT_MAX));
function invalid($n) {
    if ($n % 0 === 1) echo "never\n";
    return true;
}
try { invalid(2); } catch (DivisionByZeroError $e) {
    echo $e->getTrace()[0]["function"], "\n";
}
function convert($n): string {
    if ($n === 0) throw new Exception;
    return 42;
}
var_dump(convert(1));
function update(&$n) {
    if ($n === 0) ++$n;
    return $n;
}
$n = 0;
var_dump(update($n), $n);
--EXPECT--
int(17)
finally
throw
checked
int(1)
finally
throw
checked
string(1) "4"
finally
int(17)
finally
slow
int(-3)
int(3)
bool(false)
invalid
string(2) "42"
int(1)
int(1)
