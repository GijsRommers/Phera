--TEST--
A value is read before the assignment itself fails
--FILE--
<?php
set_error_handler(function ($l, $m) { echo "<$m> "; if ($GLOBALS['throw'] && --$GLOBALS['throw'] === 0) throw new Exception("E:$m"); return true; });
class D { public $id; static $c = 0; function __construct() { $this->id = ++self::$c; } function __destruct() { echo "~{$this->id} "; } }
class G {} class O { public $p = 1; public $o; }
function f2($x, $y) { echo 'f '; } function mk() { return new D; }
$tests = [
 'compnull' => function () { $c = null; $c->r += $u; },
 'compundef' => function () { $c->r += $u; },
 'compdeep' => function () { $c = null; $c->r->s += $u; },
 'compdim' => function () { $a = ['k' => null]; $a[$k]->p += $u; },
 'compint' => function () { $c = 5; $c->r .= $u; },
 'assignnull' => function () { $c = null; $c->r = $u; },
 'assignundef' => function () { $c->r = $u; },
 'appendobj' => function () { $b = new G; $b[] = $e; },
 'dimobj' => function () { $b = new G; $b['x'] = $e; },
 'appendint' => function () { $b = 5; $b[] = $e; },
 'dimstr' => function () { $b = 'xy'; $b[0] = $e; },
 'dimstrop' => function () { $b = 'xy'; $b[0] .= $e; },
 'dimarrbad' => function () { $b = []; $b[[]] = $e; },
 'dimarrbadop' => function () { $b = []; $b[[]] += $e; },
 'appendfull' => function () { $b = [PHP_INT_MAX => 1]; $b[] = $e; },
 'ao' => function () { $b = new ArrayObject; $b[] = $e; return count($b); },
 'aok' => function () { $b = new ArrayObject; $b[$k] = $e; return count($b); },
];
foreach ($tests as $name => $test) foreach ([0, 1, 2, 3] as $limit) { $GLOBALS["throw"] = $limit;
    D::$c = 0; echo "$name/$limit: ";
    try { $r = $test(); $GLOBALS['throw'] = 0; echo '= ', json_encode($r); } catch (Throwable $e) { $GLOBALS['throw'] = 0; for (; $e; $e = $e->getPrevious()) echo ' ! ', get_class($e), ' ', $e->getMessage(); }
    echo "\n";
}
--EXPECT--
compnull/0: <Undefined variable $u>  ! Error Attempt to assign property "r" on null
compnull/1: <Undefined variable $u>  ! Error Attempt to assign property "r" on null ! Exception E:Undefined variable $u
compnull/2: <Undefined variable $u>  ! Error Attempt to assign property "r" on null
compnull/3: <Undefined variable $u>  ! Error Attempt to assign property "r" on null
compundef/0: <Undefined variable $u> <Undefined variable $c>  ! Error Attempt to assign property "r" on null
compundef/1: <Undefined variable $u>  ! Error Attempt to assign property "r" on null ! Exception E:Undefined variable $u
compundef/2: <Undefined variable $u> <Undefined variable $c>  ! Error Attempt to assign property "r" on null ! Exception E:Undefined variable $c
compundef/3: <Undefined variable $u> <Undefined variable $c>  ! Error Attempt to assign property "r" on null
compdeep/0:  ! Error Attempt to modify property "r" on null
compdeep/1:  ! Error Attempt to modify property "r" on null
compdeep/2:  ! Error Attempt to modify property "r" on null
compdeep/3:  ! Error Attempt to modify property "r" on null
compdim/0: <Undefined variable $k> <Using null as an array offset is deprecated, use an empty string instead> <Undefined array key ""> <Undefined variable $u>  ! Error Attempt to assign property "p" on null
compdim/1: <Undefined variable $k>  ! Exception E:Undefined variable $k
compdim/2: <Undefined variable $k> <Using null as an array offset is deprecated, use an empty string instead>  ! Exception E:Using null as an array offset is deprecated, use an empty string instead
compdim/3: <Undefined variable $k> <Using null as an array offset is deprecated, use an empty string instead> <Undefined array key "">  ! Exception E:Undefined array key ""
compint/0: <Undefined variable $u>  ! Error Attempt to assign property "r" on int
compint/1: <Undefined variable $u>  ! Error Attempt to assign property "r" on int ! Exception E:Undefined variable $u
compint/2: <Undefined variable $u>  ! Error Attempt to assign property "r" on int
compint/3: <Undefined variable $u>  ! Error Attempt to assign property "r" on int
assignnull/0: <Undefined variable $u>  ! Error Attempt to assign property "r" on null
assignnull/1: <Undefined variable $u>  ! Error Attempt to assign property "r" on null ! Exception E:Undefined variable $u
assignnull/2: <Undefined variable $u>  ! Error Attempt to assign property "r" on null
assignnull/3: <Undefined variable $u>  ! Error Attempt to assign property "r" on null
assignundef/0: <Undefined variable $u>  ! Error Attempt to assign property "r" on null
assignundef/1: <Undefined variable $u>  ! Error Attempt to assign property "r" on null ! Exception E:Undefined variable $u
assignundef/2: <Undefined variable $u>  ! Error Attempt to assign property "r" on null
assignundef/3: <Undefined variable $u>  ! Error Attempt to assign property "r" on null
appendobj/0: <Undefined variable $e>  ! Error Cannot use object of type G as array
appendobj/1: <Undefined variable $e>  ! Error Cannot use object of type G as array ! Exception E:Undefined variable $e
appendobj/2: <Undefined variable $e>  ! Error Cannot use object of type G as array
appendobj/3: <Undefined variable $e>  ! Error Cannot use object of type G as array
dimobj/0: <Undefined variable $e>  ! Error Cannot use object of type G as array
dimobj/1: <Undefined variable $e>  ! Error Cannot use object of type G as array ! Exception E:Undefined variable $e
dimobj/2: <Undefined variable $e>  ! Error Cannot use object of type G as array
dimobj/3: <Undefined variable $e>  ! Error Cannot use object of type G as array
appendint/0:  ! Error Cannot use a scalar value as an array
appendint/1:  ! Error Cannot use a scalar value as an array
appendint/2:  ! Error Cannot use a scalar value as an array
appendint/3:  ! Error Cannot use a scalar value as an array
dimstr/0: <Undefined variable $e>  ! Error Cannot assign an empty string to a string offset
dimstr/1: <Undefined variable $e>  ! Error Cannot assign an empty string to a string offset ! Exception E:Undefined variable $e
dimstr/2: <Undefined variable $e>  ! Error Cannot assign an empty string to a string offset
dimstr/3: <Undefined variable $e>  ! Error Cannot assign an empty string to a string offset
dimstrop/0:  ! Error Cannot use assign-op operators with string offsets
dimstrop/1:  ! Error Cannot use assign-op operators with string offsets
dimstrop/2:  ! Error Cannot use assign-op operators with string offsets
dimstrop/3:  ! Error Cannot use assign-op operators with string offsets
dimarrbad/0:  ! TypeError Cannot access offset of type array on array
dimarrbad/1:  ! TypeError Cannot access offset of type array on array
dimarrbad/2:  ! TypeError Cannot access offset of type array on array
dimarrbad/3:  ! TypeError Cannot access offset of type array on array
dimarrbadop/0:  ! TypeError Cannot access offset of type array on array
dimarrbadop/1:  ! TypeError Cannot access offset of type array on array
dimarrbadop/2:  ! TypeError Cannot access offset of type array on array
dimarrbadop/3:  ! TypeError Cannot access offset of type array on array
appendfull/0: <Undefined variable $e>  ! Error Cannot add element to the array as the next element is already occupied
appendfull/1: <Undefined variable $e>  ! Error Cannot add element to the array as the next element is already occupied ! Exception E:Undefined variable $e
appendfull/2: <Undefined variable $e>  ! Error Cannot add element to the array as the next element is already occupied
appendfull/3: <Undefined variable $e>  ! Error Cannot add element to the array as the next element is already occupied
ao/0: <Undefined variable $e> = 1
ao/1: <Undefined variable $e>  ! Exception E:Undefined variable $e
ao/2: <Undefined variable $e> = 1
ao/3: <Undefined variable $e> = 1
aok/0: <Undefined variable $k> <Undefined variable $e> = 1
aok/1: <Undefined variable $k>  ! Exception E:Undefined variable $k
aok/2: <Undefined variable $k> <Undefined variable $e>  ! Exception E:Undefined variable $e
aok/3: <Undefined variable $k> <Undefined variable $e> = 1
