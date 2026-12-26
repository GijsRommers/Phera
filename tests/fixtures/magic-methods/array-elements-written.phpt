--TEST--
__set that writes an element of the object's own array
--FILE--
<?php
ob_start(fn($text) => str_replace([__FILE__, __DIR__ . '/'], ['FILE', ''], $text));
class A { public $n = 0; protected $d = ['name' => 5]; function all() { return $this->d; } function &ref($k) { return $this->d[$k]; } function put($d) { $this->d = $d; } }
class S extends A { function __set($k, $v) { $this->d[$k] = $v; } function __get($k) { return $this->d[$k] ?? null; } }
class ST extends A { function __set(string $k, int $v): void { $this->d[$k] = $v; } }
class SR { protected readonly array $d; function __construct() { $this->d = ['a' => 1]; } function __set($k, $v) { $this->d[$k] = $v; } function all() { return $this->d; } }
class SU { protected ?array $d = null; function __set($k, $v) { $this->d[$k] = $v; } function all() { return $this->d; } }
class SI { protected array $d; function __set($k, $v) { $this->d[$k] = $v; } function all() { return $this->d; } }
class SS { protected $d = 'str'; function __set($k, $v) { $this->d[$k] = $v; } function all() { return $this->d; } }
class SO { protected $d; function __construct() { $this->d = new ArrayObject; } function __set($k, $v) { $this->d[$k] = $v; } function all() { return $this->d; } }
class SV { public private(set) array $d = []; function __set($k, $v) { $this->d[$k] = $v; } function all() { return $this->d; } }
class SV2 extends SV { }
class Swap { protected $d = []; function __set($k, $v) { $this->d[$v] = $k; } function all() { return $this->d; } }
class More { protected $d = []; function __set($k, $v) { $this->d[$k] = $v; echo '.'; } function all() { return $this->d; } }
class Two { protected $d = []; function __set($k, $v) { $this->d[$k] = $this->d[$v] = 1; } function all() { return $this->d; } }
set_error_handler(function ($n, $m) { echo "{", $m, "}"; foreach (debug_backtrace() as $i => $t) if ($i) echo '<', $t['function'], ':', $t['line'] ?? '-', '>'; return true; });
foreach ([new S, new ST, new SR, new SU, new SI, new SS, new SO, new SV, new SV2, new Swap, new More, new Two] as $o) {
 echo get_class($o), "\n"; $copy = $o->all_ ?? null;
 for ($i = 0; $i < 3; $i++) foreach (['name' => 1, 'other' => $i, 'five' => '5', '5' => 'x', '-3' => 'y', '-x' => 2, '' => 'e', 'z' => null, 'l' => [1, 2]] as $k => $v) {
  try { $before = $o->all(); $r = $o->$k = $v; echo json_encode([$k, $r, $before, $o->all()]), "\n"; } catch (Throwable $e) { echo get_class($e), $e->getMessage(), "\n"; }
 }
 try { $before = $o->all(); $o->name = 'lit'; $o->name = $o->name2 = 9; $x = $o->q = 8; $o->name .= 'app'; $o->name++; var_dump($x, $before == $o->all()); print_r($o->all()); } catch (Throwable $e) { echo get_class($e), $e->getMessage(), "\n"; }
}
$s = new S; $r = &$s->ref('name'); $s->name = 'through'; var_dump($r); $s->name = 3; var_dump($r, $s->name);
$c = clone $s; $c->name = 'cl'; $c->only = 1; var_dump($s->name, $s->only, $c->only);
$s->self = $s; $s->arr = $s->all(); var_dump(count($s->all()), count($s->arr));
$s->put($big = ['a' => 1]); $s->b = 2; var_dump($big, $s->all());
--EXPECT--
S
["name",1,{"name":5},{"name":1}]
["other",0,{"name":1},{"name":1,"other":0}]
["five","5",{"name":1,"other":0},{"name":1,"other":0,"five":"5"}]
[5,"x",{"name":1,"other":0,"five":"5"},{"name":1,"other":0,"five":"5","5":"x"}]
[-3,"y",{"name":1,"other":0,"five":"5","5":"x"},{"name":1,"other":0,"five":"5","5":"x","-3":"y"}]
["-x",2,{"name":1,"other":0,"five":"5","5":"x","-3":"y"},{"name":1,"other":0,"five":"5","5":"x","-3":"y","-x":2}]
["","e",{"name":1,"other":0,"five":"5","5":"x","-3":"y","-x":2},{"name":1,"other":0,"five":"5","5":"x","-3":"y","-x":2,"":"e"}]
["z",null,{"name":1,"other":0,"five":"5","5":"x","-3":"y","-x":2,"":"e"},{"name":1,"other":0,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null}]
["l",[1,2],{"name":1,"other":0,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null},{"name":1,"other":0,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]}]
["name",1,{"name":1,"other":0,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]},{"name":1,"other":0,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]}]
["other",1,{"name":1,"other":0,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]},{"name":1,"other":1,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]}]
["five","5",{"name":1,"other":1,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]},{"name":1,"other":1,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]}]
[5,"x",{"name":1,"other":1,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]},{"name":1,"other":1,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]}]
[-3,"y",{"name":1,"other":1,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]},{"name":1,"other":1,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]}]
["-x",2,{"name":1,"other":1,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]},{"name":1,"other":1,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]}]
["","e",{"name":1,"other":1,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]},{"name":1,"other":1,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]}]
["z",null,{"name":1,"other":1,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]},{"name":1,"other":1,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]}]
["l",[1,2],{"name":1,"other":1,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]},{"name":1,"other":1,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]}]
["name",1,{"name":1,"other":1,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]},{"name":1,"other":1,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]}]
["other",2,{"name":1,"other":1,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]},{"name":1,"other":2,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]}]
["five","5",{"name":1,"other":2,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]},{"name":1,"other":2,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]}]
[5,"x",{"name":1,"other":2,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]},{"name":1,"other":2,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]}]
[-3,"y",{"name":1,"other":2,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]},{"name":1,"other":2,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]}]
["-x",2,{"name":1,"other":2,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]},{"name":1,"other":2,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]}]
["","e",{"name":1,"other":2,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]},{"name":1,"other":2,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]}]
["z",null,{"name":1,"other":2,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]},{"name":1,"other":2,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]}]
["l",[1,2],{"name":1,"other":2,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]},{"name":1,"other":2,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]}]
{Increment on non-numeric string is deprecated, use str_increment() instead}int(8)
bool(false)
Array
(
    [name] => 9apq
    [other] => 2
    [five] => 5
    [5] => x
    [-3] => y
    [-x] => 2
    [] => e
    [z] => 
    [l] => Array
        (
            [0] => 1
            [1] => 2
        )

    [name2] => 9
    [q] => 8
)
ST
["name",1,{"name":5},{"name":1}]
["other",0,{"name":1},{"name":1,"other":0}]
["five","5",{"name":1,"other":0},{"name":1,"other":0,"five":5}]
TypeErrorST::__set(): Argument #2 ($v) must be of type int, string given, called in FILE on line 20
TypeErrorST::__set(): Argument #2 ($v) must be of type int, string given, called in FILE on line 20
["-x",2,{"name":1,"other":0,"five":5},{"name":1,"other":0,"five":5,"-x":2}]
TypeErrorST::__set(): Argument #2 ($v) must be of type int, string given, called in FILE on line 20
TypeErrorST::__set(): Argument #2 ($v) must be of type int, null given, called in FILE on line 20
TypeErrorST::__set(): Argument #2 ($v) must be of type int, array given, called in FILE on line 20
["name",1,{"name":1,"other":0,"five":5,"-x":2},{"name":1,"other":0,"five":5,"-x":2}]
["other",1,{"name":1,"other":0,"five":5,"-x":2},{"name":1,"other":1,"five":5,"-x":2}]
["five","5",{"name":1,"other":1,"five":5,"-x":2},{"name":1,"other":1,"five":5,"-x":2}]
TypeErrorST::__set(): Argument #2 ($v) must be of type int, string given, called in FILE on line 20
TypeErrorST::__set(): Argument #2 ($v) must be of type int, string given, called in FILE on line 20
["-x",2,{"name":1,"other":1,"five":5,"-x":2},{"name":1,"other":1,"five":5,"-x":2}]
TypeErrorST::__set(): Argument #2 ($v) must be of type int, string given, called in FILE on line 20
TypeErrorST::__set(): Argument #2 ($v) must be of type int, null given, called in FILE on line 20
TypeErrorST::__set(): Argument #2 ($v) must be of type int, array given, called in FILE on line 20
["name",1,{"name":1,"other":1,"five":5,"-x":2},{"name":1,"other":1,"five":5,"-x":2}]
["other",2,{"name":1,"other":1,"five":5,"-x":2},{"name":1,"other":2,"five":5,"-x":2}]
["five","5",{"name":1,"other":2,"five":5,"-x":2},{"name":1,"other":2,"five":5,"-x":2}]
TypeErrorST::__set(): Argument #2 ($v) must be of type int, string given, called in FILE on line 20
TypeErrorST::__set(): Argument #2 ($v) must be of type int, string given, called in FILE on line 20
["-x",2,{"name":1,"other":2,"five":5,"-x":2},{"name":1,"other":2,"five":5,"-x":2}]
TypeErrorST::__set(): Argument #2 ($v) must be of type int, string given, called in FILE on line 20
TypeErrorST::__set(): Argument #2 ($v) must be of type int, null given, called in FILE on line 20
TypeErrorST::__set(): Argument #2 ($v) must be of type int, array given, called in FILE on line 20
TypeErrorST::__set(): Argument #2 ($v) must be of type int, string given, called in FILE on line 22
SR
ErrorCannot indirectly modify readonly property SR::$d
ErrorCannot indirectly modify readonly property SR::$d
ErrorCannot indirectly modify readonly property SR::$d
ErrorCannot indirectly modify readonly property SR::$d
ErrorCannot indirectly modify readonly property SR::$d
ErrorCannot indirectly modify readonly property SR::$d
ErrorCannot indirectly modify readonly property SR::$d
ErrorCannot indirectly modify readonly property SR::$d
ErrorCannot indirectly modify readonly property SR::$d
ErrorCannot indirectly modify readonly property SR::$d
ErrorCannot indirectly modify readonly property SR::$d
ErrorCannot indirectly modify readonly property SR::$d
ErrorCannot indirectly modify readonly property SR::$d
ErrorCannot indirectly modify readonly property SR::$d
ErrorCannot indirectly modify readonly property SR::$d
ErrorCannot indirectly modify readonly property SR::$d
ErrorCannot indirectly modify readonly property SR::$d
ErrorCannot indirectly modify readonly property SR::$d
ErrorCannot indirectly modify readonly property SR::$d
ErrorCannot indirectly modify readonly property SR::$d
ErrorCannot indirectly modify readonly property SR::$d
ErrorCannot indirectly modify readonly property SR::$d
ErrorCannot indirectly modify readonly property SR::$d
ErrorCannot indirectly modify readonly property SR::$d
ErrorCannot indirectly modify readonly property SR::$d
ErrorCannot indirectly modify readonly property SR::$d
ErrorCannot indirectly modify readonly property SR::$d
ErrorCannot indirectly modify readonly property SR::$d
SU
["name",1,null,{"name":1}]
["other",0,{"name":1},{"name":1,"other":0}]
["five","5",{"name":1,"other":0},{"name":1,"other":0,"five":"5"}]
[5,"x",{"name":1,"other":0,"five":"5"},{"name":1,"other":0,"five":"5","5":"x"}]
[-3,"y",{"name":1,"other":0,"five":"5","5":"x"},{"name":1,"other":0,"five":"5","5":"x","-3":"y"}]
["-x",2,{"name":1,"other":0,"five":"5","5":"x","-3":"y"},{"name":1,"other":0,"five":"5","5":"x","-3":"y","-x":2}]
["","e",{"name":1,"other":0,"five":"5","5":"x","-3":"y","-x":2},{"name":1,"other":0,"five":"5","5":"x","-3":"y","-x":2,"":"e"}]
["z",null,{"name":1,"other":0,"five":"5","5":"x","-3":"y","-x":2,"":"e"},{"name":1,"other":0,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null}]
["l",[1,2],{"name":1,"other":0,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null},{"name":1,"other":0,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]}]
["name",1,{"name":1,"other":0,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]},{"name":1,"other":0,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]}]
["other",1,{"name":1,"other":0,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]},{"name":1,"other":1,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]}]
["five","5",{"name":1,"other":1,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]},{"name":1,"other":1,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]}]
[5,"x",{"name":1,"other":1,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]},{"name":1,"other":1,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]}]
[-3,"y",{"name":1,"other":1,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]},{"name":1,"other":1,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]}]
["-x",2,{"name":1,"other":1,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]},{"name":1,"other":1,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]}]
["","e",{"name":1,"other":1,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]},{"name":1,"other":1,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]}]
["z",null,{"name":1,"other":1,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]},{"name":1,"other":1,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]}]
["l",[1,2],{"name":1,"other":1,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]},{"name":1,"other":1,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]}]
["name",1,{"name":1,"other":1,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]},{"name":1,"other":1,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]}]
["other",2,{"name":1,"other":1,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]},{"name":1,"other":2,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]}]
["five","5",{"name":1,"other":2,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]},{"name":1,"other":2,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]}]
[5,"x",{"name":1,"other":2,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]},{"name":1,"other":2,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]}]
[-3,"y",{"name":1,"other":2,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]},{"name":1,"other":2,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]}]
["-x",2,{"name":1,"other":2,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]},{"name":1,"other":2,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]}]
["","e",{"name":1,"other":2,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]},{"name":1,"other":2,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]}]
["z",null,{"name":1,"other":2,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]},{"name":1,"other":2,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]}]
["l",[1,2],{"name":1,"other":2,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]},{"name":1,"other":2,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]}]
{Creation of dynamic property SU::$name is deprecated}{Undefined property: SU::$name}{Increment on non-numeric string is deprecated, use str_increment() instead}int(8)
bool(false)
Array
(
    [name] => 9
    [other] => 2
    [five] => 5
    [5] => x
    [-3] => y
    [-x] => 2
    [] => e
    [z] => 
    [l] => Array
        (
            [0] => 1
            [1] => 2
        )

    [name2] => 9
    [q] => 8
)
SI
ErrorTyped property SI::$d must not be accessed before initialization
ErrorTyped property SI::$d must not be accessed before initialization
ErrorTyped property SI::$d must not be accessed before initialization
ErrorTyped property SI::$d must not be accessed before initialization
ErrorTyped property SI::$d must not be accessed before initialization
ErrorTyped property SI::$d must not be accessed before initialization
ErrorTyped property SI::$d must not be accessed before initialization
ErrorTyped property SI::$d must not be accessed before initialization
ErrorTyped property SI::$d must not be accessed before initialization
ErrorTyped property SI::$d must not be accessed before initialization
ErrorTyped property SI::$d must not be accessed before initialization
ErrorTyped property SI::$d must not be accessed before initialization
ErrorTyped property SI::$d must not be accessed before initialization
ErrorTyped property SI::$d must not be accessed before initialization
ErrorTyped property SI::$d must not be accessed before initialization
ErrorTyped property SI::$d must not be accessed before initialization
ErrorTyped property SI::$d must not be accessed before initialization
ErrorTyped property SI::$d must not be accessed before initialization
ErrorTyped property SI::$d must not be accessed before initialization
ErrorTyped property SI::$d must not be accessed before initialization
ErrorTyped property SI::$d must not be accessed before initialization
ErrorTyped property SI::$d must not be accessed before initialization
ErrorTyped property SI::$d must not be accessed before initialization
ErrorTyped property SI::$d must not be accessed before initialization
ErrorTyped property SI::$d must not be accessed before initialization
ErrorTyped property SI::$d must not be accessed before initialization
ErrorTyped property SI::$d must not be accessed before initialization
ErrorTyped property SI::$d must not be accessed before initialization
SS
TypeErrorCannot access offset of type string on string
TypeErrorCannot access offset of type string on string
TypeErrorCannot access offset of type string on string
[5,"x","str","str  x"]
[-3,"y","str  x","stry x"]
TypeErrorCannot access offset of type string on string
TypeErrorCannot access offset of type string on string
TypeErrorCannot access offset of type string on string
TypeErrorCannot access offset of type string on string
TypeErrorCannot access offset of type string on string
TypeErrorCannot access offset of type string on string
TypeErrorCannot access offset of type string on string
[5,"x","stry x","stry x"]
[-3,"y","stry x","stry x"]
TypeErrorCannot access offset of type string on string
TypeErrorCannot access offset of type string on string
TypeErrorCannot access offset of type string on string
TypeErrorCannot access offset of type string on string
TypeErrorCannot access offset of type string on string
TypeErrorCannot access offset of type string on string
TypeErrorCannot access offset of type string on string
[5,"x","stry x","stry x"]
[-3,"y","stry x","stry x"]
TypeErrorCannot access offset of type string on string
TypeErrorCannot access offset of type string on string
TypeErrorCannot access offset of type string on string
TypeErrorCannot access offset of type string on string
TypeErrorCannot access offset of type string on string
SO
["name",1,{"name":1},{"name":1}]
["other",0,{"name":1,"other":0},{"name":1,"other":0}]
["five","5",{"name":1,"other":0,"five":"5"},{"name":1,"other":0,"five":"5"}]
[5,"x",{"name":1,"other":0,"five":"5","5":"x"},{"name":1,"other":0,"five":"5","5":"x"}]
[-3,"y",{"name":1,"other":0,"five":"5","5":"x","-3":"y"},{"name":1,"other":0,"five":"5","5":"x","-3":"y"}]
["-x",2,{"name":1,"other":0,"five":"5","5":"x","-3":"y","-x":2},{"name":1,"other":0,"five":"5","5":"x","-3":"y","-x":2}]
["","e",{"name":1,"other":0,"five":"5","5":"x","-3":"y","-x":2,"":"e"},{"name":1,"other":0,"five":"5","5":"x","-3":"y","-x":2,"":"e"}]
["z",null,{"name":1,"other":0,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null},{"name":1,"other":0,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null}]
["l",[1,2],{"name":1,"other":0,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]},{"name":1,"other":0,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]}]
["name",1,{"name":1,"other":0,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]},{"name":1,"other":0,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]}]
["other",1,{"name":1,"other":1,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]},{"name":1,"other":1,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]}]
["five","5",{"name":1,"other":1,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]},{"name":1,"other":1,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]}]
[5,"x",{"name":1,"other":1,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]},{"name":1,"other":1,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]}]
[-3,"y",{"name":1,"other":1,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]},{"name":1,"other":1,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]}]
["-x",2,{"name":1,"other":1,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]},{"name":1,"other":1,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]}]
["","e",{"name":1,"other":1,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]},{"name":1,"other":1,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]}]
["z",null,{"name":1,"other":1,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]},{"name":1,"other":1,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]}]
["l",[1,2],{"name":1,"other":1,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]},{"name":1,"other":1,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]}]
["name",1,{"name":1,"other":1,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]},{"name":1,"other":1,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]}]
["other",2,{"name":1,"other":2,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]},{"name":1,"other":2,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]}]
["five","5",{"name":1,"other":2,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]},{"name":1,"other":2,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]}]
[5,"x",{"name":1,"other":2,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]},{"name":1,"other":2,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]}]
[-3,"y",{"name":1,"other":2,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]},{"name":1,"other":2,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]}]
["-x",2,{"name":1,"other":2,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]},{"name":1,"other":2,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]}]
["","e",{"name":1,"other":2,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]},{"name":1,"other":2,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]}]
["z",null,{"name":1,"other":2,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]},{"name":1,"other":2,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]}]
["l",[1,2],{"name":1,"other":2,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]},{"name":1,"other":2,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]}]
{Creation of dynamic property SO::$name is deprecated}{Undefined property: SO::$name}{Increment on non-numeric string is deprecated, use str_increment() instead}int(8)
bool(true)
ArrayObject Object
(
    [storage:ArrayObject:private] => Array
        (
            [name] => 9
            [other] => 2
            [five] => 5
            [5] => x
            [-3] => y
            [-x] => 2
            [] => e
            [z] => 
            [l] => Array
                (
                    [0] => 1
                    [1] => 2
                )

            [name2] => 9
            [q] => 8
        )

)
SV
["name",1,[],{"name":1}]
["other",0,{"name":1},{"name":1,"other":0}]
["five","5",{"name":1,"other":0},{"name":1,"other":0,"five":"5"}]
[5,"x",{"name":1,"other":0,"five":"5"},{"name":1,"other":0,"five":"5","5":"x"}]
[-3,"y",{"name":1,"other":0,"five":"5","5":"x"},{"name":1,"other":0,"five":"5","5":"x","-3":"y"}]
["-x",2,{"name":1,"other":0,"five":"5","5":"x","-3":"y"},{"name":1,"other":0,"five":"5","5":"x","-3":"y","-x":2}]
["","e",{"name":1,"other":0,"five":"5","5":"x","-3":"y","-x":2},{"name":1,"other":0,"five":"5","5":"x","-3":"y","-x":2,"":"e"}]
["z",null,{"name":1,"other":0,"five":"5","5":"x","-3":"y","-x":2,"":"e"},{"name":1,"other":0,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null}]
["l",[1,2],{"name":1,"other":0,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null},{"name":1,"other":0,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]}]
["name",1,{"name":1,"other":0,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]},{"name":1,"other":0,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]}]
["other",1,{"name":1,"other":0,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]},{"name":1,"other":1,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]}]
["five","5",{"name":1,"other":1,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]},{"name":1,"other":1,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]}]
[5,"x",{"name":1,"other":1,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]},{"name":1,"other":1,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]}]
[-3,"y",{"name":1,"other":1,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]},{"name":1,"other":1,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]}]
["-x",2,{"name":1,"other":1,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]},{"name":1,"other":1,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]}]
["","e",{"name":1,"other":1,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]},{"name":1,"other":1,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]}]
["z",null,{"name":1,"other":1,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]},{"name":1,"other":1,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]}]
["l",[1,2],{"name":1,"other":1,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]},{"name":1,"other":1,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]}]
["name",1,{"name":1,"other":1,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]},{"name":1,"other":1,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]}]
["other",2,{"name":1,"other":1,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]},{"name":1,"other":2,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]}]
["five","5",{"name":1,"other":2,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]},{"name":1,"other":2,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]}]
[5,"x",{"name":1,"other":2,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]},{"name":1,"other":2,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]}]
[-3,"y",{"name":1,"other":2,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]},{"name":1,"other":2,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]}]
["-x",2,{"name":1,"other":2,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]},{"name":1,"other":2,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]}]
["","e",{"name":1,"other":2,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]},{"name":1,"other":2,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]}]
["z",null,{"name":1,"other":2,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]},{"name":1,"other":2,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]}]
["l",[1,2],{"name":1,"other":2,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]},{"name":1,"other":2,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]}]
{Creation of dynamic property SV::$name is deprecated}{Undefined property: SV::$name}{Increment on non-numeric string is deprecated, use str_increment() instead}int(8)
bool(false)
Array
(
    [name] => 9
    [other] => 2
    [five] => 5
    [5] => x
    [-3] => y
    [-x] => 2
    [] => e
    [z] => 
    [l] => Array
        (
            [0] => 1
            [1] => 2
        )

    [name2] => 9
    [q] => 8
)
SV2
["name",1,[],{"name":1}]
["other",0,{"name":1},{"name":1,"other":0}]
["five","5",{"name":1,"other":0},{"name":1,"other":0,"five":"5"}]
[5,"x",{"name":1,"other":0,"five":"5"},{"name":1,"other":0,"five":"5","5":"x"}]
[-3,"y",{"name":1,"other":0,"five":"5","5":"x"},{"name":1,"other":0,"five":"5","5":"x","-3":"y"}]
["-x",2,{"name":1,"other":0,"five":"5","5":"x","-3":"y"},{"name":1,"other":0,"five":"5","5":"x","-3":"y","-x":2}]
["","e",{"name":1,"other":0,"five":"5","5":"x","-3":"y","-x":2},{"name":1,"other":0,"five":"5","5":"x","-3":"y","-x":2,"":"e"}]
["z",null,{"name":1,"other":0,"five":"5","5":"x","-3":"y","-x":2,"":"e"},{"name":1,"other":0,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null}]
["l",[1,2],{"name":1,"other":0,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null},{"name":1,"other":0,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]}]
["name",1,{"name":1,"other":0,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]},{"name":1,"other":0,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]}]
["other",1,{"name":1,"other":0,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]},{"name":1,"other":1,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]}]
["five","5",{"name":1,"other":1,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]},{"name":1,"other":1,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]}]
[5,"x",{"name":1,"other":1,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]},{"name":1,"other":1,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]}]
[-3,"y",{"name":1,"other":1,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]},{"name":1,"other":1,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]}]
["-x",2,{"name":1,"other":1,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]},{"name":1,"other":1,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]}]
["","e",{"name":1,"other":1,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]},{"name":1,"other":1,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]}]
["z",null,{"name":1,"other":1,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]},{"name":1,"other":1,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]}]
["l",[1,2],{"name":1,"other":1,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]},{"name":1,"other":1,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]}]
["name",1,{"name":1,"other":1,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]},{"name":1,"other":1,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]}]
["other",2,{"name":1,"other":1,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]},{"name":1,"other":2,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]}]
["five","5",{"name":1,"other":2,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]},{"name":1,"other":2,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]}]
[5,"x",{"name":1,"other":2,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]},{"name":1,"other":2,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]}]
[-3,"y",{"name":1,"other":2,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]},{"name":1,"other":2,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]}]
["-x",2,{"name":1,"other":2,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]},{"name":1,"other":2,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]}]
["","e",{"name":1,"other":2,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]},{"name":1,"other":2,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]}]
["z",null,{"name":1,"other":2,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]},{"name":1,"other":2,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]}]
["l",[1,2],{"name":1,"other":2,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]},{"name":1,"other":2,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]}]
{Creation of dynamic property SV2::$name is deprecated}{Undefined property: SV2::$name}{Increment on non-numeric string is deprecated, use str_increment() instead}int(8)
bool(false)
Array
(
    [name] => 9
    [other] => 2
    [five] => 5
    [5] => x
    [-3] => y
    [-x] => 2
    [] => e
    [z] => 
    [l] => Array
        (
            [0] => 1
            [1] => 2
        )

    [name2] => 9
    [q] => 8
)
Swap
["name",1,[],{"1":"name"}]
["other",0,{"1":"name"},{"1":"name","0":"other"}]
["five","5",{"1":"name","0":"other"},{"1":"name","0":"other","5":"five"}]
[5,"x",{"1":"name","0":"other","5":"five"},{"1":"name","0":"other","5":"five","x":"5"}]
[-3,"y",{"1":"name","0":"other","5":"five","x":"5"},{"1":"name","0":"other","5":"five","x":"5","y":"-3"}]
["-x",2,{"1":"name","0":"other","5":"five","x":"5","y":"-3"},{"1":"name","0":"other","5":"five","x":"5","y":"-3","2":"-x"}]
["","e",{"1":"name","0":"other","5":"five","x":"5","y":"-3","2":"-x"},{"1":"name","0":"other","5":"five","x":"5","y":"-3","2":"-x","e":""}]
{Using null as an array offset is deprecated, use an empty string instead}<__set:20>["z",null,{"1":"name","0":"other","5":"five","x":"5","y":"-3","2":"-x","e":""},{"1":"name","0":"other","5":"five","x":"5","y":"-3","2":"-x","e":"","":"z"}]
TypeErrorCannot access offset of type array on array
["name",1,{"1":"name","0":"other","5":"five","x":"5","y":"-3","2":"-x","e":"","":"z"},{"1":"name","0":"other","5":"five","x":"5","y":"-3","2":"-x","e":"","":"z"}]
["other",1,{"1":"name","0":"other","5":"five","x":"5","y":"-3","2":"-x","e":"","":"z"},{"1":"other","0":"other","5":"five","x":"5","y":"-3","2":"-x","e":"","":"z"}]
["five","5",{"1":"other","0":"other","5":"five","x":"5","y":"-3","2":"-x","e":"","":"z"},{"1":"other","0":"other","5":"five","x":"5","y":"-3","2":"-x","e":"","":"z"}]
[5,"x",{"1":"other","0":"other","5":"five","x":"5","y":"-3","2":"-x","e":"","":"z"},{"1":"other","0":"other","5":"five","x":"5","y":"-3","2":"-x","e":"","":"z"}]
[-3,"y",{"1":"other","0":"other","5":"five","x":"5","y":"-3","2":"-x","e":"","":"z"},{"1":"other","0":"other","5":"five","x":"5","y":"-3","2":"-x","e":"","":"z"}]
["-x",2,{"1":"other","0":"other","5":"five","x":"5","y":"-3","2":"-x","e":"","":"z"},{"1":"other","0":"other","5":"five","x":"5","y":"-3","2":"-x","e":"","":"z"}]
["","e",{"1":"other","0":"other","5":"five","x":"5","y":"-3","2":"-x","e":"","":"z"},{"1":"other","0":"other","5":"five","x":"5","y":"-3","2":"-x","e":"","":"z"}]
{Using null as an array offset is deprecated, use an empty string instead}<__set:20>["z",null,{"1":"other","0":"other","5":"five","x":"5","y":"-3","2":"-x","e":"","":"z"},{"1":"other","0":"other","5":"five","x":"5","y":"-3","2":"-x","e":"","":"z"}]
TypeErrorCannot access offset of type array on array
["name",1,{"1":"other","0":"other","5":"five","x":"5","y":"-3","2":"-x","e":"","":"z"},{"1":"name","0":"other","5":"five","x":"5","y":"-3","2":"-x","e":"","":"z"}]
["other",2,{"1":"name","0":"other","5":"five","x":"5","y":"-3","2":"-x","e":"","":"z"},{"1":"name","0":"other","5":"five","x":"5","y":"-3","2":"other","e":"","":"z"}]
["five","5",{"1":"name","0":"other","5":"five","x":"5","y":"-3","2":"other","e":"","":"z"},{"1":"name","0":"other","5":"five","x":"5","y":"-3","2":"other","e":"","":"z"}]
[5,"x",{"1":"name","0":"other","5":"five","x":"5","y":"-3","2":"other","e":"","":"z"},{"1":"name","0":"other","5":"five","x":"5","y":"-3","2":"other","e":"","":"z"}]
[-3,"y",{"1":"name","0":"other","5":"five","x":"5","y":"-3","2":"other","e":"","":"z"},{"1":"name","0":"other","5":"five","x":"5","y":"-3","2":"other","e":"","":"z"}]
["-x",2,{"1":"name","0":"other","5":"five","x":"5","y":"-3","2":"other","e":"","":"z"},{"1":"name","0":"other","5":"five","x":"5","y":"-3","2":"-x","e":"","":"z"}]
["","e",{"1":"name","0":"other","5":"five","x":"5","y":"-3","2":"-x","e":"","":"z"},{"1":"name","0":"other","5":"five","x":"5","y":"-3","2":"-x","e":"","":"z"}]
{Using null as an array offset is deprecated, use an empty string instead}<__set:20>["z",null,{"1":"name","0":"other","5":"five","x":"5","y":"-3","2":"-x","e":"","":"z"},{"1":"name","0":"other","5":"five","x":"5","y":"-3","2":"-x","e":"","":"z"}]
TypeErrorCannot access offset of type array on array
{Creation of dynamic property Swap::$name is deprecated}{Undefined property: Swap::$name}{Increment on non-numeric string is deprecated, use str_increment() instead}int(8)
bool(false)
Array
(
    [1] => name
    [0] => other
    [5] => five
    [x] => 5
    [y] => -3
    [2] => -x
    [e] => 
    [] => z
    [lit] => name
    [9] => name
    [8] => q
)
More
.["name",1,[],{"name":1}]
.["other",0,{"name":1},{"name":1,"other":0}]
.["five","5",{"name":1,"other":0},{"name":1,"other":0,"five":"5"}]
.[5,"x",{"name":1,"other":0,"five":"5"},{"name":1,"other":0,"five":"5","5":"x"}]
.[-3,"y",{"name":1,"other":0,"five":"5","5":"x"},{"name":1,"other":0,"five":"5","5":"x","-3":"y"}]
.["-x",2,{"name":1,"other":0,"five":"5","5":"x","-3":"y"},{"name":1,"other":0,"five":"5","5":"x","-3":"y","-x":2}]
.["","e",{"name":1,"other":0,"five":"5","5":"x","-3":"y","-x":2},{"name":1,"other":0,"five":"5","5":"x","-3":"y","-x":2,"":"e"}]
.["z",null,{"name":1,"other":0,"five":"5","5":"x","-3":"y","-x":2,"":"e"},{"name":1,"other":0,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null}]
.["l",[1,2],{"name":1,"other":0,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null},{"name":1,"other":0,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]}]
.["name",1,{"name":1,"other":0,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]},{"name":1,"other":0,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]}]
.["other",1,{"name":1,"other":0,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]},{"name":1,"other":1,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]}]
.["five","5",{"name":1,"other":1,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]},{"name":1,"other":1,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]}]
.[5,"x",{"name":1,"other":1,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]},{"name":1,"other":1,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]}]
.[-3,"y",{"name":1,"other":1,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]},{"name":1,"other":1,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]}]
.["-x",2,{"name":1,"other":1,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]},{"name":1,"other":1,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]}]
.["","e",{"name":1,"other":1,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]},{"name":1,"other":1,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]}]
.["z",null,{"name":1,"other":1,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]},{"name":1,"other":1,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]}]
.["l",[1,2],{"name":1,"other":1,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]},{"name":1,"other":1,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]}]
.["name",1,{"name":1,"other":1,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]},{"name":1,"other":1,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]}]
.["other",2,{"name":1,"other":1,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]},{"name":1,"other":2,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]}]
.["five","5",{"name":1,"other":2,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]},{"name":1,"other":2,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]}]
.[5,"x",{"name":1,"other":2,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]},{"name":1,"other":2,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]}]
.[-3,"y",{"name":1,"other":2,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]},{"name":1,"other":2,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]}]
.["-x",2,{"name":1,"other":2,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]},{"name":1,"other":2,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]}]
.["","e",{"name":1,"other":2,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]},{"name":1,"other":2,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]}]
.["z",null,{"name":1,"other":2,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]},{"name":1,"other":2,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]}]
.["l",[1,2],{"name":1,"other":2,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]},{"name":1,"other":2,"five":"5","5":"x","-3":"y","-x":2,"":"e","z":null,"l":[1,2]}]
....{Creation of dynamic property More::$name is deprecated}{Undefined property: More::$name}{Increment on non-numeric string is deprecated, use str_increment() instead}int(8)
bool(false)
Array
(
    [name] => 9
    [other] => 2
    [five] => 5
    [5] => x
    [-3] => y
    [-x] => 2
    [] => e
    [z] => 
    [l] => Array
        (
            [0] => 1
            [1] => 2
        )

    [name2] => 9
    [q] => 8
)
Two
["name",1,[],{"1":1,"name":1}]
["other",0,{"1":1,"name":1},{"1":1,"name":1,"0":1,"other":1}]
["five","5",{"1":1,"name":1,"0":1,"other":1},{"1":1,"name":1,"0":1,"other":1,"5":1,"five":1}]
[5,"x",{"1":1,"name":1,"0":1,"other":1,"5":1,"five":1},{"1":1,"name":1,"0":1,"other":1,"5":1,"five":1,"x":1}]
[-3,"y",{"1":1,"name":1,"0":1,"other":1,"5":1,"five":1,"x":1},{"1":1,"name":1,"0":1,"other":1,"5":1,"five":1,"x":1,"y":1,"-3":1}]
["-x",2,{"1":1,"name":1,"0":1,"other":1,"5":1,"five":1,"x":1,"y":1,"-3":1},{"1":1,"name":1,"0":1,"other":1,"5":1,"five":1,"x":1,"y":1,"-3":1,"2":1,"-x":1}]
["","e",{"1":1,"name":1,"0":1,"other":1,"5":1,"five":1,"x":1,"y":1,"-3":1,"2":1,"-x":1},{"1":1,"name":1,"0":1,"other":1,"5":1,"five":1,"x":1,"y":1,"-3":1,"2":1,"-x":1,"e":1,"":1}]
{Using null as an array offset is deprecated, use an empty string instead}<__set:20>["z",null,{"1":1,"name":1,"0":1,"other":1,"5":1,"five":1,"x":1,"y":1,"-3":1,"2":1,"-x":1,"e":1,"":1},{"1":1,"name":1,"0":1,"other":1,"5":1,"five":1,"x":1,"y":1,"-3":1,"2":1,"-x":1,"e":1,"":1,"z":1}]
TypeErrorCannot access offset of type array on array
["name",1,{"1":1,"name":1,"0":1,"other":1,"5":1,"five":1,"x":1,"y":1,"-3":1,"2":1,"-x":1,"e":1,"":1,"z":1},{"1":1,"name":1,"0":1,"other":1,"5":1,"five":1,"x":1,"y":1,"-3":1,"2":1,"-x":1,"e":1,"":1,"z":1}]
["other",1,{"1":1,"name":1,"0":1,"other":1,"5":1,"five":1,"x":1,"y":1,"-3":1,"2":1,"-x":1,"e":1,"":1,"z":1},{"1":1,"name":1,"0":1,"other":1,"5":1,"five":1,"x":1,"y":1,"-3":1,"2":1,"-x":1,"e":1,"":1,"z":1}]
["five","5",{"1":1,"name":1,"0":1,"other":1,"5":1,"five":1,"x":1,"y":1,"-3":1,"2":1,"-x":1,"e":1,"":1,"z":1},{"1":1,"name":1,"0":1,"other":1,"5":1,"five":1,"x":1,"y":1,"-3":1,"2":1,"-x":1,"e":1,"":1,"z":1}]
[5,"x",{"1":1,"name":1,"0":1,"other":1,"5":1,"five":1,"x":1,"y":1,"-3":1,"2":1,"-x":1,"e":1,"":1,"z":1},{"1":1,"name":1,"0":1,"other":1,"5":1,"five":1,"x":1,"y":1,"-3":1,"2":1,"-x":1,"e":1,"":1,"z":1}]
[-3,"y",{"1":1,"name":1,"0":1,"other":1,"5":1,"five":1,"x":1,"y":1,"-3":1,"2":1,"-x":1,"e":1,"":1,"z":1},{"1":1,"name":1,"0":1,"other":1,"5":1,"five":1,"x":1,"y":1,"-3":1,"2":1,"-x":1,"e":1,"":1,"z":1}]
["-x",2,{"1":1,"name":1,"0":1,"other":1,"5":1,"five":1,"x":1,"y":1,"-3":1,"2":1,"-x":1,"e":1,"":1,"z":1},{"1":1,"name":1,"0":1,"other":1,"5":1,"five":1,"x":1,"y":1,"-3":1,"2":1,"-x":1,"e":1,"":1,"z":1}]
["","e",{"1":1,"name":1,"0":1,"other":1,"5":1,"five":1,"x":1,"y":1,"-3":1,"2":1,"-x":1,"e":1,"":1,"z":1},{"1":1,"name":1,"0":1,"other":1,"5":1,"five":1,"x":1,"y":1,"-3":1,"2":1,"-x":1,"e":1,"":1,"z":1}]
{Using null as an array offset is deprecated, use an empty string instead}<__set:20>["z",null,{"1":1,"name":1,"0":1,"other":1,"5":1,"five":1,"x":1,"y":1,"-3":1,"2":1,"-x":1,"e":1,"":1,"z":1},{"1":1,"name":1,"0":1,"other":1,"5":1,"five":1,"x":1,"y":1,"-3":1,"2":1,"-x":1,"e":1,"":1,"z":1}]
TypeErrorCannot access offset of type array on array
["name",1,{"1":1,"name":1,"0":1,"other":1,"5":1,"five":1,"x":1,"y":1,"-3":1,"2":1,"-x":1,"e":1,"":1,"z":1},{"1":1,"name":1,"0":1,"other":1,"5":1,"five":1,"x":1,"y":1,"-3":1,"2":1,"-x":1,"e":1,"":1,"z":1}]
["other",2,{"1":1,"name":1,"0":1,"other":1,"5":1,"five":1,"x":1,"y":1,"-3":1,"2":1,"-x":1,"e":1,"":1,"z":1},{"1":1,"name":1,"0":1,"other":1,"5":1,"five":1,"x":1,"y":1,"-3":1,"2":1,"-x":1,"e":1,"":1,"z":1}]
["five","5",{"1":1,"name":1,"0":1,"other":1,"5":1,"five":1,"x":1,"y":1,"-3":1,"2":1,"-x":1,"e":1,"":1,"z":1},{"1":1,"name":1,"0":1,"other":1,"5":1,"five":1,"x":1,"y":1,"-3":1,"2":1,"-x":1,"e":1,"":1,"z":1}]
[5,"x",{"1":1,"name":1,"0":1,"other":1,"5":1,"five":1,"x":1,"y":1,"-3":1,"2":1,"-x":1,"e":1,"":1,"z":1},{"1":1,"name":1,"0":1,"other":1,"5":1,"five":1,"x":1,"y":1,"-3":1,"2":1,"-x":1,"e":1,"":1,"z":1}]
[-3,"y",{"1":1,"name":1,"0":1,"other":1,"5":1,"five":1,"x":1,"y":1,"-3":1,"2":1,"-x":1,"e":1,"":1,"z":1},{"1":1,"name":1,"0":1,"other":1,"5":1,"five":1,"x":1,"y":1,"-3":1,"2":1,"-x":1,"e":1,"":1,"z":1}]
["-x",2,{"1":1,"name":1,"0":1,"other":1,"5":1,"five":1,"x":1,"y":1,"-3":1,"2":1,"-x":1,"e":1,"":1,"z":1},{"1":1,"name":1,"0":1,"other":1,"5":1,"five":1,"x":1,"y":1,"-3":1,"2":1,"-x":1,"e":1,"":1,"z":1}]
["","e",{"1":1,"name":1,"0":1,"other":1,"5":1,"five":1,"x":1,"y":1,"-3":1,"2":1,"-x":1,"e":1,"":1,"z":1},{"1":1,"name":1,"0":1,"other":1,"5":1,"five":1,"x":1,"y":1,"-3":1,"2":1,"-x":1,"e":1,"":1,"z":1}]
{Using null as an array offset is deprecated, use an empty string instead}<__set:20>["z",null,{"1":1,"name":1,"0":1,"other":1,"5":1,"five":1,"x":1,"y":1,"-3":1,"2":1,"-x":1,"e":1,"":1,"z":1},{"1":1,"name":1,"0":1,"other":1,"5":1,"five":1,"x":1,"y":1,"-3":1,"2":1,"-x":1,"e":1,"":1,"z":1}]
TypeErrorCannot access offset of type array on array
{Creation of dynamic property Two::$name is deprecated}{Undefined property: Two::$name}{Increment on non-numeric string is deprecated, use str_increment() instead}int(8)
bool(false)
Array
(
    [1] => 1
    [name] => 1
    [0] => 1
    [other] => 1
    [5] => 1
    [five] => 1
    [x] => 1
    [y] => 1
    [-3] => 1
    [2] => 1
    [-x] => 1
    [e] => 1
    [] => 1
    [z] => 1
    [lit] => 1
    [9] => 1
    [name2] => 1
    [8] => 1
    [q] => 1
)
string(7) "through"
int(3)
int(3)
string(2) "cl"
NULL
int(1)
int(3)
int(2)
array(1) {
  ["a"]=>
  int(1)
}
array(2) {
  ["a"]=>
  int(1)
  ["b"]=>
  int(2)
}
