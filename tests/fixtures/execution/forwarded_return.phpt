--TEST--
Forwarded returns preserve PHP frames, cleanup, type checks and references
--FILE--
<?php
class Forward {
    function outer($x) { return $this->inner($x); }
    function inner($x) { return $this->leaf($x); }
    function leaf($x) {
        if ($x === null) {
            echo implode(' ', array_column(debug_backtrace(DEBUG_BACKTRACE_IGNORE_ARGS), 'function')), "\n";
            throw new Exception('inside');
        }
        return $x;
    }
    function checked($x): int { return $this->outer($x); }
    function cleanup($x) {
        try { return $this->outer($x); }
        finally { echo "cleanup\n"; }
    }
}
function &cell() { static $value = 7; return $value; }
function copied() { return cell(); }
function &bound() { return cell(); }
function recursive($n) {
    if (!$n) return PHP_INT_MAX;
    return recursive($n - 1);
}
$f = new Forward;
var_dump($f->checked("12"));
try { $f->checked([]); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
try { $f->cleanup(null); } catch (Exception $e) {
    echo implode(' ', array_column($e->getTrace(), 'function')), "\n";
}
$x = copied();
$y =& bound();
$y++;
var_dump($x, copied(), recursive(400));
class Witness {
    function __destruct() { echo "drop\n"; }
}
function through($f) {
    $local = new Witness;
    return $f->outer("returned");
}
echo through($f), "\n";
--EXPECT--
int(12)
Forward::checked(): Return value must be of type int, array returned
leaf inner outer cleanup
cleanup
leaf inner outer cleanup
int(7)
int(8)
int(9223372036854775807)
drop
returned
