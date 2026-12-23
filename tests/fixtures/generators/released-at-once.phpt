--TEST--
A generator that nobody holds is released at once
--FILE--
<?php
class Gone { function __construct(public $name) {} function __destruct() { echo "gone {$this->name}\n"; } }
function closing() { $held = new Gone('held'); try { yield 1; } finally { echo "finally\n"; } }
function plain() { $first = new Gone('first'); $second = new Gone('second'); yield $first; yield 2; }
function outer() { $own = new Gone('own'); yield from closing(); }

// The `finally` block runs where the last holder lets go.
$g = closing(); $g->current(); $g = null; echo "after null\n";
$g = closing(); $g->current(); unset($g); echo "after unset\n";
function leaves() { $g = closing(); $g->current(); echo "end of the function\n"; } leaves(); echo "after the call\n";
foreach (closing() as $value) break;
echo "after break\n";
$g = outer(); $g->current(); $g = null; echo "after a delegate\n";

// Without one, the variables go like those of a function that returns.
$g = plain(); $g->current(); $g = null; echo "after the variables\n";
$g = plain(); $g->next(); $g->next(); $g = null; echo "after the second yield\n";
$g = plain(); $g = null; echo "never started\n";

// What the generator held is free before the next object is made.
function reused() {
    $g = (function () { $held = [new stdClass, new stdClass]; yield 1; })();
    $g->current(); $id = spl_object_id($g); $g = null;
    $new = new stdClass; var_dump(spl_object_id($new) === $id);
}
reused();

// A chain of generators that hold each other.
function chain($inner) { yield 1; }
$g = null; for ($i = 0; $i < 1000; $i++) { $next = chain($g); $next->current(); $g = $next; }
$next = null; $g = null; echo "end\n";
--EXPECT--
finally
gone held
after null
finally
gone held
after unset
end of the function
finally
gone held
after the call
finally
gone held
after break
finally
gone held
gone own
after a delegate
gone second
gone first
after the variables
gone first
gone second
after the second yield
never started
bool(true)
end
