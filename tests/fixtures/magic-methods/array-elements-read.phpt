--TEST--
__get and __isset that read an element of the object's own array
--FILE--
<?php
ob_start(fn($text) => str_replace([__FILE__, __DIR__ . '/'], ['FILE', ''], $text));
class A { public $log = []; protected $d = ['name' => 5, 'nul' => null, '5' => 'five', '-3' => 'm3', '-x' => 'dash', '' => 'empty', 'obj' => null, 7 => 'seven', 'arr' => ['a' => 1]];
 function __construct(public $kind = 0) { $this->d['obj'] = new stdClass; $x = 'refd'; $this->d['ref'] = &$x; } }
class Coal extends A { function __get($k) { return $this->d[$k] ?? null; } function __isset($k) { return isset($this->d[$k]); } }
class Plain extends A { function __get($k) { return $this->d[$k]; } function __isset($k) { return isset($this->d[$k]); } }
class IfSet extends A { function __get($k) { if (isset($this->d[$k])) { return $this->d[$k]; } echo "[miss $k]"; return 'none'; } }
class Tern extends A { function __get($k) { return isset($this->d[$k]) ? $this->d[$k] : "tern-$k"; } }
class Other extends A { protected $e = ['name' => 'other']; function __get($k) { if (isset($this->d[$k])) { return $this->e[$k]; } return 'no'; } }
class Deflt extends A { function __get($k) { return $this->d[$k] ?? 'dflt'; } }
class Same extends A { function __get($k) { return $this->d[$k] ?? $k; } }
class Typed extends A { function __get(string $k): ?int { return $this->d[$k] ?? null; } }
class TypedS extends A { function __get(string $k): string { return $this->d[$k]; } }
class Priv { private $d = ['name' => 'priv']; function __get($k) { return $this->d[$k] ?? null; } }
class Sub extends Priv { protected $d2 = 1; public $d = ['name' => 'sub']; }
class NoArr { protected $d = 'string'; function __get($k) { return $this->d[$k] ?? null; } }
class Obj2 { protected $d; function __construct() { $this->d = new ArrayObject(['name' => 'ao']); } function __get($k) { return $this->d[$k] ?? null; } }
class Uninit { protected array $d; function __get($k) { return $this->d[$k] ?? null; } function init() { $this->d = ['name' => 1]; return $this; } }
class Unst extends Coal { function un() { unset($this->d); return $this; } }
set_error_handler(function ($n, $m) { echo "{", $m, "}"; foreach (debug_backtrace() as $i => $t) if ($i) echo '<', $t['function'], ':', $t['line'] ?? '-', '>'; return true; });
foreach ([new Coal, new Plain, new IfSet, new Tern, new Other, new Deflt, new Same, new Typed, new TypedS, new Priv, new Sub, new NoArr, new Obj2, new Uninit, (new Uninit)->init(), (new Unst)->un()] as $o) {
 echo get_class($o), "\n";
 for ($i = 0; $i < 3; $i++) foreach (['name', 'nul', '5', '-3', '-x', '', 'obj', '7', 'arr', 'ref', 'nope', 'd', 'e'] as $k) {
  try { echo " $k="; var_dump($o->$k); } catch (Throwable $e) { echo get_class($e), $e->getMessage(), "\n"; }
  try { echo '  ', json_encode([isset($o->$k), empty($o->$k), $o->$k ?? 'else']), "\n"; } catch (Throwable $e) { echo get_class($e), $e->getMessage(), "\n"; }
 }
 try { var_dump($o->name, $o->nope, isset($o->name), isset($o->nope), $o->arr['a'] ?? 'x', isset($o->arr['a']), $o->name ?? 1, $o->nul ?? 'n', empty($o->name)); } catch (Throwable $e) { echo get_class($e), $e->getMessage(), "\n"; }
}
--EXPECT--
Coal
 name=int(5)
  [true,false,5]
 nul=NULL
  [false,true,"else"]
 5=string(4) "five"
  [true,false,"five"]
 -3=string(2) "m3"
  [true,false,"m3"]
 -x=string(4) "dash"
  [true,false,"dash"]
 =string(5) "empty"
  [true,false,"empty"]
 obj=object(stdClass)#4 (0) {
}
  [true,false,{}]
 7=string(5) "seven"
  [true,false,"seven"]
 arr=array(1) {
  ["a"]=>
  int(1)
}
  [true,false,{"a":1}]
 ref=string(4) "refd"
  [true,false,"refd"]
 nope=NULL
  [false,true,"else"]
 d=NULL
  [false,true,"else"]
 e=NULL
  [false,true,"else"]
 name=int(5)
  [true,false,5]
 nul=NULL
  [false,true,"else"]
 5=string(4) "five"
  [true,false,"five"]
 -3=string(2) "m3"
  [true,false,"m3"]
 -x=string(4) "dash"
  [true,false,"dash"]
 =string(5) "empty"
  [true,false,"empty"]
 obj=object(stdClass)#4 (0) {
}
  [true,false,{}]
 7=string(5) "seven"
  [true,false,"seven"]
 arr=array(1) {
  ["a"]=>
  int(1)
}
  [true,false,{"a":1}]
 ref=string(4) "refd"
  [true,false,"refd"]
 nope=NULL
  [false,true,"else"]
 d=NULL
  [false,true,"else"]
 e=NULL
  [false,true,"else"]
 name=int(5)
  [true,false,5]
 nul=NULL
  [false,true,"else"]
 5=string(4) "five"
  [true,false,"five"]
 -3=string(2) "m3"
  [true,false,"m3"]
 -x=string(4) "dash"
  [true,false,"dash"]
 =string(5) "empty"
  [true,false,"empty"]
 obj=object(stdClass)#4 (0) {
}
  [true,false,{}]
 7=string(5) "seven"
  [true,false,"seven"]
 arr=array(1) {
  ["a"]=>
  int(1)
}
  [true,false,{"a":1}]
 ref=string(4) "refd"
  [true,false,"refd"]
 nope=NULL
  [false,true,"else"]
 d=NULL
  [false,true,"else"]
 e=NULL
  [false,true,"else"]
