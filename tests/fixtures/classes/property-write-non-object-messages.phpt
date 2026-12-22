--TEST--
Property writes on non-objects: assign, modify, increment/decrement verbs
--FILE--
<?php
set_error_handler(function ($level, $message) { echo "[$message] "; return true; });
foreach ([false, true, null, 1, 1.5, 'text'] as $v) {
    $name = var_export($v, true);
    try { $v->x = 1; } catch (Throwable $e) { echo "assign $name: ", get_class($e), ' ', $e->getMessage(), "\n"; }
    try { $v->x->y = 1; } catch (Throwable $e) { echo "nested $name: ", get_class($e), ' ', $e->getMessage(), "\n"; }
    try { $v->x += 1; } catch (Throwable $e) { echo "add $name: ", get_class($e), ' ', $e->getMessage(), "\n"; }
    try { $v->x++; } catch (Throwable $e) { echo "inc $name: ", get_class($e), ' ', $e->getMessage(), "\n"; }
    try { $v->x[] = 1; } catch (Throwable $e) { echo "append $name: ", get_class($e), ' ', $e->getMessage(), "\n"; }
    try { $r = &$v->x; } catch (Throwable $e) { echo "ref $name: ", get_class($e), ' ', $e->getMessage(), "\n"; }
    unset($v->x);
    echo "unset $name: ok\n";
}
?>
--EXPECTF--
assign false: Error Attempt to assign property "x" on false
nested false: Error Attempt to modify property "x" on false
add false: Error Attempt to assign property "x" on false
inc false: Error Attempt to increment/decrement property "x" on false
append false: Error Attempt to modify property "x" on false
ref false: Error Attempt to modify property "x" on false
unset false: ok
assign true: Error Attempt to assign property "x" on true
nested true: Error Attempt to modify property "x" on true
add true: Error Attempt to assign property "x" on true
inc true: Error Attempt to increment/decrement property "x" on true
append true: Error Attempt to modify property "x" on true
ref true: Error Attempt to modify property "x" on true
unset true: ok
assign NULL: Error Attempt to assign property "x" on null
nested NULL: Error Attempt to modify property "x" on null
add NULL: Error Attempt to assign property "x" on null
inc NULL: Error Attempt to increment/decrement property "x" on null
append NULL: Error Attempt to modify property "x" on null
ref NULL: Error Attempt to modify property "x" on null
unset NULL: ok
assign 1: Error Attempt to assign property "x" on int
nested 1: Error Attempt to modify property "x" on int
add 1: Error Attempt to assign property "x" on int
inc 1: Error Attempt to increment/decrement property "x" on int
append 1: Error Attempt to modify property "x" on int
ref 1: Error Attempt to modify property "x" on int
unset 1: ok
assign 1.5: Error Attempt to assign property "x" on float
nested 1.5: Error Attempt to modify property "x" on float
add 1.5: Error Attempt to assign property "x" on float
inc 1.5: Error Attempt to increment/decrement property "x" on float
append 1.5: Error Attempt to modify property "x" on float
ref 1.5: Error Attempt to modify property "x" on float
unset 1.5: ok
assign 'text': Error Attempt to assign property "x" on string
nested 'text': Error Attempt to modify property "x" on string
add 'text': Error Attempt to assign property "x" on string
inc 'text': Error Attempt to increment/decrement property "x" on string
append 'text': Error Attempt to modify property "x" on string
ref 'text': Error Attempt to modify property "x" on string
unset 'text': ok
