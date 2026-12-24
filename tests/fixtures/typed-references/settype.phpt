--TEST--
settype() writes through references to typed properties
--FILE--
<?php
// settype() writes through references to typed properties as an assignment does.
function attempt(string $title, callable $code): void { echo "-- $title\n"; try { $code(); } catch (Throwable $error) { do { echo get_class($error), ": ", $error->getMessage(), "\n"; } while ($error = $error->getPrevious()); } }
class Typed {
    public int $int = 3; public ?int $maybe = 3; public string $text = '12'; public bool $flag = true; public array $list = [1];
    public ?Typed $object = null; public int|string $either = 'u'; public private(set) array $guarded = [1]; public readonly int $fixed;
    public static int $count = 3;
    function __construct() { $this->fixed = 4; }
}
foreach (['int', 'maybe', 'text', 'flag', 'list', 'object', 'either', 'guarded', 'fixed'] as $name) {
    foreach (['int', 'float', 'string', 'bool', 'array', 'null', 'object'] as $type) {
        $typed = new Typed;
        attempt("$name to $type", function () use ($typed, $name, $type) { var_dump(@settype($typed->$name, $type)); });
        echo json_encode($typed->$name), "\n";
    }
}
attempt('static to array', function () { settype(Typed::$count, 'array'); });
var_dump(Typed::$count);
$value = ['a' => 1, 5 => 2]; settype($value, 'object'); var_dump($value);
$value = 5; settype($value, 'object'); var_dump($value);
$value = null; settype($value, 'object'); var_dump($value);
class Plain { public $name = 'plain'; }
$value = new Plain; attempt('object to string', function () use (&$value) { settype($value, 'string'); }); var_dump($value);
class Throwing { function __toString(): string { throw new Exception('no text'); } }
$value = new Throwing; attempt('throwing object to string', function () use (&$value) { settype($value, 'string'); }); var_dump($value);
// The exception's trace keeps the object until it is gone itself.
class Loud { function __destruct() { echo "destructed\n"; } }
$value = new Loud;
try { settype($value, 'string'); } catch (Error $error) { echo $error->getMessage(), ", from ", get_debug_type($error->getTrace()[0]['args'][0]), "\n"; }
unset($error); var_dump($value);
--EXPECT--
-- int to int
bool(true)
3
-- int to float
bool(true)
3
-- int to string
bool(true)
3
-- int to bool
bool(true)
1
-- int to array
TypeError: Cannot assign array to reference held by property Typed::$int of type int
3
-- int to null
TypeError: Cannot assign null to reference held by property Typed::$int of type int
3
-- int to object
TypeError: Cannot assign stdClass to reference held by property Typed::$int of type int
3
-- maybe to int
bool(true)
3
-- maybe to float
bool(true)
3
-- maybe to string
bool(true)
3
-- maybe to bool
bool(true)
1
-- maybe to array
TypeError: Cannot assign array to reference held by property Typed::$maybe of type ?int
3
-- maybe to null
bool(true)
null
-- maybe to object
TypeError: Cannot assign stdClass to reference held by property Typed::$maybe of type ?int
3
-- text to int
bool(true)
"12"
-- text to float
bool(true)
"12"
-- text to string
bool(true)
"12"
-- text to bool
bool(true)
"1"
-- text to array
TypeError: Cannot assign array to reference held by property Typed::$text of type string
"12"
-- text to null
TypeError: Cannot assign null to reference held by property Typed::$text of type string
"12"
-- text to object
TypeError: Cannot assign stdClass to reference held by property Typed::$text of type string
"12"
-- flag to int
bool(true)
true
-- flag to float
bool(true)
true
-- flag to string
bool(true)
true
-- flag to bool
bool(true)
true
-- flag to array
TypeError: Cannot assign array to reference held by property Typed::$flag of type bool
true
-- flag to null
TypeError: Cannot assign null to reference held by property Typed::$flag of type bool
true
-- flag to object
TypeError: Cannot assign stdClass to reference held by property Typed::$flag of type bool
true
-- list to int
TypeError: Cannot assign int to reference held by property Typed::$list of type array
[1]
-- list to float
TypeError: Cannot assign float to reference held by property Typed::$list of type array
[1]
-- list to string
TypeError: Cannot assign string to reference held by property Typed::$list of type array
[1]
-- list to bool
TypeError: Cannot assign true to reference held by property Typed::$list of type array
[1]
-- list to array
bool(true)
[1]
-- list to null
TypeError: Cannot assign null to reference held by property Typed::$list of type array
[1]
-- list to object
TypeError: Cannot assign stdClass to reference held by property Typed::$list of type array
[1]
-- object to int
TypeError: Cannot assign int to reference held by property Typed::$object of type ?Typed
null
-- object to float
TypeError: Cannot assign float to reference held by property Typed::$object of type ?Typed
null
-- object to string
TypeError: Cannot assign string to reference held by property Typed::$object of type ?Typed
null
-- object to bool
TypeError: Cannot assign false to reference held by property Typed::$object of type ?Typed
null
-- object to array
TypeError: Cannot assign array to reference held by property Typed::$object of type ?Typed
null
-- object to null
bool(true)
null
-- object to object
TypeError: Cannot assign stdClass to reference held by property Typed::$object of type ?Typed
null
-- either to int
bool(true)
0
-- either to float
bool(true)
0
-- either to string
bool(true)
"u"
-- either to bool
bool(true)
1
-- either to array
TypeError: Cannot assign array to reference held by property Typed::$either of type string|int
"u"
-- either to null
TypeError: Cannot assign null to reference held by property Typed::$either of type string|int
"u"
-- either to object
TypeError: Cannot assign stdClass to reference held by property Typed::$either of type string|int
"u"
-- guarded to int
Error: Cannot indirectly modify private(set) property Typed::$guarded from global scope
[1]
-- guarded to float
Error: Cannot indirectly modify private(set) property Typed::$guarded from global scope
[1]
-- guarded to string
Error: Cannot indirectly modify private(set) property Typed::$guarded from global scope
[1]
-- guarded to bool
Error: Cannot indirectly modify private(set) property Typed::$guarded from global scope
[1]
-- guarded to array
Error: Cannot indirectly modify private(set) property Typed::$guarded from global scope
[1]
-- guarded to null
Error: Cannot indirectly modify private(set) property Typed::$guarded from global scope
[1]
-- guarded to object
Error: Cannot indirectly modify private(set) property Typed::$guarded from global scope
[1]
-- fixed to int
Error: Cannot indirectly modify readonly property Typed::$fixed
4
-- fixed to float
Error: Cannot indirectly modify readonly property Typed::$fixed
4
-- fixed to string
Error: Cannot indirectly modify readonly property Typed::$fixed
4
-- fixed to bool
Error: Cannot indirectly modify readonly property Typed::$fixed
4
-- fixed to array
Error: Cannot indirectly modify readonly property Typed::$fixed
4
-- fixed to null
Error: Cannot indirectly modify readonly property Typed::$fixed
4
-- fixed to object
Error: Cannot indirectly modify readonly property Typed::$fixed
4
-- static to array
TypeError: Cannot assign array to reference held by property Typed::$count of type int
int(3)
object(stdClass)#2 (2) {
  ["a"]=>
  int(1)
  ["5"]=>
  int(2)
}
object(stdClass)#2 (1) {
  ["scalar"]=>
  int(5)
}
object(stdClass)#2 (0) {
}
-- object to string
Error: Object of class Plain could not be converted to string
string(0) ""
-- throwing object to string
Exception: no text
string(0) ""
Object of class Loud could not be converted to string, from Loud
destructed
string(0) ""