int(5)
NULL
bool(true)
bool(false)
int(1)
bool(true)
int(5)
string(1) "n"
bool(false)
Plain
 name=int(5)
  [true,false,5]
 nul=NULL
  [false,true,"else"]
 5=string(4) "five"
  [true,false,"five"]
 -3=string(2) "m3"
  [true,false,"m3"]
 -x=string(4) "dash"
  [true,false,"dash"]
 =string(5) "empty"
  [true,false,"empty"]
 obj=object(stdClass)#6 (0) {
}
  [true,false,{}]
 7=string(5) "seven"
  [true,false,"seven"]
 arr=array(1) {
  ["a"]=>
  int(1)
}
  [true,false,{"a":1}]
 ref=string(4) "refd"
  [true,false,"refd"]
 nope={Undefined array key "nope"}<__get:24>NULL
  [false,true,"else"]
 d={Undefined array key "d"}<__get:24>NULL
  [false,true,"else"]
 e={Undefined array key "e"}<__get:24>NULL
  [false,true,"else"]
 name=int(5)
  [true,false,5]
 nul=NULL
  [false,true,"else"]
 5=string(4) "five"
  [true,false,"five"]
 -3=string(2) "m3"
  [true,false,"m3"]
 -x=string(4) "dash"
  [true,false,"dash"]
 =string(5) "empty"
  [true,false,"empty"]
 obj=object(stdClass)#6 (0) {
}
  [true,false,{}]
 7=string(5) "seven"
  [true,false,"seven"]
 arr=array(1) {
  ["a"]=>
  int(1)
}
  [true,false,{"a":1}]
 ref=string(4) "refd"
  [true,false,"refd"]
 nope={Undefined array key "nope"}<__get:24>NULL
  [false,true,"else"]
 d={Undefined array key "d"}<__get:24>NULL
  [false,true,"else"]
 e={Undefined array key "e"}<__get:24>NULL
  [false,true,"else"]
 name=int(5)
  [true,false,5]
 nul=NULL
  [false,true,"else"]
 5=string(4) "five"
  [true,false,"five"]
 -3=string(2) "m3"
  [true,false,"m3"]
 -x=string(4) "dash"
  [true,false,"dash"]
 =string(5) "empty"
  [true,false,"empty"]
 obj=object(stdClass)#6 (0) {
}
  [true,false,{}]
 7=string(5) "seven"
  [true,false,"seven"]
 arr=array(1) {
  ["a"]=>
  int(1)
}
  [true,false,{"a":1}]
 ref=string(4) "refd"
  [true,false,"refd"]
 nope={Undefined array key "nope"}<__get:24>NULL
  [false,true,"else"]
 d={Undefined array key "d"}<__get:24>NULL
  [false,true,"else"]
 e={Undefined array key "e"}<__get:24>NULL
  [false,true,"else"]
{Undefined array key "nope"}<__get:27>int(5)
NULL
bool(true)
bool(false)
int(1)
bool(true)
int(5)
string(1) "n"
bool(false)
IfSet
 name=int(5)
  [false,true,5]
 nul=[miss nul]string(4) "none"
  [miss nul][false,true,"none"]
 5=string(4) "five"
  [false,true,"five"]
 -3=string(2) "m3"
  [false,true,"m3"]
 -x=string(4) "dash"
  [false,true,"dash"]
 =string(5) "empty"
  [false,true,"empty"]
 obj=object(stdClass)#8 (0) {
}
  [false,true,{}]
 7=string(5) "seven"
  [false,true,"seven"]
 arr=array(1) {
  ["a"]=>
  int(1)
}
  [false,true,{"a":1}]
 ref=string(4) "refd"
  [false,true,"refd"]
 nope=[miss nope]string(4) "none"
  [miss nope][false,true,"none"]
 d=[miss d]string(4) "none"
  [miss d][false,true,"none"]
 e=[miss e]string(4) "none"
  [miss e][false,true,"none"]
 name=int(5)
  [false,true,5]
 nul=[miss nul]string(4) "none"
  [miss nul][false,true,"none"]
 5=string(4) "five"
  [false,true,"five"]
 -3=string(2) "m3"
  [false,true,"m3"]
 -x=string(4) "dash"
  [false,true,"dash"]
 =string(5) "empty"
  [false,true,"empty"]
 obj=object(stdClass)#8 (0) {
}
  [false,true,{}]
 7=string(5) "seven"
  [false,true,"seven"]
 arr=array(1) {
  ["a"]=>
  int(1)
}
  [false,true,{"a":1}]
 ref=string(4) "refd"
  [false,true,"refd"]
 nope=[miss nope]string(4) "none"
  [miss nope][false,true,"none"]
 d=[miss d]string(4) "none"
  [miss d][false,true,"none"]
 e=[miss e]string(4) "none"
  [miss e][false,true,"none"]
 name=int(5)
  [false,true,5]
 nul=[miss nul]string(4) "none"
  [miss nul][false,true,"none"]
 5=string(4) "five"
  [false,true,"five"]
 -3=string(2) "m3"
  [false,true,"m3"]
 -x=string(4) "dash"
  [false,true,"dash"]
 =string(5) "empty"
  [false,true,"empty"]
 obj=object(stdClass)#8 (0) {
}
  [false,true,{}]
 7=string(5) "seven"
  [false,true,"seven"]
 arr=array(1) {
  ["a"]=>
  int(1)
}
  [false,true,{"a":1}]
 ref=string(4) "refd"
  [false,true,"refd"]
 nope=[miss nope]string(4) "none"
  [miss nope][false,true,"none"]
 d=[miss d]string(4) "none"
  [miss d][false,true,"none"]
 e=[miss e]string(4) "none"
  [miss e][false,true,"none"]
