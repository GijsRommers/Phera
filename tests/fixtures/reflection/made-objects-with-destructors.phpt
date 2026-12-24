--TEST--
Objects with destructors that reflection makes
--FILE--
<?php
// Objects with destructors that reflection makes, when no other such object is alive.
#[Attribute(Attribute::TARGET_ALL | Attribute::IS_REPEATABLE)]
class Named { public function __construct(public string $name, public int $size = 5) {} public function __destruct() { echo "~{$this->name} "; } }
class Pair { public function __construct(public $first, public $second) {} public function __destruct() { echo "~{$this->first} "; } }
class Bare { public $field = 1; public function __destruct() { echo '~bare '; } }
class Holder { public function __construct(public $held) {} }
#[Named('one')] class Target { #[Named('a', 1)] #[Named('b', 2)] public $x; #[Named(size: 3, name: 'c')] public $y; #[Named('m')] function method() {} }

function replaced($attribute) { $object = $attribute->newInstance(); echo $object->name, ' '; $object = null; echo "after\n"; }
function dropped($attribute) { $attribute->newInstance(); echo "dropped\n"; }
function left($attribute) { $object = $attribute->newInstance(); return 'left'; }
function pair($class, $i) { $object = $class->newInstanceArgs([$i, 2]); echo $object->first, ' '; $object = null; echo "after\n"; }
function named($class, $i) { $object = $class->newInstanceArgs(['second' => 1, 'first' => "key$i"]); return $object->second; }
function bare($class) { $class->newInstanceArgs(); echo 'one '; $object = $class->newInstanceArgs([]); echo "two\n"; }
function held($class, $pair) { $object = $class->newInstanceArgs([$pair->newInstanceArgs(['inner', 0])]); $object = null; echo "after\n"; }
$attribute = (new ReflectionClass('Target'))->getAttributes()[0];
[$pair, $bare, $holder] = [new ReflectionClass('Pair'), new ReflectionClass('Bare'), new ReflectionClass('Holder')];
for ($i = 0; $i < 4; $i++) { replaced($attribute); dropped($attribute); echo left($attribute), "\n"; pair($pair, $i); echo named($pair, $i), "\n"; bare($bare); held($holder, $pair); }

function scan() { foreach ((new ReflectionClass(Target::class))->getProperties() as $property) foreach ($property->getAttributes(Named::class) as $attribute) { $object = $attribute->newInstance(); echo $object->name, $object->size, ' '; } return "end\n"; }
for ($i = 0; $i < 3; $i++) { echo scan(); (new ReflectionMethod('Target', 'method'))->getAttributes()[0]->newInstance(); echo "\n"; }

#[Attribute] class Thrower { public function __construct(public $name) {} public function __destruct() { throw new Exception("from {$this->name}"); } }
#[Thrower(5)] class Marked {}
$attribute = (new ReflectionClass('Marked'))->getAttributes()[0]; $thrower = new ReflectionClass('Thrower');
function caught($attribute) { try { $object = $attribute->newInstance(); $object = 1; return 'not caught'; } catch (Exception $e) { return $e->getMessage() . ' line ' . $e->getLine(); } }
function caughtArgs($class) { try { $class->newInstanceArgs(['args']); return 'not caught'; } catch (Exception $e) { return $e->getMessage() . ' ' . count($e->getTrace()); } }
for ($i = 0; $i < 3; $i++) echo caught($attribute), ', ', caughtArgs($thrower), "\n";

class Watched extends ReflectionClass { public function __destruct() { echo '~', $this->name, ' '; } }
function watch() { $class = new Watched('Target'); $class = null; echo 'after '; new Watched('Pair'); echo "end\n"; }
for ($i = 0; $i < 3; $i++) watch();
--EXPECT--
one ~one after
~one dropped
~one left
0 ~0 after
~key0 1
~bare one two
~bare ~inner after
one ~one after
~one dropped
~one left
1 ~1 after
~key1 1
~bare one two
~bare ~inner after
one ~one after
~one dropped
~one left
2 ~2 after
~key2 1
~bare one two
~bare ~inner after
one ~one after
~one dropped
~one left
3 ~3 after
~key3 1
~bare one two
~bare ~inner after
a1 ~a b2 ~b c3 ~c end
~m 
a1 ~a b2 ~b c3 ~c end
~m 
a1 ~a b2 ~b c3 ~c end
~m 
from 5 line 24, from args 2
from 5 line 24, from args 2
from 5 line 24, from args 2
~Target after ~Pair end
~Target after ~Pair end
~Target after ~Pair end
