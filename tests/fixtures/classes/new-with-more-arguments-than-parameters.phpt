--TEST--
new with more arguments than its constructor has parameters
--FILE--
<?php
ini_set('zend.exception_ignore_args', '0');
class Takes { public $x; public function __construct($x = 7) { $this->x = $x; } }
class Locals { public $sum; public function __construct($x) { $a = $x; $b = isset($c) ? $c : 'unset'; $c = 5; $this->sum = "$a $b $c"; } }
class Lists { public $all; public function __construct($x = 0) { $this->all = func_get_args(); } }
class Counts { public $n; public function __construct() { $this->n = func_num_args(); } }
class Rest { public $rest; public function __construct($first = null, ...$rest) { $this->rest = $rest; } }
class Plain {}
class Defaults { public function __construct(public $x = 1, public $y = 2, public $z = [3]) {} }
class TypedDefaults { public function __construct(public $x = 1, public $y = PHP_INT_SIZE, public array $z = [3]) {} }
class NewDefault { public function __construct(public $x = 1, public $y = 2, public $z = new Takes('own')) {} }
class ReadsDefaults { public $all; public function __construct($x = 1, $y = self::class, $z = ['k' => 1]) { $this->all = [$x, $y, $z, func_num_args()]; } }
class Loud { public function __construct(public $n) {} public function __destruct() { echo "[{$this->n}]"; } }

class Cases {
    public $p = 6;
    private $o;
    function literals($n) { for ($i = 0; $i < $n; $i++) { new Takes(1, 2, 'x'); $r = new Defaults($i); } return $r; }
    function properties($n) { for ($i = 0; $i < $n; $i++) { new Takes(1, 2, $this->p); $r = new TypedDefaults($i); } return $r; }
    function variables($n) { for ($i = 0; $i < $n; $i++) { new Takes($i, $i, $i); $r = new Defaults($i); } return $r; }
    function locals($n) { for ($i = 0; $i < $n; $i++) { $l = new Locals($i, 'a', 'b', 'c'); $r = new NewDefault($i); } return [$l->sum, $r]; }
    function func_args($n) { for ($i = 0; $i < $n; $i++) { $l = new Lists($i, 2, 'three', $this->p); $r = new ReadsDefaults($i); } return [$l->all, $r->all]; }
    function none($n) { for ($i = 0; $i < $n; $i++) { $l = new Counts($i, 'x', $this->p); $r = new Defaults($i); } return [$l->n, $r]; }
    function rest($n) { for ($i = 0; $i < $n; $i++) { $l = new Rest($i, 'x', $this->p, $i); $r = new Defaults($i); } return [$l->rest, $r]; }
    function no_constructor($n) { for ($i = 0; $i < $n; $i++) { $l = new Plain($i, 'x', $this->p); $r = new Defaults($i); } return [$l, $r]; }
    function nested($n) { for ($i = 0; $i < $n; $i++) { $r = new Defaults(new Takes(1, 'x', $i), new Lists(1, 2, 3)); $s = new Lists(1, 'o', new Takes(5, 6, 7), 'last'); } return [$r, $s]; }
}
foreach (get_class_methods('Cases') as $case) {
    foreach ([1, 3, 200] as $n) {
        echo "$case $n ", json_encode((new Cases)->$case($n)), "\n";
    }
}

// An argument that no parameter takes goes with the call.
function extra_objects($n) { for ($i = 0; $i < $n; $i++) { echo "a$i"; $t = new Takes(1, new Loud("l$i"), 3); echo "b$i"; $d = new Defaults($i); echo "c$i "; } return $d; }
echo json_encode(extra_objects(3)), "\n";
function held_objects($n) { $o = new Loud('held'); for ($i = 0; $i < $n; $i++) { $t = new Takes(1, $o, 'x'); $d = new Defaults($i); } echo 'before '; $o = null; echo " after ", json_encode($d), "\n"; }
held_objects(1); held_objects(150);
function plain_objects($n) { for ($i = 0; $i < $n; $i++) { echo "a$i"; $t = new Plain($i, new Loud("p$i"), print('sent ')); echo "b$i "; } echo "\n"; }
plain_objects(3);
function thrown($n) { try { for ($i = 0; $i < $n; $i++) { new Takes(1, $i, new Loud("t$i"), intdiv(1, $n - 1 - $i)); echo $i; } } catch (DivisionByZeroError $e) { echo ' ', $e->getMessage(), ' '; } $d = new Defaults(9); return $d; }
echo json_encode(thrown(3)), "\n";
function ids() { new Takes(new Plain, new Plain, new Plain); return spl_object_id(new Defaults(1)); }
$first = ids(); for ($i = 0; $i < 200; $i++) { if (ids() !== $first) { echo "other id\n"; break; } }
class Traced { public $t; public function __construct($a = 0) { $this->t = (new Exception)->getTrace()[0]['args'] ?? null; } }
function traced($n) { for ($i = 0; $i < $n; $i++) { $t = new Traced($i, 'extra', 2.5); $d = new Defaults; } return [$t->t, $d]; }
echo json_encode([traced(1), traced(100)]), "\n";

