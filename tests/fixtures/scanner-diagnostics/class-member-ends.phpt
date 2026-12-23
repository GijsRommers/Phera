--TEST--
Class members end with a semicolon
--FILE--
<?php
// A property, constant, enum case, trait use or method without a body ends
// with a `;`, and nothing else in a class body does.
$classes = [];
$classes[] = <<<'CODE'
class A { public $a public $b = 1; }
CODE;
$classes[] = <<<'CODE'
class A { public $a; public $b = 1 }
CODE;
$classes[] = <<<'CODE'
class A { public $a }
CODE;
$classes[] = <<<'CODE'
class A { public int $a public int $b; }
CODE;
$classes[] = <<<'CODE'
class A { public $a, $b public $c; }
CODE;
$classes[] = <<<'CODE'
class A { const X = 1 const Y = 2; }
CODE;
$classes[] = <<<'CODE'
class A { const X = 1 }
CODE;
$classes[] = <<<'CODE'
class A { const X = 1, Y = 2 public $a; }
CODE;
$classes[] = <<<'CODE'
class A { const X = 1 function f(){} }
CODE;
$classes[] = <<<'CODE'
class A { public $a function f(){} }
CODE;
$classes[] = <<<'CODE'
abstract class A { abstract function f() abstract function g(); }
CODE;
$classes[] = <<<'CODE'
abstract class A { abstract function f() }
CODE;
$classes[] = <<<'CODE'
class A { function f() function g(){} }
CODE;
$classes[] = <<<'CODE'
interface I { function f() function g(); }
CODE;
$classes[] = <<<'CODE'
interface I { const X = 1 function g(); }
CODE;
$classes[] = <<<'CODE'
enum E { case A case B; }
CODE;
$classes[] = <<<'CODE'
enum E { case A }
CODE;
$classes[] = <<<'CODE'
enum E: int { case A = 1 case B = 2; }
CODE;
$classes[] = <<<'CODE'
enum E { case A function f(){} }
CODE;
$classes[] = <<<'CODE'
trait T {} class A { use T public $x; }
CODE;
$classes[] = <<<'CODE'
trait T {} class A { use T }
CODE;
$classes[] = <<<'CODE'
trait T {} trait U {} class A { use T use U; }
CODE;
$classes[] = <<<'CODE'
trait T { function a(){} } class A { use T { a as b } }
CODE;
$classes[] = <<<'CODE'
trait T { function a(){} } class A { use T { a as b a as c; } }
CODE;
$classes[] = <<<'CODE'
trait T { function a(){} } class A { use T { a as b; }; }
CODE;
$classes[] = <<<'CODE'
class A { ; }
CODE;
$classes[] = <<<'CODE'
class A { public $a;; }
CODE;
$classes[] = <<<'CODE'
class A { function f(){}; }
CODE;
$classes[] = <<<'CODE'
class A { public $a { get => 1; } public $b; }
CODE;
$classes[] = <<<'CODE'
class A { public $a { get => 1 } }
CODE;
$classes[] = <<<'CODE'
class A { public $a { get => 1; }; }
CODE;
$classes[] = <<<'CODE'
class A { public $a { get { return 1; } set } }
CODE;
$classes[] = <<<'CODE'
class A { public function f() { return 1 } }
CODE;
$classes[] = <<<'CODE'
class A { public const int X = 1 public $z; }
CODE;
$classes[] = <<<'CODE'
abstract class A { abstract public $a { get } }
CODE;
$classes[] = <<<'CODE'
class A { public }
CODE;
$classes[] = <<<'CODE'
class A { var $a var $b; }
CODE;
$classes[] = <<<'CODE'
class A { static $a static $b; }
CODE;
$classes[] = <<<'CODE'
class A { public $a, ; }
CODE;
$classes[] = <<<'CODE'
class A { public $a { get => 1; } = 5; }
CODE;
$classes[] = <<<'CODE'
class A { public $a, $b { get => 1; } }
CODE;
$classes[] = <<<'CODE'
class A { public $a = 1 { get => 1; } $c; }
CODE;
$classes[] = <<<'CODE'
class A { #[X] public $a #[Y] public $b; }
CODE;
$classes[] = <<<'CODE'
class A { const X = 1 #[Y] const Z = 1; }
CODE;
$classes[] = <<<'CODE'
trait T {function a(){}} class A { use T { a as protected; } public $x }
CODE;
$classes[] = <<<'CODE'
$x = new class { public $a public $b; };
CODE;
$classes[] = <<<'CODE'
$x = new class { public $a };
CODE;
$classes[] = <<<'CODE'
class A { public $a 'abc'; }
CODE;
$classes[] = <<<'CODE'
class A { public $a, public $b; }
CODE;
$classes[] = <<<'CODE'
class A { public $a = 1, $b = 2 $c; }
CODE;
$classes[] = <<<'CODE'
enum E { case A ?>
<?php case B; }
trait T { function a(){} } class C { use T ?>
<?php public $z; }
CODE;
$classes[] = <<<'CODE'
class A { use T { a as b ?>
<?php } } trait T { function a(){} }
CODE;
$classes[] = <<<'CODE'
class A { ?>
<?php public $b; }
CODE;
$classes[] = <<<'CODE'
class A { public $a { get => 1 ?>
<?php } }
CODE;
$classes[] = <<<'CODE'
class A { public $a = 5 6; }
CODE;
$classes[] = <<<'CODE'
class A { public $a foo; }
CODE;
$classes[] = <<<'CODE'
class A { public $a $b; }
CODE;
$classes[] = <<<'CODE'
class A { foo; }
CODE;
$classes[] = <<<'CODE'
class A { public $a 1.5; }
CODE;
$classes[] = <<<'CODE'
class A { public int; }
CODE;
$classes[] = <<<'CODE'
class A { public $a \Foo\Bar; }
CODE;
$classes[] = <<<'CODE'
class A { public $a "x$y"; }
CODE;
$classes[] = <<<'CODE'
class A { public $a ->b; }
CODE;
$classes[] = <<<'CODE'
class A { static }
CODE;
$classes[] = <<<'CODE'
class A { var }
CODE;
$classes[] = <<<'CODE'
class A { public ; }
CODE;
$classes[] = <<<'CODE'
class A { #[X] }
CODE;
$classes[] = <<<'CODE'
class A { #[X] ; }
CODE;
$classes[] = <<<'CODE'
class A { var function f(){} }
CODE;
$classes[] = <<<'CODE'
class A { var const X = 1; }
CODE;
$classes[] = <<<'CODE'
trait T {function a(){}} trait U {function a(){}} class A { use T, U { T::a insteadof U } }
CODE;
$classes[] = <<<'CODE'
trait T {function a(){}} trait U {function a(){}} class A { use T, U { T::a insteadof U foo; } }
CODE;
$classes[] = <<<'CODE'
interface I { ; }
CODE;
$classes[] = <<<'CODE'
enum E { ; }
CODE;
$classes[] = <<<'CODE'
trait T { ; }
CODE;
$classes[] = <<<'CODE'
class A { public $a { } , $b; }
CODE;
$classes[] = <<<'CODE'
enum E { public $a public $b; }
CODE;
$classes[] = <<<'CODE'
class A { use T, U private $x; }
CODE;
$classes[] = <<<'CODE'
class A { const A = 1, B = 2 C = 3; }
CODE;
$classes[] = <<<'CODE'
class A { case X }
CODE;
foreach ($classes as $number => $code) {
    echo $code, "\n    ";
    try { eval("namespace Test$number;\n$code"); echo "accepted\n"; } catch (ParseError $e) { echo $e->getMessage(), ", line ", $e->getLine(), "\n"; }
}
?>
--EXPECT--
class A { public $a public $b = 1; }
    syntax error, unexpected token "public", expecting "," or ";", line 2
class A { public $a; public $b = 1 }
    syntax error, unexpected token "}", expecting "," or ";", line 2
class A { public $a }
    syntax error, unexpected token "}", expecting "," or ";", line 2
class A { public int $a public int $b; }
    syntax error, unexpected token "public", expecting "," or ";", line 2
class A { public $a, $b public $c; }
    syntax error, unexpected token "public", expecting "," or ";", line 2
class A { const X = 1 const Y = 2; }
    syntax error, unexpected token "const", expecting "," or ";", line 2
class A { const X = 1 }
    syntax error, unexpected token "}", expecting "," or ";", line 2
class A { const X = 1, Y = 2 public $a; }
    syntax error, unexpected token "public", expecting "," or ";", line 2
class A { const X = 1 function f(){} }
    syntax error, unexpected token "function", expecting "," or ";", line 2
class A { public $a function f(){} }
    syntax error, unexpected token "function", expecting "," or ";", line 2
abstract class A { abstract function f() abstract function g(); }
    syntax error, unexpected token "abstract", expecting ";" or "{", line 2
abstract class A { abstract function f() }
    syntax error, unexpected token "}", expecting ";" or "{", line 2
class A { function f() function g(){} }
    syntax error, unexpected token "function", expecting ";" or "{", line 2
interface I { function f() function g(); }
    syntax error, unexpected token "function", expecting ";" or "{", line 2
interface I { const X = 1 function g(); }
    syntax error, unexpected token "function", expecting "," or ";", line 2
enum E { case A case B; }
    syntax error, unexpected token "case", expecting ";", line 2
enum E { case A }
    syntax error, unexpected token "}", expecting ";", line 2
enum E: int { case A = 1 case B = 2; }
    syntax error, unexpected token "case", expecting ";", line 2
enum E { case A function f(){} }
    syntax error, unexpected token "function", expecting ";", line 2
trait T {} class A { use T public $x; }
    syntax error, unexpected token "public", expecting "," or ";" or "{", line 2
trait T {} class A { use T }
    syntax error, unexpected token "}", expecting "," or ";" or "{", line 2
trait T {} trait U {} class A { use T use U; }
    syntax error, unexpected token "use", expecting "," or ";" or "{", line 2
trait T { function a(){} } class A { use T { a as b } }
    syntax error, unexpected token "}", expecting ";", line 2
trait T { function a(){} } class A { use T { a as b a as c; } }
    syntax error, unexpected identifier "a", expecting ";", line 2
trait T { function a(){} } class A { use T { a as b; }; }
    syntax error, unexpected token ";", expecting "function", line 2
class A { ; }
    syntax error, unexpected token ";", expecting "function", line 2
class A { public $a;; }
    syntax error, unexpected token ";", expecting "function", line 2
class A { function f(){}; }
    syntax error, unexpected token ";", expecting "function", line 2
class A { public $a { get => 1; } public $b; }
    accepted
class A { public $a { get => 1 } }
    syntax error, unexpected token "}", line 2
class A { public $a { get => 1; }; }
    syntax error, unexpected token ";", expecting "function", line 2
class A { public $a { get { return 1; } set } }
    syntax error, unexpected token "}", expecting "=>" or ";" or "{", line 2
class A { public function f() { return 1 } }
    syntax error, unexpected token "}", expecting ";", line 2
class A { public const int X = 1 public $z; }
    syntax error, unexpected token "public", expecting "," or ";", line 2
abstract class A { abstract public $a { get } }
    syntax error, unexpected token "}", expecting "=>" or ";" or "{", line 2
class A { public }
    syntax error, unexpected token "}", expecting variable, line 2
class A { var $a var $b; }
    syntax error, unexpected token "var", expecting "," or ";", line 2
class A { static $a static $b; }
    syntax error, unexpected token "static", expecting "," or ";", line 2
class A { public $a, ; }
    syntax error, unexpected token ";", expecting variable, line 2
class A { public $a { get => 1; } = 5; }
    syntax error, unexpected token "=", expecting "function", line 2
class A { public $a, $b { get => 1; } }
    syntax error, unexpected token "{", expecting "," or ";", line 2
class A { public $a = 1 { get => 1; } $c; }
    syntax error, unexpected variable "$c", expecting "function", line 2
class A { #[X] public $a #[Y] public $b; }
    syntax error, unexpected token "#[", expecting "," or ";", line 2
class A { const X = 1 #[Y] const Z = 1; }
    syntax error, unexpected token "#[", expecting "," or ";", line 2
trait T {function a(){}} class A { use T { a as protected; } public $x }
    syntax error, unexpected token "}", expecting "," or ";", line 2
$x = new class { public $a public $b; };
    syntax error, unexpected token "public", expecting "," or ";", line 2
$x = new class { public $a };
    syntax error, unexpected token "}", expecting "," or ";", line 2
class A { public $a 'abc'; }
    syntax error, unexpected single-quoted string "abc", expecting "," or ";", line 2
class A { public $a, public $b; }
    syntax error, unexpected token "public", expecting variable, line 2
class A { public $a = 1, $b = 2 $c; }
    syntax error, unexpected variable "$c", expecting "," or ";", line 2
enum E { case A ?>
<?php case B; }
trait T { function a(){} } class C { use T ?>
<?php public $z; }
    accepted
class A { use T { a as b ?>
<?php } } trait T { function a(){} }
    accepted
class A { ?>
<?php public $b; }
    syntax error, unexpected token ";", expecting "function", line 2
class A { public $a { get => 1 ?>
<?php } }
    accepted
class A { public $a = 5 6; }
    syntax error, unexpected integer "6", expecting "," or ";", line 2
class A { public $a foo; }
    syntax error, unexpected identifier "foo", expecting "," or ";", line 2
class A { public $a $b; }
    syntax error, unexpected variable "$b", expecting "," or ";", line 2
class A { foo; }
    syntax error, unexpected identifier "foo", expecting "function", line 2
class A { public $a 1.5; }
    syntax error, unexpected floating-point number "1.5", expecting "," or ";", line 2
class A { public int; }
    syntax error, unexpected token ";", expecting variable, line 2
class A { public $a \Foo\Bar; }
    syntax error, unexpected fully qualified name "\Foo\Bar", expecting "," or ";", line 2
class A { public $a "x$y"; }
    syntax error, unexpected double-quote mark, expecting "," or ";", line 2
class A { public $a ->b; }
    syntax error, unexpected token "->", expecting "," or ";", line 2
class A { static }
    syntax error, unexpected token "}", expecting variable, line 2
class A { var }
    syntax error, unexpected token "}", expecting variable, line 2
class A { public ; }
    syntax error, unexpected token ";", expecting variable, line 2
class A { #[X] }
    syntax error, unexpected token "}", expecting "function", line 2
class A { #[X] ; }
    syntax error, unexpected token ";", expecting "function", line 2
class A { var function f(){} }
    syntax error, unexpected token "function", expecting variable, line 2
class A { var const X = 1; }
    syntax error, unexpected token "const", expecting variable, line 2
trait T {function a(){}} trait U {function a(){}} class A { use T, U { T::a insteadof U } }
    syntax error, unexpected token "}", expecting ";", line 2
trait T {function a(){}} trait U {function a(){}} class A { use T, U { T::a insteadof U foo; } }
    syntax error, unexpected identifier "foo", expecting ";", line 2
interface I { ; }
    syntax error, unexpected token ";", expecting "function", line 2
enum E { ; }
    syntax error, unexpected token ";", expecting "function", line 2
trait T { ; }
    syntax error, unexpected token ";", expecting "function", line 2
class A { public $a { } , $b; }
    syntax error, unexpected token ",", expecting "function", line 2
enum E { public $a public $b; }
    syntax error, unexpected token "public", expecting "," or ";", line 2
class A { use T, U private $x; }
    syntax error, unexpected token "private", expecting "," or ";" or "{", line 2
class A { const A = 1, B = 2 C = 3; }
    syntax error, unexpected identifier "C", expecting "," or ";", line 2
class A { case X }
    syntax error, unexpected token "}", expecting ";", line 2