[miss nope][miss nul]int(5)
string(4) "none"
bool(false)
bool(false)
int(1)
bool(true)
int(5)
string(4) "none"
bool(true)
Tern
 name=int(5)
  [false,true,5]
 nul=string(8) "tern-nul"
  [false,true,"tern-nul"]
 5=string(4) "five"
  [false,true,"five"]
 -3=string(2) "m3"
  [false,true,"m3"]
 -x=string(4) "dash"
  [false,true,"dash"]
 =string(5) "empty"
  [false,true,"empty"]
 obj=object(stdClass)#10 (0) {
}
  [false,true,{}]
 7=string(5) "seven"
  [false,true,"seven"]
 arr=array(1) {
  ["a"]=>
  int(1)
}
  [false,true,{"a":1}]
 ref=string(4) "refd"
  [false,true,"refd"]
 nope=string(9) "tern-nope"
  [false,true,"tern-nope"]
 d=string(6) "tern-d"
  [false,true,"tern-d"]
 e=string(6) "tern-e"
  [false,true,"tern-e"]
 name=int(5)
  [false,true,5]
 nul=string(8) "tern-nul"
  [false,true,"tern-nul"]
 5=string(4) "five"
  [false,true,"five"]
 -3=string(2) "m3"
  [false,true,"m3"]
 -x=string(4) "dash"
  [false,true,"dash"]
 =string(5) "empty"
  [false,true,"empty"]
 obj=object(stdClass)#10 (0) {
}
  [false,true,{}]
 7=string(5) "seven"
  [false,true,"seven"]
 arr=array(1) {
  ["a"]=>
  int(1)
}
  [false,true,{"a":1}]
 ref=string(4) "refd"
  [false,true,"refd"]
 nope=string(9) "tern-nope"
  [false,true,"tern-nope"]
 d=string(6) "tern-d"
  [false,true,"tern-d"]
 e=string(6) "tern-e"
  [false,true,"tern-e"]
 name=int(5)
  [false,true,5]
 nul=string(8) "tern-nul"
  [false,true,"tern-nul"]
 5=string(4) "five"
  [false,true,"five"]
 -3=string(2) "m3"
  [false,true,"m3"]
 -x=string(4) "dash"
  [false,true,"dash"]
 =string(5) "empty"
  [false,true,"empty"]
 obj=object(stdClass)#10 (0) {
}
  [false,true,{}]
 7=string(5) "seven"
  [false,true,"seven"]
 arr=array(1) {
  ["a"]=>
  int(1)
}
  [false,true,{"a":1}]
 ref=string(4) "refd"
  [false,true,"refd"]
 nope=string(9) "tern-nope"
  [false,true,"tern-nope"]
 d=string(6) "tern-d"
  [false,true,"tern-d"]
 e=string(6) "tern-e"
  [false,true,"tern-e"]