// Nor does it reach a parameter that a call of a function or method leaves
// out. Each default has functions of its own, which the first calls compile.
foreach (['new Takes("own")', 'PHP_INT_SIZE', '[1]', 'null'] as $d => $default) {
    eval("function left_out$d(\$a = 1, \$b = 2, \$c = 5, \$d = 6, \$e = $default) { return \$e; }
        class LeftOut$d { static function second(\$a = 1, \$b = $default) { return \$b; } }
        function after_literals$d(\$n, \$v) { for (\$i = 0; \$i < \$n; \$i++) { new Takes(1, 2, 3, \$v); \$x = left_out$d(\$i); } return \$x; }
        function after_variables$d(\$n, \$v) { for (\$i = 0; \$i < \$n; \$i++) { new Takes(\$v, \$v, \$v, \$v); \$x = left_out$d(); } return \$x; }
        function in_a_method$d(\$n, \$v) { for (\$i = 0; \$i < \$n; \$i++) { \$t = new Takes(\$v, \$v); \$x = LeftOut$d::second(\$i); } return \$x; }");
    foreach (['after_literals', 'after_variables', 'in_a_method'] as $case) {
        $seen = [];
        for ($k = 0; $k < 8; $k++) { $seen[json_encode(($case . $d)(1, "leaked$k"))] = true; }
        echo "$case$d ", implode(' ', array_keys($seen)), "\n";
    }
}
?>
--EXPECT--
literals 1 {"x":0,"y":2,"z":[3]}
literals 3 {"x":2,"y":2,"z":[3]}
literals 200 {"x":199,"y":2,"z":[3]}
properties 1 {"x":0,"y":8,"z":[3]}
properties 3 {"x":2,"y":8,"z":[3]}
properties 200 {"x":199,"y":8,"z":[3]}
variables 1 {"x":0,"y":2,"z":[3]}
variables 3 {"x":2,"y":2,"z":[3]}
variables 200 {"x":199,"y":2,"z":[3]}
locals 1 ["0 unset 5",{"x":0,"y":2,"z":{"x":"own"}}]
locals 3 ["2 unset 5",{"x":2,"y":2,"z":{"x":"own"}}]
locals 200 ["199 unset 5",{"x":199,"y":2,"z":{"x":"own"}}]
func_args 1 [[0,2,"three",6],[0,"ReadsDefaults",{"k":1},1]]
func_args 3 [[2,2,"three",6],[2,"ReadsDefaults",{"k":1},1]]
func_args 200 [[199,2,"three",6],[199,"ReadsDefaults",{"k":1},1]]
none 1 [3,{"x":0,"y":2,"z":[3]}]
none 3 [3,{"x":2,"y":2,"z":[3]}]
none 200 [3,{"x":199,"y":2,"z":[3]}]
rest 1 [["x",6,0],{"x":0,"y":2,"z":[3]}]
rest 3 [["x",6,2],{"x":2,"y":2,"z":[3]}]
rest 200 [["x",6,199],{"x":199,"y":2,"z":[3]}]
no_constructor 1 [{},{"x":0,"y":2,"z":[3]}]
no_constructor 3 [{},{"x":2,"y":2,"z":[3]}]
no_constructor 200 [{},{"x":199,"y":2,"z":[3]}]
nested 1 [{"x":{"x":1},"y":{"all":[1,2,3]},"z":[3]},{"all":[1,"o",{"x":5},"last"]}]
nested 3 [{"x":{"x":1},"y":{"all":[1,2,3]},"z":[3]},{"all":[1,"o",{"x":5},"last"]}]
nested 200 [{"x":{"x":1},"y":{"all":[1,2,3]},"z":[3]},{"all":[1,"o",{"x":5},"last"]}]
a0[l0]b0c0 a1[l1]b1c1 a2[l2]b2c2 {"x":2,"y":2,"z":[3]}
before [held] after {"x":0,"y":2,"z":[3]}
before [held] after {"x":149,"y":2,"z":[3]}
a0sent [p0]b0 a1sent [p1]b1 a2sent [p2]b2 
[t0]0[t1]1[t2] Division by zero {"x":9,"y":2,"z":[3]}
[[[0,"extra",2.5],{"x":1,"y":2,"z":[3]}],[[99,"extra",2.5],{"x":1,"y":2,"z":[3]}]]
after_literals0 {"x":"own"}
after_variables0 {"x":"own"}
in_a_method0 {"x":"own"}
after_literals1 8
after_variables1 8
in_a_method1 8
after_literals2 [1]
after_variables2 [1]
in_a_method2 [1]
after_literals3 null
after_variables3 null
in_a_method3 null
