--TEST--
Property writes on non-objects: assign, modify, increment/decrement verbs;
middle-of-path steps use "modify", not "increment/decrement"
--FILE--
<?php
set_error_handler(function ($level, $message) { echo "[$message] "; return true; });
foreach ([false, true, null, 1, 1.5, 'text'] as $v) {
    $name = var_export($v, true);
    try { $v->x = 1; } catch (Throwable $e) { echo "assign $name: ", get_class($e), ' ', $e->getMessage(), "\n"; }
    try { $v->x->y = 1; } catch (Throwable $e) { echo "nested $name: ", get_class($e), ' ', $e->getMessage(), "\n"; }
    try { $v->x += 1; } catch (Throwable $e) { echo "add $name: ", get_class($e), ' ', $e->getMessage(), "\n"; }
    try { $v->x++; } catch (Throwable $e) { echo "inc $name: ", get_class($e), ' ', $e->getMessage(), "\n"; }
    try { $v->x--; } catch (Throwable $e) { echo "dec $name: ", get_class($e), ' ', $e->getMessage(), "\n"; }
    try { --$v->x; } catch (Throwable $e) { echo "predec $name: ", get_class($e), ' ', $e->getMessage(), "\n"; }
    try { $v->x->y++; } catch (Throwable $e) { echo "inc-mid $name: ", get_class($e), ' ', $e->getMessage(), "\n"; }
    try { $v->x['k']++; } catch (Throwable $e) { echo "inc-idx-mid $name: ", get_class($e), ' ', $e->getMessage(), "\n"; }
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
dec false: Error Attempt to increment/decrement property "x" on false
predec false: Error Attempt to increment/decrement property "x" on false
inc-mid false: Error Attempt to modify property "x" on false
inc-idx-mid false: Error Attempt to modify property "x" on false
append false: Error Attempt to modify property "x" on false
ref false: Error Attempt to modify property "x" on false
unset false: ok
assign true: Error Attempt to assign property "x" on true
nested true: Error Attempt to modify property "x" on true
add true: Error Attempt to assign property "x" on true
inc true: Error Attempt to increment/decrement property "x" on true
dec true: Error Attempt to increment/decrement property "x" on true
predec true: Error Attempt to increment/decrement property "x" on true
inc-mid true: Error Attempt to modify property "x" on true
inc-idx-mid true: Error Attempt to modify property "x" on true
append true: Error Attempt to modify property "x" on true
ref true: Error Attempt to modify property "x" on true
unset true: ok
assign NULL: Error Attempt to assign property "x" on null
nested NULL: Error Attempt to modify property "x" on null
add NULL: Error Attempt to assign property "x" on null
inc NULL: Error Attempt to increment/decrement property "x" on null
dec NULL: Error Attempt to increment/decrement property "x" on null
predec NULL: Error Attempt to increment/decrement property "x" on null
inc-mid NULL: Error Attempt to modify property "x" on null
inc-idx-mid NULL: Error Attempt to modify property "x" on null
append NULL: Error Attempt to modify property "x" on null
ref NULL: Error Attempt to modify property "x" on null
unset NULL: ok
assign 1: Error Attempt to assign property "x" on int
nested 1: Error Attempt to modify property "x" on int
add 1: Error Attempt to assign property "x" on int
inc 1: Error Attempt to increment/decrement property "x" on int
dec 1: Error Attempt to increment/decrement property "x" on int
predec 1: Error Attempt to increment/decrement property "x" on int
inc-mid 1: Error Attempt to modify property "x" on int
inc-idx-mid 1: Error Attempt to modify property "x" on int
append 1: Error Attempt to modify property "x" on int
ref 1: Error Attempt to modify property "x" on int
unset 1: ok
assign 1.5: Error Attempt to assign property "x" on float
nested 1.5: Error Attempt to modify property "x" on float
add 1.5: Error Attempt to assign property "x" on float
inc 1.5: Error Attempt to increment/decrement property "x" on float
dec 1.5: Error Attempt to increment/decrement property "x" on float
predec 1.5: Error Attempt to increment/decrement property "x" on float
inc-mid 1.5: Error Attempt to modify property "x" on float
inc-idx-mid 1.5: Error Attempt to modify property "x" on float
append 1.5: Error Attempt to modify property "x" on float
ref 1.5: Error Attempt to modify property "x" on float
unset 1.5: ok
assign 'text': Error Attempt to assign property "x" on string
nested 'text': Error Attempt to modify property "x" on string
add 'text': Error Attempt to assign property "x" on string
inc 'text': Error Attempt to increment/decrement property "x" on string
dec 'text': Error Attempt to increment/decrement property "x" on string
predec 'text': Error Attempt to increment/decrement property "x" on string
inc-mid 'text': Error Attempt to modify property "x" on string
inc-idx-mid 'text': Error Attempt to modify property "x" on string
append 'text': Error Attempt to modify property "x" on string
ref 'text': Error Attempt to modify property "x" on string
unset 'text': ok