int(5)
string(9) "tern-nope"
bool(false)
bool(false)
int(1)
bool(true)
int(5)
string(8) "tern-nul"
bool(true)
Other
 name=string(5) "other"
  [false,true,"other"]
 nul=string(2) "no"
  [false,true,"no"]
 5={Undefined array key 5}<__get:24>NULL
  {Undefined array key 5}<__get:25>[false,true,"else"]
 -3={Undefined array key -3}<__get:24>NULL
  {Undefined array key -3}<__get:25>[false,true,"else"]
 -x={Undefined array key "-x"}<__get:24>NULL
  {Undefined array key "-x"}<__get:25>[false,true,"else"]
 ={Undefined array key ""}<__get:24>NULL
  {Undefined array key ""}<__get:25>[false,true,"else"]
 obj={Undefined array key "obj"}<__get:24>NULL
  {Undefined array key "obj"}<__get:25>[false,true,"else"]
 7={Undefined array key 7}<__get:24>NULL
  {Undefined array key 7}<__get:25>[false,true,"else"]
 arr={Undefined array key "arr"}<__get:24>NULL
  {Undefined array key "arr"}<__get:25>[false,true,"else"]
 ref={Undefined array key "ref"}<__get:24>NULL
  {Undefined array key "ref"}<__get:25>[false,true,"else"]
 nope=string(2) "no"
  [false,true,"no"]
 d=string(2) "no"
  [false,true,"no"]
 e=string(2) "no"
  [false,true,"no"]
 name=string(5) "other"
  [false,true,"other"]
 nul=string(2) "no"
  [false,true,"no"]
 5={Undefined array key 5}<__get:24>NULL
  {Undefined array key 5}<__get:25>[false,true,"else"]
 -3={Undefined array key -3}<__get:24>NULL
  {Undefined array key -3}<__get:25>[false,true,"else"]
 -x={Undefined array key "-x"}<__get:24>NULL
  {Undefined array key "-x"}<__get:25>[false,true,"else"]
 ={Undefined array key ""}<__get:24>NULL
  {Undefined array key ""}<__get:25>[false,true,"else"]
 obj={Undefined array key "obj"}<__get:24>NULL
  {Undefined array key "obj"}<__get:25>[false,true,"else"]
 7={Undefined array key 7}<__get:24>NULL
  {Undefined array key 7}<__get:25>[false,true,"else"]
 arr={Undefined array key "arr"}<__get:24>NULL
  {Undefined array key "arr"}<__get:25>[false,true,"else"]
 ref={Undefined array key "ref"}<__get:24>NULL
  {Undefined array key "ref"}<__get:25>[false,true,"else"]
 nope=string(2) "no"
  [false,true,"no"]
 d=string(2) "no"
  [false,true,"no"]
 e=string(2) "no"
  [false,true,"no"]
 name=string(5) "other"
  [false,true,"other"]
 nul=string(2) "no"
  [false,true,"no"]
 5={Undefined array key 5}<__get:24>NULL
  {Undefined array key 5}<__get:25>[false,true,"else"]
 -3={Undefined array key -3}<__get:24>NULL
  {Undefined array key -3}<__get:25>[false,true,"else"]
 -x={Undefined array key "-x"}<__get:24>NULL
  {Undefined array key "-x"}<__get:25>[false,true,"else"]
 ={Undefined array key ""}<__get:24>NULL
  {Undefined array key ""}<__get:25>[false,true,"else"]
 obj={Undefined array key "obj"}<__get:24>NULL
  {Undefined array key "obj"}<__get:25>[false,true,"else"]
 7={Undefined array key 7}<__get:24>NULL
  {Undefined array key 7}<__get:25>[false,true,"else"]
 arr={Undefined array key "arr"}<__get:24>NULL
  {Undefined array key "arr"}<__get:25>[false,true,"else"]
 ref={Undefined array key "ref"}<__get:24>NULL
  {Undefined array key "ref"}<__get:25>[false,true,"else"]
 nope=string(2) "no"
  [false,true,"no"]
 d=string(2) "no"
  [false,true,"no"]
 e=string(2) "no"
  [false,true,"no"]
{Undefined array key "arr"}<__get:27>{Undefined array key "arr"}<__get:27>string(5) "other"
string(2) "no"
bool(false)
bool(false)
string(1) "x"
bool(false)
string(5) "other"
string(2) "no"
bool(true)
Deflt
 name=int(5)
  [false,true,5]
 nul=string(4) "dflt"
  [false,true,"dflt"]
 5=string(4) "five"
  [false,true,"five"]
 -3=string(2) "m3"
  [false,true,"m3"]
 -x=string(4) "dash"
  [false,true,"dash"]
 =string(5) "empty"
  [false,true,"empty"]
 obj=object(stdClass)#14 (0) {
}
  [false,true,{}]
 7=string(5) "seven"
  [false,true,"seven"]
 arr=array(1) {
  ["a"]=>
  int(1)
}
  [false,true,{"a":1}]
 ref=string(4) "refd"
  [false,true,"refd"]
 nope=string(4) "dflt"
  [false,true,"dflt"]
 d=string(4) "dflt"
  [false,true,"dflt"]
 e=string(4) "dflt"
  [false,true,"dflt"]
 name=int(5)
  [false,true,5]
 nul=string(4) "dflt"
  [false,true,"dflt"]
 5=string(4) "five"
  [false,true,"five"]
 -3=string(2) "m3"
  [false,true,"m3"]
 -x=string(4) "dash"
  [false,true,"dash"]
 =string(5) "empty"
  [false,true,"empty"]
 obj=object(stdClass)#14 (0) {
}
  [false,true,{}]
 7=string(5) "seven"
  [false,true,"seven"]
 arr=array(1) {
  ["a"]=>
  int(1)
}
  [false,true,{"a":1}]
 ref=string(4) "refd"
  [false,true,"refd"]
 nope=string(4) "dflt"
  [false,true,"dflt"]
 d=string(4) "dflt"
  [false,true,"dflt"]
 e=string(4) "dflt"
  [false,true,"dflt"]
 name=int(5)
  [false,true,5]
 nul=string(4) "dflt"
  [false,true,"dflt"]
 5=string(4) "five"
  [false,true,"five"]
 -3=string(2) "m3"
  [false,true,"m3"]
 -x=string(4) "dash"
  [false,true,"dash"]
 =string(5) "empty"
  [false,true,"empty"]
 obj=object(stdClass)#14 (0) {
}
  [false,true,{}]
 7=string(5) "seven"
  [false,true,"seven"]
 arr=array(1) {
  ["a"]=>
  int(1)
}
  [false,true,{"a":1}]
 ref=string(4) "refd"
  [false,true,"refd"]
 nope=string(4) "dflt"
  [false,true,"dflt"]
 d=string(4) "dflt"
  [false,true,"dflt"]
 e=string(4) "dflt"
  [false,true,"dflt"]
int(5)
string(4) "dflt"
bool(false)
bool(false)
int(1)
bool(true)
int(5)
string(4) "dflt"
bool(true)
Same
 name=int(5)
  [false,true,5]
 nul=string(3) "nul"
  [false,true,"nul"]
 5=string(4) "five"
  [false,true,"five"]
 -3=string(2) "m3"
  [false,true,"m3"]
 -x=string(4) "dash"
  [false,true,"dash"]
 =string(5) "empty"
  [false,true,"empty"]
 obj=object(stdClass)#16 (0) {
}
  [false,true,{}]
 7=string(5) "seven"
  [false,true,"seven"]
 arr=array(1) {
  ["a"]=>
  int(1)
}
  [false,true,{"a":1}]
 ref=string(4) "refd"
  [false,true,"refd"]
 nope=string(4) "nope"
  [false,true,"nope"]
 d=string(1) "d"
  [false,true,"d"]
 e=string(1) "e"
  [false,true,"e"]
 name=int(5)
  [false,true,5]
 nul=string(3) "nul"
  [false,true,"nul"]
 5=string(4) "five"
  [false,true,"five"]
 -3=string(2) "m3"
  [false,true,"m3"]
 -x=string(4) "dash"
  [false,true,"dash"]
 =string(5) "empty"
  [false,true,"empty"]
 obj=object(stdClass)#16 (0) {
}
  [false,true,{}]
 7=string(5) "seven"
  [false,true,"seven"]
 arr=array(1) {
  ["a"]=>
  int(1)
}
  [false,true,{"a":1}]
 ref=string(4) "refd"
  [false,true,"refd"]
 nope=string(4) "nope"
  [false,true,"nope"]
 d=string(1) "d"
  [false,true,"d"]
 e=string(1) "e"
  [false,true,"e"]
 name=int(5)
  [false,true,5]
 nul=string(3) "nul"
  [false,true,"nul"]
 5=string(4) "five"
  [false,true,"five"]
 -3=string(2) "m3"
  [false,true,"m3"]
 -x=string(4) "dash"
  [false,true,"dash"]
 =string(5) "empty"
  [false,true,"empty"]
 obj=object(stdClass)#16 (0) {
}
  [false,true,{}]
 7=string(5) "seven"
  [false,true,"seven"]
 arr=array(1) {
  ["a"]=>
  int(1)
}
  [false,true,{"a":1}]
 ref=string(4) "refd"
  [false,true,"refd"]
 nope=string(4) "nope"
  [false,true,"nope"]
 d=string(1) "d"
  [false,true,"d"]
 e=string(1) "e"
  [false,true,"e"]
