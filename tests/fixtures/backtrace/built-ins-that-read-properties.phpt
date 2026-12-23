--TEST--
One frame of a built-in in the trace of a hook that it reads
--FILE--
<?php
function trace() { foreach (debug_backtrace() as $frame) if (!isset($frame['class']) && $frame['function'] !== 'trace') echo $frame['function'], '(', implode(', ', array_map(get_debug_type(...), $frame['args'])), ")\n"; }
class Hooked { public $value { get { trace(); return 1; } } }
class Shown { function __debugInfo() { trace(); return ['shown' => 1]; } }
print_r(new Shown); print_r([new Shown], true); var_dump(new Shown); debug_zval_refcount: var_dump([new Shown], 1);
get_object_vars(new Hooked);
json_encode(new Hooked); json_encode([new Hooked, new Hooked], JSON_PRETTY_PRINT);
var_export(new Hooked); echo "\n"; var_export([new Hooked], true);
spl_autoload_register(function ($class) { echo "load $class\n"; trace(); });
var_dump(is_callable(['Missing', 'method']), is_callable('Missing::method'));
--EXPECTF--
print_r(Shown)
Shown Object
(
    [shown] => 1
)
print_r(array, bool)
var_dump(Shown)
object(Shown)#1 (1) {
  ["shown"]=>
  int(1)
}
array(1) {
  [0]=>
  var_dump(array, int)
object(Shown)#1 (1) {
    ["shown"]=>
    int(1)
  }
}
int(1)
get_object_vars(Hooked)
json_encode(Hooked)
json_encode(array, int)
json_encode(array, int)
var_export(Hooked)
\Hooked::__set_state(array(
   'value' => 1,
))
var_export(array, bool)
load Missing
{closure:%s:9}(string)
is_callable(array)
load Missing
{closure:%s:9}(string)
is_callable(string)
bool(false)
bool(false)
