--TEST--
An error handler that releases the object an assignment writes to
--FILE--
<?php
// The error handler releases the last owner of the assigned place.
class Box { public int $n = 1; public ?Box $in = null; public $any = 'any'; function __destruct() { echo "[gone n=$this->n]"; }
  function set() { $this->n = 2.5; return 'set'; } }
class Sub extends Box { public string $t = 't'; }
set_error_handler(function ($l, $m) { echo "<$m>"; ($GLOBALS['change'])(); return true; });
$change = function () { $GLOBALS['b'] = null; $GLOBALS['a'] = null; };
function attempt($what, $f) { echo "$what: "; try { echo json_encode($f()); } catch (Error $e) { echo get_class($e), ' ', $e->getMessage(), ' / ', $e->getPrevious()?->getMessage(); } echo "\n"; }
attempt('assign', function () { global $b; $b = new Box; return $b->n = 2.5; });
attempt('assign unused', function () { global $b; $b = new Box; $b->n = 2.5; return 'after'; });
attempt('subclass', function () { global $b; $b = new Sub; return $b->n = 2.5; });
attempt('add', function () { global $b; $b = new Box; return $b->n += 1.5; });
attempt('coalesce', function () { global $b; $b = new Box; $b->in = null; $n = 'n'; return $b->$n = 2.5; });
attempt('divide', function () { global $b; $b = new Box; $b->n = 4; return $b->n /= 3; });
attempt('nested', function () { global $b; $b = new Box; $b->in = new Box; return $b->in->n = 2.5; });
attempt('nested add', function () { global $b; $b = new Box; $b->in = new Box; return $b->in->n += 2.5; });
attempt('in array', function () { global $a; $a = [new Box]; return $a[0]->n = 2.5; });
attempt('this', function () { global $b; $b = new Box; return $b->set(); });
attempt('element', function () { global $a, $b; $b = new Box; $a = [&$b->n]; return $a[0] = 2.5; });
attempt('element add', function () { global $a, $b; $b = new Box; $a = [&$b->n]; return $a[0] += 2.5; });
attempt('property that is a reference', function () { global $a, $b; $b = new Box; $a = [&$b->n]; return $b->n = 2.5; });
attempt('reference', function () { global $b; $b = new Box; $r = &$b->n; return [$r = 2.5, $r]; });
$change = function () { $GLOBALS['a'] = null; };
attempt('only the array', function () { global $a, $b; $b = new Box; $a = [&$b->n]; return [$a[0] = 2.5, $b->n]; });
$change = function () { $GLOBALS['b'] = null; };
attempt('only the object', function () { global $a, $b; $b = new Box; $a = [&$b->n]; return [$a[0] = 2.5, $a]; });
$change = function () { $GLOBALS['b'] = new Box; };
attempt('replaced', function () { global $b; $b = new Box; return [$b->n = 2.5, $b->n]; });
$change = function () { throw new Exception('thrown'); };
attempt('thrown', function () { global $b; $b = new Box; try { $b->n = 2.5; } catch (Exception $e) { return $e->getMessage() . $b->n; } });
echo "end\n";
--EXPECT--
assign: <Implicit conversion from float 2.5 to int loses precision>[gone n=1]Error Object was released while assigning to property Box::$n / 
assign unused: <Implicit conversion from float 2.5 to int loses precision>[gone n=1]Error Object was released while assigning to property Box::$n / 
subclass: <Implicit conversion from float 2.5 to int loses precision>[gone n=1]Error Object was released while assigning to property Box::$n / 
add: <Implicit conversion from float 2.5 to int loses precision>[gone n=1]2
coalesce: <Implicit conversion from float 2.5 to int loses precision>[gone n=1]Error Object was released while assigning to property Box::$n / 
divide: <Implicit conversion from float 1.3333333333333333 to int loses precision>[gone n=4]1
nested: <Implicit conversion from float 2.5 to int loses precision>[gone n=1][gone n=1]Error Object was released while assigning to property Box::$n / 
nested add: <Implicit conversion from float 3.5 to int loses precision>[gone n=1][gone n=1]3
in array: <Implicit conversion from float 2.5 to int loses precision>[gone n=1]Error Object was released while assigning to property Box::$n / 
this: <Implicit conversion from float 2.5 to int loses precision>[gone n=2]"set"
element: <Implicit conversion from float 2.5 to int loses precision>[gone n=1]2
element add: <Implicit conversion from float 3.5 to int loses precision>[gone n=1]3
property that is a reference: <Implicit conversion from float 2.5 to int loses precision>[gone n=1]Error Object was released while assigning to property Box::$n / 
reference: <Implicit conversion from float 2.5 to int loses precision>[gone n=1][2,2]
only the array: <Implicit conversion from float 2.5 to int loses precision>[2,2]
only the object: [gone n=2]<Implicit conversion from float 2.5 to int loses precision>[gone n=1][2,[2]]
replaced: <Implicit conversion from float 2.5 to int loses precision>[gone n=1]Error Object was released while assigning to property Box::$n / 
thrown: [gone n=1]<Implicit conversion from float 2.5 to int loses precision>"thrown1"
end
[gone n=1]