int(5)
string(4) "nope"
bool(false)
bool(false)
int(1)
bool(true)
int(5)
string(3) "nul"
bool(true)
Typed
 name=int(5)
  [false,true,5]
 nul=NULL
  [false,true,"else"]
 5=TypeErrorTyped::__get(): Return value must be of type ?int, string returned
  TypeErrorTyped::__get(): Return value must be of type ?int, string returned
 -3=TypeErrorTyped::__get(): Return value must be of type ?int, string returned
  TypeErrorTyped::__get(): Return value must be of type ?int, string returned
 -x=TypeErrorTyped::__get(): Return value must be of type ?int, string returned
  TypeErrorTyped::__get(): Return value must be of type ?int, string returned
 =TypeErrorTyped::__get(): Return value must be of type ?int, string returned
  TypeErrorTyped::__get(): Return value must be of type ?int, string returned
 obj=TypeErrorTyped::__get(): Return value must be of type ?int, stdClass returned
  TypeErrorTyped::__get(): Return value must be of type ?int, stdClass returned
 7=TypeErrorTyped::__get(): Return value must be of type ?int, string returned
  TypeErrorTyped::__get(): Return value must be of type ?int, string returned
 arr=TypeErrorTyped::__get(): Return value must be of type ?int, array returned
  TypeErrorTyped::__get(): Return value must be of type ?int, array returned
 ref=TypeErrorTyped::__get(): Return value must be of type ?int, string returned
  TypeErrorTyped::__get(): Return value must be of type ?int, string returned
 nope=NULL
  [false,true,"else"]
 d=NULL
  [false,true,"else"]
 e=NULL
  [false,true,"else"]
 name=int(5)
  [false,true,5]
 nul=NULL
  [false,true,"else"]
 5=TypeErrorTyped::__get(): Return value must be of type ?int, string returned
  TypeErrorTyped::__get(): Return value must be of type ?int, string returned
 -3=TypeErrorTyped::__get(): Return value must be of type ?int, string returned
  TypeErrorTyped::__get(): Return value must be of type ?int, string returned
 -x=TypeErrorTyped::__get(): Return value must be of type ?int, string returned
  TypeErrorTyped::__get(): Return value must be of type ?int, string returned
 =TypeErrorTyped::__get(): Return value must be of type ?int, string returned
  TypeErrorTyped::__get(): Return value must be of type ?int, string returned
 obj=TypeErrorTyped::__get(): Return value must be of type ?int, stdClass returned
  TypeErrorTyped::__get(): Return value must be of type ?int, stdClass returned
 7=TypeErrorTyped::__get(): Return value must be of type ?int, string returned
  TypeErrorTyped::__get(): Return value must be of type ?int, string returned
 arr=TypeErrorTyped::__get(): Return value must be of type ?int, array returned
  TypeErrorTyped::__get(): Return value must be of type ?int, array returned
 ref=TypeErrorTyped::__get(): Return value must be of type ?int, string returned
  TypeErrorTyped::__get(): Return value must be of type ?int, string returned
 nope=NULL
  [false,true,"else"]
 d=NULL
  [false,true,"else"]
 e=NULL
  [false,true,"else"]
 name=int(5)
  [false,true,5]
 nul=NULL
  [false,true,"else"]
 5=TypeErrorTyped::__get(): Return value must be of type ?int, string returned
  TypeErrorTyped::__get(): Return value must be of type ?int, string returned
 -3=TypeErrorTyped::__get(): Return value must be of type ?int, string returned
  TypeErrorTyped::__get(): Return value must be of type ?int, string returned
 -x=TypeErrorTyped::__get(): Return value must be of type ?int, string returned
  TypeErrorTyped::__get(): Return value must be of type ?int, string returned
 =TypeErrorTyped::__get(): Return value must be of type ?int, string returned
  TypeErrorTyped::__get(): Return value must be of type ?int, string returned
 obj=TypeErrorTyped::__get(): Return value must be of type ?int, stdClass returned
  TypeErrorTyped::__get(): Return value must be of type ?int, stdClass returned
 7=TypeErrorTyped::__get(): Return value must be of type ?int, string returned
  TypeErrorTyped::__get(): Return value must be of type ?int, string returned
 arr=TypeErrorTyped::__get(): Return value must be of type ?int, array returned
  TypeErrorTyped::__get(): Return value must be of type ?int, array returned
 ref=TypeErrorTyped::__get(): Return value must be of type ?int, string returned
  TypeErrorTyped::__get(): Return value must be of type ?int, string returned
 nope=NULL
  [false,true,"else"]
 d=NULL
  [false,true,"else"]
 e=NULL
  [false,true,"else"]
