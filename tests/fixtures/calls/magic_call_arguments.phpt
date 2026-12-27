--TEST--
__call and __callStatic get every kind of argument, in order and once
--FILE--
<?php
class Noisy { function __construct(public string $name) {} function __destruct() { echo "~$this->name\n"; } }
class Target { public array $log = [];
  function __call($name, $arguments) { echo "__call $name ", show($arguments), ' ', func_num_args(), "\n"; return $arguments[0] ?? null; }
  function real(...$arguments) { echo "real ", show($arguments), "\n"; return $this; } }
class Front { static ?Target $target = null; const KEY = 'key'; public static $list = ['a' => 1, 'b' => [2, 3]]; public $own = 'own';
  static function __callStatic($name, $arguments) { echo static::class, "::$name ", show($arguments), "\n"; if ($name === 'trace') { return (new Exception)->getTraceAsString(); } return (self::$target ??= new Target)->$name(...$arguments); }
  function inside() { return [static::missing(self::KEY), self::other($this->own, 1), Other::away($this->own, 2)]; }
  function __call($name, $arguments) { echo "instance $name ", show($arguments), "\n"; return $name; } }
class Below extends Front {}
class Other { static function __callStatic($name, $arguments) { return "$name " . show($arguments); } }
class Typed { static function __callStatic(string $name, array $arguments): string { return $name . count($arguments); } }
function show(array $values) { return json_encode($values); }
function id($value) { echo "id\n"; return $value; }
set_error_handler(function ($level, $message) { echo "[$message]\n"; return true; });
$k = 'k'; $list = [1, 'x' => [5, 6]]; $two = [7, 8]; $object = new Target; $reference = &$k; $fc = 'Below'; $name = 'Dynamic'; $front = new Front;
for ($round = 0; $round < 3; $round++) {
  // literals, constants, elements, computed values
  Front::get('settings'); Front::get('settings', 3, null, true, 1.5, [1, 2], 'six', 'seven', 'eight'); Front::none();
  Below::mixed($k, 4, $list['x'], $list['x'][1], $round, Front::KEY, Below::class, Front::$list['b'][0], $front->own);
  Front::computed($k . 'x', $round + 1, -$round, !$round); Front::called(id(1), id('b')); Front::nested(Front::real('in'), $k);
  Front::closure((fn () => 5)(), [$k, $round], [$k => $round]);
  // unpacked
  Front::spread(...$two); Front::spread('first', ...$two); Front::spread(...$two, ...[9]); Front::spread(...[]);
  try { Front::spread(...['a' => 1, 'b' => 2]); } catch (Error $e) { echo $e->getMessage(), "\n"; }
  try { Front::named(1, two: 2); } catch (Error $e) { echo $e->getMessage(), "\n"; }
  // by name
  Below::$name('static name', $k); $fc::$name('class', 1); $fc::$name(...$two); $front::$name($k); $fc::real('found', $k);
  $object->absent('a', 2, $k); $object->$name('b', $round); $object->absent($k . 'y');
  print_r($front->inside()); echo Other::x(), Typed::y(1, $k), Typed::{'z'}(), "\n";
  // undefined, references
  Front::undefined($missing, 1); Front::undefined($list['none'], 2); Front::missing($front->nothing); Front::sent($reference);
  Front::changed($k, $k = 'new', $k); $k = 'k';
  // where it was called
  echo Front::trace('a', $round,
    'b'), "\n";
  // the arguments are freed when the call ends
  Other::noisy(new Noisy('one'), 1); $noisy = new Noisy('two'); Other::noisy($noisy, 'x'); $noisy = null; echo "freed\n";
}
abstract class Hidden { private static function secret($x) { return 'secret'; } static function __callStatic($name, $arguments) { return "hidden $name " . show($arguments); } }
$hidden = 'Hidden'; $secret = 'secret';
echo Hidden::secret(1), ' ', $hidden::$secret(2), "\n";
class NoMagic {} try { NoMagic::gone('x'); } catch (Error $e) { echo $e->getMessage(), "\n"; }
$none = 'NoMagic'; try { $none::$name('x'); } catch (Error $e) { echo $e->getMessage(), "\n"; }
trait Shared { static function __callStatic($name, $arguments) { return "shared $name"; } }
$shared = 'Shared'; echo Shared::a('x'), $shared::$name('y'), "\n";
try { $fc::__construct('x'); } catch (Error $e) { echo $e->getMessage(), "\n"; }
class Child extends Front { function go($c, $n) { return [Front::up('x'), $c::$n('y'), parent::up2('z')]; } } print_r((new Child)->go('Front', 'dyn'));
--EXPECTF--
Front::get ["settings"]
__call get ["settings"] 2
Front::get ["settings",3,null,true,1.5,[1,2],"six","seven","eight"]
__call get ["settings",3,null,true,1.5,[1,2],"six","seven","eight"] 2
Front::none []
__call none [] 2
Below::mixed ["k",4,[5,6],6,0,"key","Below",2,"own"]
__call mixed ["k",4,[5,6],6,0,"key","Below",2,"own"] 2
Front::computed ["kx",1,0,true]
__call computed ["kx",1,0,true] 2
id
id
Front::called [1,"b"]
__call called [1,"b"] 2
Front::real ["in"]
real ["in"]
Front::nested [{"log":[]},"k"]
__call nested [{"log":[]},"k"] 2
Front::closure [5,["k",0],{"k":0}]
__call closure [5,["k",0],{"k":0}] 2
Front::spread [7,8]
__call spread [7,8] 2
Front::spread ["first",7,8]
__call spread ["first",7,8] 2
Front::spread [7,8,9]
__call spread [7,8,9] 2
Front::spread []
__call spread [] 2
Front::spread {"a":1,"b":2}
__call spread {"a":1,"b":2} 2
Front::named {"0":1,"two":2}
__call named {"0":1,"two":2} 2
Below::Dynamic ["static name","k"]
__call Dynamic ["static name","k"] 2
Below::Dynamic ["class",1]
__call Dynamic ["class",1] 2
Below::Dynamic [7,8]
__call Dynamic [7,8] 2
Front::Dynamic ["k"]
__call Dynamic ["k"] 2
Below::real ["found","k"]
real ["found","k"]
__call absent ["a",2,"k"] 2
__call Dynamic ["b",0] 2
__call absent ["ky"] 2
instance missing ["key"]
instance other ["own",1]
Array
(
    [0] => missing
    [1] => other
    [2] => away ["own",2]
)
x []y2z0
[Undefined variable $missing]
Front::undefined [null,1]
__call undefined [null,1] 2
[Undefined array key "none"]
Front::undefined [null,2]
__call undefined [null,2] 2
[Undefined property: Front::$nothing]
Front::missing [null]
__call missing [null] 2
Front::sent ["k"]
__call sent ["k"] 2
Front::changed ["k","new","new"]
__call changed ["k","new","new"] 2
Front::trace ["a",0,"b"]
#0 %s(35): Front::__callStatic('trace', Array)
#1 {main}
~one
~two
freed
Front::get ["settings"]
__call get ["settings"] 2
Front::get ["settings",3,null,true,1.5,[1,2],"six","seven","eight"]
__call get ["settings",3,null,true,1.5,[1,2],"six","seven","eight"] 2
Front::none []
__call none [] 2
Below::mixed ["k",4,[5,6],6,1,"key","Below",2,"own"]
__call mixed ["k",4,[5,6],6,1,"key","Below",2,"own"] 2
Front::computed ["kx",2,-1,false]
__call computed ["kx",2,-1,false] 2
id
id
Front::called [1,"b"]
__call called [1,"b"] 2
Front::real ["in"]
real ["in"]
Front::nested [{"log":[]},"k"]
__call nested [{"log":[]},"k"] 2
Front::closure [5,["k",1],{"k":1}]
__call closure [5,["k",1],{"k":1}] 2
Front::spread [7,8]
__call spread [7,8] 2
Front::spread ["first",7,8]
__call spread ["first",7,8] 2
Front::spread [7,8,9]
__call spread [7,8,9] 2
Front::spread []
__call spread [] 2
Front::spread {"a":1,"b":2}
__call spread {"a":1,"b":2} 2
Front::named {"0":1,"two":2}
__call named {"0":1,"two":2} 2
Below::Dynamic ["static name","k"]
__call Dynamic ["static name","k"] 2
Below::Dynamic ["class",1]
__call Dynamic ["class",1] 2
Below::Dynamic [7,8]
__call Dynamic [7,8] 2
Front::Dynamic ["k"]
__call Dynamic ["k"] 2
Below::real ["found","k"]
real ["found","k"]
__call absent ["a",2,"k"] 2
__call Dynamic ["b",1] 2
__call absent ["ky"] 2
instance missing ["key"]
instance other ["own",1]
Array
(
    [0] => missing
    [1] => other
    [2] => away ["own",2]
)
x []y2z0
[Undefined variable $missing]
Front::undefined [null,1]
__call undefined [null,1] 2
[Undefined array key "none"]
Front::undefined [null,2]
__call undefined [null,2] 2
[Undefined property: Front::$nothing]
Front::missing [null]
__call missing [null] 2
Front::sent ["k"]
__call sent ["k"] 2
Front::changed ["k","new","new"]
__call changed ["k","new","new"] 2
Front::trace ["a",1,"b"]
#0 %s(35): Front::__callStatic('trace', Array)
#1 {main}
~one
~two
freed
Front::get ["settings"]
__call get ["settings"] 2
Front::get ["settings",3,null,true,1.5,[1,2],"six","seven","eight"]
__call get ["settings",3,null,true,1.5,[1,2],"six","seven","eight"] 2
Front::none []
__call none [] 2
Below::mixed ["k",4,[5,6],6,2,"key","Below",2,"own"]
__call mixed ["k",4,[5,6],6,2,"key","Below",2,"own"] 2
Front::computed ["kx",3,-2,false]
__call computed ["kx",3,-2,false] 2
id
id
Front::called [1,"b"]
__call called [1,"b"] 2
Front::real ["in"]
real ["in"]
Front::nested [{"log":[]},"k"]
__call nested [{"log":[]},"k"] 2
Front::closure [5,["k",2],{"k":2}]
__call closure [5,["k",2],{"k":2}] 2
Front::spread [7,8]
__call spread [7,8] 2
Front::spread ["first",7,8]
__call spread ["first",7,8] 2
Front::spread [7,8,9]
__call spread [7,8,9] 2
Front::spread []
__call spread [] 2
Front::spread {"a":1,"b":2}
__call spread {"a":1,"b":2} 2
Front::named {"0":1,"two":2}
__call named {"0":1,"two":2} 2
Below::Dynamic ["static name","k"]
__call Dynamic ["static name","k"] 2
Below::Dynamic ["class",1]
__call Dynamic ["class",1] 2
Below::Dynamic [7,8]
__call Dynamic [7,8] 2
Front::Dynamic ["k"]
__call Dynamic ["k"] 2
Below::real ["found","k"]
real ["found","k"]
__call absent ["a",2,"k"] 2
__call Dynamic ["b",2] 2
__call absent ["ky"] 2
instance missing ["key"]
instance other ["own",1]
Array
(
    [0] => missing
    [1] => other
    [2] => away ["own",2]
)
x []y2z0
[Undefined variable $missing]
Front::undefined [null,1]
__call undefined [null,1] 2
[Undefined array key "none"]
Front::undefined [null,2]
__call undefined [null,2] 2
[Undefined property: Front::$nothing]
Front::missing [null]
__call missing [null] 2
Front::sent ["k"]
__call sent ["k"] 2
Front::changed ["k","new","new"]
__call changed ["k","new","new"] 2
Front::trace ["a",2,"b"]
#0 %s(35): Front::__callStatic('trace', Array)
#1 {main}
~one
~two
freed
hidden secret [1] hidden secret [2]
Call to undefined method NoMagic::gone()
Call to undefined method NoMagic::Dynamic()
[Calling static trait method Shared::a is deprecated, it should only be called on a class using the trait]
shared a[Calling static trait method Shared::Dynamic is deprecated, it should only be called on a class using the trait]
shared Dynamic
Cannot call constructor
instance up ["x"]
instance dyn ["y"]
instance up2 ["z"]
Array
(
    [0] => up
    [1] => dyn
    [2] => up2
)
