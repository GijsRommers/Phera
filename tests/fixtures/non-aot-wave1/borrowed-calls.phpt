--TEST--
Borrowed calls preserve reference updates, integer overflow and native receiver lifetimes
--FILE--
<?php
function score(&$sum, $needle, &$haystack) {
    $sum += (int) is_numeric($needle);
    $sum += (int) in_array($needle, $haystack);
    $sum += (int) in_array($needle, $haystack, true);
}
function tally($sum, $needle, $haystack) {
    $sum += (int) is_numeric($needle);
    $sum += (int) in_array($needle, $haystack, false);
    $sum += (int) in_array($needle, $haystack, true);
    return $sum;
}
$sum = 0;
$list = [3];
score($sum, '03', $list);
echo $sum, "\n";
$list[] = '03';
score($sum, '03', $list);
echo $sum, "\n";
echo tally(1, '03', $list), "\n";
var_dump(is_float(tally(PHP_INT_MAX, '03', $list)));
try { tally(0, '03', null); } catch (TypeError $e) { echo "invalid list\n"; }

ini_set('zend.exception_ignore_args', '0');
class Bag {
    public WeakMap $map;
    function __construct() { $this->map = new WeakMap; }
    function read($key) {
        $n = 0;
        $n += (int) $this->map->offsetExists($key);
        $n += $this->map->offsetGet($key);
        return $n;
    }
}
$bag = new Bag;
$key = new stdClass;
$bag->map[$key] = 4;
echo $bag->read($key), "\n";
echo $bag->read($key), "\n";
unset($bag->map[$key]);
try { $bag->read($key); } catch (Error $e) { echo "missing\n"; }
$bag->map[$key] = 8;
echo $bag->read($key), "\n";
// The caught Error still owns the argument in its trace.
unset($key);
echo count($bag->map), "\n";
unset($e);
echo count($bag->map), "\n";
--EXPECT--
2
5
4
bool(true)
invalid list
5
5
missing
9
1
0