TypeErrorTyped::__get(): Return value must be of type ?int, array returned
TypedS
 name=string(1) "5"
  [false,true,"5"]
 nul=TypeErrorTypedS::__get(): Return value must be of type string, null returned
  TypeErrorTypedS::__get(): Return value must be of type string, null returned
 5=string(4) "five"
  [false,true,"five"]
 -3=string(2) "m3"
  [false,true,"m3"]
 -x=string(4) "dash"
  [false,true,"dash"]
 =string(5) "empty"
  [false,true,"empty"]
 obj=TypeErrorTypedS::__get(): Return value must be of type string, stdClass returned
  TypeErrorTypedS::__get(): Return value must be of type string, stdClass returned
 7=string(5) "seven"
  [false,true,"seven"]
 arr=TypeErrorTypedS::__get(): Return value must be of type string, array returned
  TypeErrorTypedS::__get(): Return value must be of type string, array returned
 ref=string(4) "refd"
  [false,true,"refd"]
 nope={Undefined array key "nope"}<__get:24>TypeErrorTypedS::__get(): Return value must be of type string, null returned
  {Undefined array key "nope"}<__get:25>TypeErrorTypedS::__get(): Return value must be of type string, null returned
 d={Undefined array key "d"}<__get:24>TypeErrorTypedS::__get(): Return value must be of type string, null returned
  {Undefined array key "d"}<__get:25>TypeErrorTypedS::__get(): Return value must be of type string, null returned
 e={Undefined array key "e"}<__get:24>TypeErrorTypedS::__get(): Return value must be of type string, null returned
  {Undefined array key "e"}<__get:25>TypeErrorTypedS::__get(): Return value must be of type string, null returned
 name=string(1) "5"
  [false,true,"5"]
 nul=TypeErrorTypedS::__get(): Return value must be of type string, null returned
  TypeErrorTypedS::__get(): Return value must be of type string, null returned
 5=string(4) "five"
  [false,true,"five"]
 -3=string(2) "m3"
  [false,true,"m3"]
 -x=string(4) "dash"
  [false,true,"dash"]
 =string(5) "empty"
  [false,true,"empty"]
 obj=TypeErrorTypedS::__get(): Return value must be of type string, stdClass returned
  TypeErrorTypedS::__get(): Return value must be of type string, stdClass returned
 7=string(5) "seven"
  [false,true,"seven"]
 arr=TypeErrorTypedS::__get(): Return value must be of type string, array returned
  TypeErrorTypedS::__get(): Return value must be of type string, array returned
 ref=string(4) "refd"
  [false,true,"refd"]
 nope={Undefined array key "nope"}<__get:24>TypeErrorTypedS::__get(): Return value must be of type string, null returned
  {Undefined array key "nope"}<__get:25>TypeErrorTypedS::__get(): Return value must be of type string, null returned
 d={Undefined array key "d"}<__get:24>TypeErrorTypedS::__get(): Return value must be of type string, null returned
  {Undefined array key "d"}<__get:25>TypeErrorTypedS::__get(): Return value must be of type string, null returned
 e={Undefined array key "e"}<__get:24>TypeErrorTypedS::__get(): Return value must be of type string, null returned
  {Undefined array key "e"}<__get:25>TypeErrorTypedS::__get(): Return value must be of type string, null returned
 name=string(1) "5"
  [false,true,"5"]
 nul=TypeErrorTypedS::__get(): Return value must be of type string, null returned
  TypeErrorTypedS::__get(): Return value must be of type string, null returned
 5=string(4) "five"
  [false,true,"five"]
 -3=string(2) "m3"
  [false,true,"m3"]
 -x=string(4) "dash"
  [false,true,"dash"]
 =string(5) "empty"
  [false,true,"empty"]
 obj=TypeErrorTypedS::__get(): Return value must be of type string, stdClass returned
  TypeErrorTypedS::__get(): Return value must be of type string, stdClass returned
 7=string(5) "seven"
  [false,true,"seven"]
 arr=TypeErrorTypedS::__get(): Return value must be of type string, array returned
  TypeErrorTypedS::__get(): Return value must be of type string, array returned
 ref=string(4) "refd"
  [false,true,"refd"]
 nope={Undefined array key "nope"}<__get:24>TypeErrorTypedS::__get(): Return value must be of type string, null returned
  {Undefined array key "nope"}<__get:25>TypeErrorTypedS::__get(): Return value must be of type string, null returned
 d={Undefined array key "d"}<__get:24>TypeErrorTypedS::__get(): Return value must be of type string, null returned
  {Undefined array key "d"}<__get:25>TypeErrorTypedS::__get(): Return value must be of type string, null returned
 e={Undefined array key "e"}<__get:24>TypeErrorTypedS::__get(): Return value must be of type string, null returned
  {Undefined array key "e"}<__get:25>TypeErrorTypedS::__get(): Return value must be of type string, null returned
{Undefined array key "nope"}<__get:27>TypeErrorTypedS::__get(): Return value must be of type string, null returned
Priv
 name=string(4) "priv"
  [false,true,"priv"]
 nul=NULL
  [false,true,"else"]
 5=NULL
  [false,true,"else"]
 -3=NULL
  [false,true,"else"]
 -x=NULL
  [false,true,"else"]
 =NULL
  [false,true,"else"]
 obj=NULL
  [false,true,"else"]
 7=NULL
  [false,true,"else"]
 arr=NULL
  [false,true,"else"]
 ref=NULL
  [false,true,"else"]
 nope=NULL
  [false,true,"else"]
 d=NULL
  [false,true,"else"]
 e=NULL
  [false,true,"else"]
 name=string(4) "priv"
  [false,true,"priv"]
 nul=NULL
  [false,true,"else"]
 5=NULL
  [false,true,"else"]
 -3=NULL
  [false,true,"else"]
 -x=NULL
  [false,true,"else"]
 =NULL
  [false,true,"else"]
 obj=NULL
  [false,true,"else"]
 7=NULL
  [false,true,"else"]
 arr=NULL
  [false,true,"else"]
 ref=NULL
  [false,true,"else"]
 nope=NULL
  [false,true,"else"]
 d=NULL
  [false,true,"else"]
 e=NULL
  [false,true,"else"]
 name=string(4) "priv"
  [false,true,"priv"]
 nul=NULL
  [false,true,"else"]
 5=NULL
  [false,true,"else"]
 -3=NULL
  [false,true,"else"]
 -x=NULL
  [false,true,"else"]
 =NULL
  [false,true,"else"]
 obj=NULL
  [false,true,"else"]
 7=NULL
  [false,true,"else"]
 arr=NULL
  [false,true,"else"]
 ref=NULL
  [false,true,"else"]
 nope=NULL
  [false,true,"else"]
 d=NULL
  [false,true,"else"]
 e=NULL
  [false,true,"else"]
