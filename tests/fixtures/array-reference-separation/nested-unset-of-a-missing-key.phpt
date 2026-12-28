--TEST--
A nested unset separates every array up to the one without the key
--FILE--
<?php
// PHP separates a shared array before it looks for the key. After that no write to $list reaches $before.
error_reporting(E_ALL & ~E_DEPRECATED);
function fresh() { $list = [3, 1, 2]; foreach ($list as &$v) { $v *= 10; } unset($v); return $list; }
function show($what, $before) { echo $what, ' ', json_encode($before), "\n"; }
class Declared { public $list; public static $all; }
class Getter { function __construct(private $data) {} function &__get($name) { return $this->data; } }
class Offsets implements ArrayAccess {
    function __construct(private $data) {}
    function &offsetGet($key): mixed { return $this->data; }
    function offsetSet($key, $value): void {}
    function offsetExists($key): bool { return true; }
    function offsetUnset($key): void {}
}
function case0() { $list = fresh(); $name = 'list'; $before = $list; unset($$name['x']['y']); $rows = []; array_splice($rows, 0, 0, $list); $list[0] = 'changed'; show('variable variable', $before); }
function case1() { $list = fresh(); $name = 'list'; $before = $list; unset($$name['x']['y']['z']); $rows = []; array_splice($rows, 0, 0, $list); $list[0] = 'changed'; show('three levels', $before); }
function case2() { $list = fresh(); $name = 'list'; $before = $list; unset($list[9.0]['y']); $rows = []; array_splice($rows, 0, 0, $list); $list[0] = 'changed'; show('float key', $before); }
function case3() { $list = fresh(); $name = 'list'; $before = $list; unset($list[null]['y']); $rows = []; array_splice($rows, 0, 0, $list); $list[0] = 'changed'; show('null key', $before); }
function case4() { $GLOBALS['G'] = fresh(); $before = $GLOBALS['G']; unset($GLOBALS['G']['x']['y']); $rows = []; array_splice($rows, 0, 0, $GLOBALS['G']); $GLOBALS['G'][0] = 'changed'; show('global', $before); }
function case5() { $o = new stdClass; $o->list = fresh(); $before = $o->list; unset($o->list['x']['y']); $rows = []; array_splice($rows, 0, 0, $o->list); $o->list[0] = 'changed'; show('dynamic property', $before); }
function case6() { $o = new Declared; $o->list = fresh(); $name = 'list'; $before = $o->list; unset($o->$name['x']['y']); $rows = []; array_splice($rows, 0, 0, $o->list); $o->list[0] = 'changed'; show('declared property', $before); }
function case7() { Declared::$all = fresh(); $before = Declared::$all; unset(Declared::$all['x']['y']); $rows = []; array_splice($rows, 0, 0, Declared::$all); Declared::$all[0] = 'changed'; show('static property', $before); }
function case8() { $o = new Getter(fresh()); $before = $o->list; unset($o->list['x']['y']); $rows = []; array_splice($rows, 0, 0, $o->list); $o->list[0] = 'changed'; show('__get', $before); }
function case9() { $o = new Offsets(fresh()); $before = $o['list']; unset($o['list']['x']['y']); $rows = []; array_splice($rows, 0, 0, $o['list']); $o['list'][0] = 'changed'; show('offsetGet', $before); }
function case10() { $list = fresh(); $name = 'list'; $list[1] = null; $before = $list; unset($$name[1]['y']['z']); $rows = []; array_splice($rows, 0, 0, $list); $list[0] = 'changed'; show('null element', $before); }
function case11() { $list = fresh(); $name = 'list'; $before = $list; try { unset($$name[1]['y']['z']); } catch (Error $e) { echo $e->getMessage(), "\n"; } $rows = []; array_splice($rows, 0, 0, $list); $list[0] = 'changed'; show('number element', $before); }
function case12() { $list = ['in' => fresh()]; $name = 'list'; $before = $list['in']; unset($$name['in']['x']['y']); $rows = []; array_splice($rows, 0, 0, $list['in']); $list['in'][0] = 'changed'; show('inner array', $before); }
function case13() { $list = ['in' => fresh()]; $name = 'list'; $in = &$list['in']; $before = $list['in']; unset($$name['in']['x']['y']); $rows = []; array_splice($rows, 0, 0, $list['in']); $list['in'][0] = 'changed'; show('behind a reference', $before); }
function case14() { $list = ['in' => fresh()]; $name = 'list'; $before = $list; unset($$name['in']['x']['y']); $rows = []; array_splice($rows, 0, 0, $list['in']); $list['in'][0] = 'changed'; show('outer copy', $before['in']); }
function case15() { $list = fresh(); $name = 'list'; $before = $list; try { unset($$name[[]]); } catch (TypeError) { echo 'refused, '; } $rows = []; array_splice($rows, 0, 0, $list); $list[0] = 'changed'; show('refused key', $before); }
function case16() { $list = fresh(); $name = 'list'; $before = $list; try { unset($$name[new stdClass]['y']); } catch (TypeError) { echo 'refused, '; } $rows = []; array_splice($rows, 0, 0, $list); $list[0] = 'changed'; show('refused first key', $before); }
function case17() { $list = fresh(); $name = 'list'; $before = $list; try { $$name[new stdClass] = 1; } catch (TypeError) { echo 'refused, '; } $rows = []; array_splice($rows, 0, 0, $list); $list[0] = 'changed'; show('refused key of a write', $before); }
function case18() { $list = fresh(); $name = 'list'; $before = $list; try { $x = &$$name[new stdClass]; } catch (TypeError) { echo 'refused, '; } $rows = []; array_splice($rows, 0, 0, $list); $list[0] = 'changed'; show('refused key of a reference', $before); }
function case19() { $list = fresh(); $name = 'list'; unset($$name['x']['y']); $before = $list; $rows = []; array_splice($rows, 0, 0, $list); $list[0] = 'changed'; show('not shared', $before); }
function case20() { $o = new Offsets(fresh()); $before = $o['list']; try { $o['list'][new stdClass] = 1; } catch (TypeError) { echo 'refused, '; } $rows = []; array_splice($rows, 0, 0, $o['list']); $o['list'][0] = 'changed'; show('refused key of a write to offsetGet', $before); }
function case21() { $o = new Offsets(fresh()); $before = $o['list']; try { $x = &$o['list'][[]]; } catch (TypeError) { echo 'refused, '; } $rows = []; array_splice($rows, 0, 0, $o['list']); $o['list'][0] = 'changed'; show('refused key of a reference to offsetGet', $before); }
function case22() { $o = new Offsets(fresh()); $before = $o['list']; $x = &$o['list'][0]; $rows = []; array_splice($rows, 0, 0, $o['list']); $o['list'][0] = 'changed'; show('reference to an element of offsetGet', $before); }
$first = null;
for ($round = 0; $round < 100; $round++) {
    ob_start();
    for ($i = 0; $i < 23; $i++) { "case$i"(); }
    $output = ob_get_clean();
    $first ??= $output;
    if ($output !== $first) { echo "round $round differs:\n", $output; break; }
}
echo $first;
--EXPECT--
variable variable [30,10,20]
three levels [30,10,20]
float key [30,10,20]
null key [30,10,20]
global [30,10,20]
dynamic property [30,10,20]
declared property [30,10,20]
static property [30,10,20]
__get [30,10,20]
offsetGet [30,10,20]
null element [30,null,20]
Cannot unset offset in a non-array variable
number element [30,10,20]
inner array [30,10,20]
behind a reference [30,10,20]
outer copy [30,10,20]
refused, refused key [30,10,20]
refused, refused first key [30,10,20]
refused, refused key of a write [30,10,20]
refused, refused key of a reference [30,10,20]
not shared ["changed",10,20]
refused, refused key of a write to offsetGet [30,10,20]
refused, refused key of a reference to offsetGet [30,10,20]
reference to an element of offsetGet [30,10,20]