string(4) "priv"
NULL
bool(false)
bool(false)
string(1) "x"
bool(false)
string(4) "priv"
string(1) "n"
bool(true)
Sub
 name=string(4) "priv"
  [false,true,"priv"]
 nul=NULL
  [false,true,"else"]
 5=NULL
  [false,true,"else"]
 -3=NULL
  [false,true,"else"]
 -x=NULL
  [false,true,"else"]
 =NULL
  [false,true,"else"]
 obj=NULL
  [false,true,"else"]
 7=NULL
  [false,true,"else"]
 arr=NULL
  [false,true,"else"]
 ref=NULL
  [false,true,"else"]
 nope=NULL
  [false,true,"else"]
 d=array(1) {
  ["name"]=>
  string(3) "sub"
}
  [true,false,{"name":"sub"}]
 e=NULL
  [false,true,"else"]
 name=string(4) "priv"
  [false,true,"priv"]
 nul=NULL
  [false,true,"else"]
 5=NULL
  [false,true,"else"]
 -3=NULL
  [false,true,"else"]
 -x=NULL
  [false,true,"else"]
 =NULL
  [false,true,"else"]
 obj=NULL
  [false,true,"else"]
 7=NULL
  [false,true,"else"]
 arr=NULL
  [false,true,"else"]
 ref=NULL
  [false,true,"else"]
 nope=NULL
  [false,true,"else"]
 d=array(1) {
  ["name"]=>
  string(3) "sub"
}
  [true,false,{"name":"sub"}]
 e=NULL
  [false,true,"else"]
 name=string(4) "priv"
  [false,true,"priv"]
 nul=NULL
  [false,true,"else"]
 5=NULL
  [false,true,"else"]
 -3=NULL
  [false,true,"else"]
 -x=NULL
  [false,true,"else"]
 =NULL
  [false,true,"else"]
 obj=NULL
  [false,true,"else"]
 7=NULL
  [false,true,"else"]
 arr=NULL
  [false,true,"else"]
 ref=NULL
  [false,true,"else"]
 nope=NULL
  [false,true,"else"]
 d=array(1) {
  ["name"]=>
  string(3) "sub"
}
  [true,false,{"name":"sub"}]
 e=NULL
  [false,true,"else"]
string(4) "priv"
NULL
bool(false)
bool(false)
string(1) "x"
bool(false)
string(4) "priv"
string(1) "n"
bool(true)
NoArr
 name=NULL
  [false,true,"else"]
 nul=NULL
  [false,true,"else"]
 5=string(1) "g"
  [false,true,"g"]
 -3=string(1) "i"
  [false,true,"i"]
 -x=NULL
  [false,true,"else"]
 =NULL
  [false,true,"else"]
 obj=NULL
  [false,true,"else"]
 7=NULL
  [false,true,"else"]
 arr=NULL
  [false,true,"else"]
 ref=NULL
  [false,true,"else"]
 nope=NULL
  [false,true,"else"]
 d=NULL
  [false,true,"else"]
 e=NULL
  [false,true,"else"]
 name=NULL
  [false,true,"else"]
 nul=NULL
  [false,true,"else"]
 5=string(1) "g"
  [false,true,"g"]
 -3=string(1) "i"
  [false,true,"i"]
 -x=NULL
  [false,true,"else"]
 =NULL
  [false,true,"else"]
 obj=NULL
  [false,true,"else"]
 7=NULL
  [false,true,"else"]
 arr=NULL
  [false,true,"else"]
 ref=NULL
  [false,true,"else"]
 nope=NULL
  [false,true,"else"]
 d=NULL
  [false,true,"else"]
 e=NULL
  [false,true,"else"]
 name=NULL
  [false,true,"else"]
 nul=NULL
  [false,true,"else"]
 5=string(1) "g"
  [false,true,"g"]
 -3=string(1) "i"
  [false,true,"i"]
 -x=NULL
  [false,true,"else"]
 =NULL
  [false,true,"else"]
 obj=NULL
  [false,true,"else"]
 7=NULL
  [false,true,"else"]
 arr=NULL
  [false,true,"else"]
 ref=NULL
  [false,true,"else"]
 nope=NULL
  [false,true,"else"]
 d=NULL
  [false,true,"else"]
 e=NULL
  [false,true,"else"]
NULL
NULL
bool(false)
bool(false)
string(1) "x"
bool(false)
int(1)
string(1) "n"
bool(true)
Obj2
 name=string(2) "ao"
  [false,true,"ao"]
 nul=NULL
  [false,true,"else"]
 5=NULL
  [false,true,"else"]
 -3=NULL
  [false,true,"else"]
 -x=NULL
  [false,true,"else"]
 =NULL
  [false,true,"else"]
 obj=NULL
  [false,true,"else"]
 7=NULL
  [false,true,"else"]
 arr=NULL
  [false,true,"else"]
 ref=NULL
  [false,true,"else"]
 nope=NULL
  [false,true,"else"]
 d=NULL
  [false,true,"else"]
 e=NULL
  [false,true,"else"]
 name=string(2) "ao"
  [false,true,"ao"]
 nul=NULL
  [false,true,"else"]
 5=NULL
  [false,true,"else"]
 -3=NULL
  [false,true,"else"]
 -x=NULL
  [false,true,"else"]
 =NULL
  [false,true,"else"]
 obj=NULL
  [false,true,"else"]
 7=NULL
  [false,true,"else"]
 arr=NULL
  [false,true,"else"]
 ref=NULL
  [false,true,"else"]
 nope=NULL
  [false,true,"else"]
 d=NULL
  [false,true,"else"]
 e=NULL
  [false,true,"else"]
 name=string(2) "ao"
  [false,true,"ao"]
 nul=NULL
  [false,true,"else"]
 5=NULL
  [false,true,"else"]
 -3=NULL
  [false,true,"else"]
 -x=NULL
  [false,true,"else"]
 =NULL
  [false,true,"else"]
 obj=NULL
  [false,true,"else"]
 7=NULL
  [false,true,"else"]
 arr=NULL
  [false,true,"else"]
 ref=NULL
  [false,true,"else"]
 nope=NULL
  [false,true,"else"]
 d=NULL
  [false,true,"else"]
 e=NULL
  [false,true,"else"]
string(2) "ao"
NULL
bool(false)
bool(false)
string(1) "x"
bool(false)
string(2) "ao"
string(1) "n"
bool(true)
Uninit
 name=NULL
  [false,true,"else"]
 nul=NULL
  [false,true,"else"]
 5=NULL
  [false,true,"else"]
 -3=NULL
  [false,true,"else"]
 -x=NULL
  [false,true,"else"]
 =NULL
  [false,true,"else"]
 obj=NULL
  [false,true,"else"]
 7=NULL
  [false,true,"else"]
 arr=NULL
  [false,true,"else"]
 ref=NULL
  [false,true,"else"]
 nope=NULL
  [false,true,"else"]
 d=NULL
  [false,true,"else"]
 e=NULL
  [false,true,"else"]
 name=NULL
  [false,true,"else"]
 nul=NULL
  [false,true,"else"]
 5=NULL
  [false,true,"else"]
 -3=NULL
  [false,true,"else"]
 -x=NULL
  [false,true,"else"]
 =NULL
  [false,true,"else"]
 obj=NULL
  [false,true,"else"]
 7=NULL
  [false,true,"else"]
 arr=NULL
  [false,true,"else"]
 ref=NULL
  [false,true,"else"]
 nope=NULL
  [false,true,"else"]
 d=NULL
  [false,true,"else"]
 e=NULL
  [false,true,"else"]
 name=NULL
  [false,true,"else"]
 nul=NULL
  [false,true,"else"]
 5=NULL
  [false,true,"else"]
 -3=NULL
  [false,true,"else"]
 -x=NULL
  [false,true,"else"]
 =NULL
  [false,true,"else"]
 obj=NULL
  [false,true,"else"]
 7=NULL
  [false,true,"else"]
 arr=NULL
  [false,true,"else"]
 ref=NULL
  [false,true,"else"]
 nope=NULL
  [false,true,"else"]
 d=NULL
  [false,true,"else"]
 e=NULL
  [false,true,"else"]
NULL
NULL
bool(false)
bool(false)
string(1) "x"
bool(false)
int(1)
string(1) "n"
bool(true)
Uninit
 name=int(1)
  [false,true,1]
 nul=NULL
  [false,true,"else"]
 5=NULL
  [false,true,"else"]
 -3=NULL
  [false,true,"else"]
 -x=NULL
  [false,true,"else"]
 =NULL
  [false,true,"else"]
 obj=NULL
  [false,true,"else"]
 7=NULL
  [false,true,"else"]
 arr=NULL
  [false,true,"else"]
 ref=NULL
  [false,true,"else"]
 nope=NULL
  [false,true,"else"]
 d=NULL
  [false,true,"else"]
 e=NULL
  [false,true,"else"]
 name=int(1)
  [false,true,1]
 nul=NULL
  [false,true,"else"]
 5=NULL
  [false,true,"else"]
 -3=NULL
  [false,true,"else"]
 -x=NULL
  [false,true,"else"]
 =NULL
  [false,true,"else"]
 obj=NULL
  [false,true,"else"]
 7=NULL
  [false,true,"else"]
 arr=NULL
  [false,true,"else"]
 ref=NULL
  [false,true,"else"]
 nope=NULL
  [false,true,"else"]
 d=NULL
  [false,true,"else"]
 e=NULL
  [false,true,"else"]
 name=int(1)
  [false,true,1]
 nul=NULL
  [false,true,"else"]
 5=NULL
  [false,true,"else"]
 -3=NULL
  [false,true,"else"]
 -x=NULL
  [false,true,"else"]
 =NULL
  [false,true,"else"]
 obj=NULL
  [false,true,"else"]
 7=NULL
  [false,true,"else"]
 arr=NULL
  [false,true,"else"]
 ref=NULL
  [false,true,"else"]
 nope=NULL
  [false,true,"else"]
 d=NULL
  [false,true,"else"]
 e=NULL
  [false,true,"else"]
int(1)
NULL
bool(false)
bool(false)
string(1) "x"
bool(false)
int(1)
string(1) "n"
bool(true)
Unst
 name=NULL
  [false,true,"else"]
 nul=NULL
  [false,true,"else"]
 5=NULL
  [false,true,"else"]
 -3=NULL
  [false,true,"else"]
 -x=NULL
  [false,true,"else"]
 =NULL
  [false,true,"else"]
 obj=NULL
  [false,true,"else"]
 7=NULL
  [false,true,"else"]
 arr=NULL
  [false,true,"else"]
 ref=NULL
  [false,true,"else"]
 nope=NULL
  [false,true,"else"]
 d=NULL
  [false,true,"else"]
 e=NULL
  [false,true,"else"]
 name=NULL
  [false,true,"else"]
 nul=NULL
  [false,true,"else"]
 5=NULL
  [false,true,"else"]
 -3=NULL
  [false,true,"else"]
 -x=NULL
  [false,true,"else"]
 =NULL
  [false,true,"else"]
 obj=NULL
  [false,true,"else"]
 7=NULL
  [false,true,"else"]
 arr=NULL
  [false,true,"else"]
 ref=NULL
  [false,true,"else"]
 nope=NULL
  [false,true,"else"]
 d=NULL
  [false,true,"else"]
 e=NULL
  [false,true,"else"]
 name=NULL
  [false,true,"else"]
 nul=NULL
  [false,true,"else"]
 5=NULL
  [false,true,"else"]
 -3=NULL
  [false,true,"else"]
 -x=NULL
  [false,true,"else"]
 =NULL
  [false,true,"else"]
 obj=NULL
  [false,true,"else"]
 7=NULL
  [false,true,"else"]
 arr=NULL
  [false,true,"else"]
 ref=NULL
  [false,true,"else"]
 nope=NULL
  [false,true,"else"]
 d=NULL
  [false,true,"else"]
 e=NULL
  [false,true,"else"]
NULL
NULL
bool(false)
bool(false)
string(1) "x"
bool(false)
int(1)
string(1) "n"
bool(true)
