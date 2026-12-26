--TEST--
A handler that throws for the value of a typed property ends the assignment without a TypeError
--FILE--
<?php
set_error_handler(function ($l, $m) { echo "<$m> "; if (str_contains($m, 'Undefined')) throw new Exception("E:$m"); return true; });
class O { public int $p = 3; public ?int $n = 1; public string $s = 'x'; public array $a = [1]; public int|string $u = 1; public O $o; public $free = 1;
  public readonly int $r; static int $t = 5; static array $ta = [1]; public private(set) int $v = 1; public self|array $x = []; function __construct() { $this->r = 1; } 
  function own() { $this->p = $z; } function ro() { $this->r = $z; } }
class H { public int $h { set { echo 'set '; $this->h = $value; } get => 1; } }
class M { private int $m = 1; function __set($k, $v) { echo "__set "; } }
class C { public int $p = 3; public function __construct(public int $q = 1) {} }
enum E { case A; }
$t = [
 'int' => function ($o) { $o->p = $v; },
 'used' => function ($o) { return $o->p = $v; },
 'nullable' => function ($o) { $o->n = $v; },
 'string' => function ($o) { $o->s = $v; },
 'array' => function ($o) { $o->a = $v; },
 'union' => function ($o) { $o->u = $v; },
 'class' => function ($o) { $o->o = $v; },
 'static' => function ($o) { O::$t = $v; },
 'static array' => function ($o) { O::$ta = $v; },
 'readonly' => function ($o) { $o->r = $v; },
 'readonly inside' => function ($o) { $o->ro(); },
 'private set' => function ($o) { $o->v = $v; },
 'inside' => function ($o) { $o->own(); },
 'dynamic name' => function ($o) { $n = 'p'; $o->$n = $v; },
 'array element' => function ($o) { $o->a[] = $v; },
 'nested' => function ($o) { $o->o = new O; $o->o->p = $v; },
 'add' => function ($o) { $o->p += $v; },
 'concat' => function ($o) { $o->p .= $v; },
 'add array' => function ($o) { $o->a += $v; },
 'divide' => function ($o) { $o->p /= $v; },
 'concat array' => function ($o) { $o->a .= $v; },
 'static add' => function ($o) { O::$t += $v; },
 'static concat array' => function ($o) { O::$ta .= $v; },
 'coalesce' => function ($o) { $o->n = null; $o->n ??= $v; },
 'coalesce o' => function ($o) { $o->o ??= $v; },
 'reference property' => function ($o) { $r = &$o->p; $o->p = $v; },
 'bind' => function ($o) { $o->p = &$v; },
 'list' => function ($o) { [$o->p] = [$v]; },
 'foreach' => function ($o) { foreach ([1] as $o->s) { $o->p = $v; } },
 'hook' => function ($o) { $h = new H; $h->h = $v; },
 'magic' => function ($o) { $h = new M; $h->m = $v; },
 'on null' => function ($o) { $z = null; $z->p = $v; },
 'on int' => function ($o) { $z = 1; $z->p = $v; },
 'dynamic on enum' => function ($o) { $z = E::A; $z->p = $v; },
 'free' => function ($o) { $o->free = $v; },
 'new property' => function ($o) { $o->fresh = $v; },
 'element read' => function ($o) { $q = []; $o->p = $q['k']; },
 'property read' => function ($o) { $o->p = $o->none; },
 'call argument' => function ($o) { new C($v); },
 'parameter' => function ($o, int $i = 1) { $i = $v; $o->p = $i; },
 'closure object' => function ($o) { $o->x = $v; },
 'nullsafe value' => function ($o) { $o->p = $v?->x; },
 'ternary' => function ($o) { $o->p = $o ? $v : 1; },
 'loop' => function ($o) { for ($i = 0; $i < 300; $i++) { if ($i < 299) $w = 1; else unset($w); $o->p = $w; } },
];
foreach ($t as $n => $f) { $o = new O; O::$t = 5; O::$ta = [1]; echo "$n: ";
  try { $f($o); echo 'no exception '; } catch (Throwable $e) { do echo get_class($e), ': ', $e->getMessage(), '; '; while ($e = $e->getPrevious()); }
  echo json_encode([$o, O::$t, O::$ta], JSON_PARTIAL_OUTPUT_ON_ERROR), "\n"; }
--EXPECT--
int: <Undefined variable $v> Exception: E:Undefined variable $v; [{"p":3,"n":1,"s":"x","a":[1],"u":1,"free":1,"r":1,"v":1,"x":[]},5,[1]]
used: <Undefined variable $v> Exception: E:Undefined variable $v; [{"p":3,"n":1,"s":"x","a":[1],"u":1,"free":1,"r":1,"v":1,"x":[]},5,[1]]
nullable: <Undefined variable $v> Exception: E:Undefined variable $v; [{"p":3,"n":null,"s":"x","a":[1],"u":1,"free":1,"r":1,"v":1,"x":[]},5,[1]]
string: <Undefined variable $v> Exception: E:Undefined variable $v; [{"p":3,"n":1,"s":"x","a":[1],"u":1,"free":1,"r":1,"v":1,"x":[]},5,[1]]
array: <Undefined variable $v> Exception: E:Undefined variable $v; [{"p":3,"n":1,"s":"x","a":[1],"u":1,"free":1,"r":1,"v":1,"x":[]},5,[1]]
union: <Undefined variable $v> Exception: E:Undefined variable $v; [{"p":3,"n":1,"s":"x","a":[1],"u":1,"free":1,"r":1,"v":1,"x":[]},5,[1]]
class: <Undefined variable $v> Exception: E:Undefined variable $v; [{"p":3,"n":1,"s":"x","a":[1],"u":1,"free":1,"r":1,"v":1,"x":[]},5,[1]]
static: <Undefined variable $v> Exception: E:Undefined variable $v; [{"p":3,"n":1,"s":"x","a":[1],"u":1,"free":1,"r":1,"v":1,"x":[]},5,[1]]
static array: <Undefined variable $v> Exception: E:Undefined variable $v; [{"p":3,"n":1,"s":"x","a":[1],"u":1,"free":1,"r":1,"v":1,"x":[]},5,[1]]
readonly: <Undefined variable $v> Error: Cannot modify readonly property O::$r; Exception: E:Undefined variable $v; [{"p":3,"n":1,"s":"x","a":[1],"u":1,"free":1,"r":1,"v":1,"x":[]},5,[1]]
readonly inside: <Undefined variable $z> Error: Cannot modify readonly property O::$r; Exception: E:Undefined variable $z; [{"p":3,"n":1,"s":"x","a":[1],"u":1,"free":1,"r":1,"v":1,"x":[]},5,[1]]
private set: <Undefined variable $v> Error: Cannot modify private(set) property O::$v from global scope; Exception: E:Undefined variable $v; [{"p":3,"n":1,"s":"x","a":[1],"u":1,"free":1,"r":1,"v":1,"x":[]},5,[1]]
inside: <Undefined variable $z> Exception: E:Undefined variable $z; [{"p":3,"n":1,"s":"x","a":[1],"u":1,"free":1,"r":1,"v":1,"x":[]},5,[1]]
dynamic name: <Undefined variable $v> Exception: E:Undefined variable $v; [{"p":3,"n":1,"s":"x","a":[1],"u":1,"free":1,"r":1,"v":1,"x":[]},5,[1]]
array element: <Undefined variable $v> Exception: E:Undefined variable $v; [{"p":3,"n":1,"s":"x","a":[1,null],"u":1,"free":1,"r":1,"v":1,"x":[]},5,[1]]
nested: <Undefined variable $v> Exception: E:Undefined variable $v; [{"p":3,"n":1,"s":"x","a":[1],"u":1,"o":{"p":3,"n":1,"s":"x","a":[1],"u":1,"free":1,"r":1,"v":1,"x":[]},"free":1,"r":1,"v":1,"x":[]},5,[1]]
add: <Undefined variable $v> Exception: E:Undefined variable $v; [{"p":3,"n":1,"s":"x","a":[1],"u":1,"free":1,"r":1,"v":1,"x":[]},5,[1]]
concat: <Undefined variable $v> Exception: E:Undefined variable $v; [{"p":3,"n":1,"s":"x","a":[1],"u":1,"free":1,"r":1,"v":1,"x":[]},5,[1]]
add array: <Undefined variable $v> Exception: E:Undefined variable $v; [{"p":3,"n":1,"s":"x","a":[1],"u":1,"free":1,"r":1,"v":1,"x":[]},5,[1]]
divide: <Undefined variable $v> DivisionByZeroError: Division by zero; Exception: E:Undefined variable $v; [{"p":0,"n":1,"s":"x","a":[1],"u":1,"free":1,"r":1,"v":1,"x":[]},5,[1]]
concat array: <Undefined variable $v> Exception: E:Undefined variable $v; [{"p":3,"n":1,"s":"x","a":[1],"u":1,"free":1,"r":1,"v":1,"x":[]},5,[1]]
static add: <Undefined variable $v> Exception: E:Undefined variable $v; [{"p":3,"n":1,"s":"x","a":[1],"u":1,"free":1,"r":1,"v":1,"x":[]},5,[1]]
static concat array: <Undefined variable $v> Exception: E:Undefined variable $v; [{"p":3,"n":1,"s":"x","a":[1],"u":1,"free":1,"r":1,"v":1,"x":[]},5,[1]]
coalesce: <Undefined variable $v> Exception: E:Undefined variable $v; [{"p":3,"n":null,"s":"x","a":[1],"u":1,"free":1,"r":1,"v":1,"x":[]},5,[1]]
coalesce o: <Undefined variable $v> Exception: E:Undefined variable $v; [{"p":3,"n":1,"s":"x","a":[1],"u":1,"free":1,"r":1,"v":1,"x":[]},5,[1]]
reference property: <Undefined variable $v> Exception: E:Undefined variable $v; [{"p":3,"n":1,"s":"x","a":[1],"u":1,"free":1,"r":1,"v":1,"x":[]},5,[1]]
bind: TypeError: Cannot assign null to property O::$p of type int; [{"p":3,"n":1,"s":"x","a":[1],"u":1,"free":1,"r":1,"v":1,"x":[]},5,[1]]
list: <Undefined variable $v> Exception: E:Undefined variable $v; [{"p":3,"n":1,"s":"x","a":[1],"u":1,"free":1,"r":1,"v":1,"x":[]},5,[1]]
foreach: <Undefined variable $v> Exception: E:Undefined variable $v; [{"p":3,"n":1,"s":"1","a":[1],"u":1,"free":1,"r":1,"v":1,"x":[]},5,[1]]
hook: <Undefined variable $v> Exception: E:Undefined variable $v; [{"p":3,"n":1,"s":"x","a":[1],"u":1,"free":1,"r":1,"v":1,"x":[]},5,[1]]
magic: <Undefined variable $v> Exception: E:Undefined variable $v; [{"p":3,"n":1,"s":"x","a":[1],"u":1,"free":1,"r":1,"v":1,"x":[]},5,[1]]
on null: <Undefined variable $v> Error: Attempt to assign property "p" on null; Exception: E:Undefined variable $v; [{"p":3,"n":1,"s":"x","a":[1],"u":1,"free":1,"r":1,"v":1,"x":[]},5,[1]]
on int: <Undefined variable $v> Error: Attempt to assign property "p" on int; Exception: E:Undefined variable $v; [{"p":3,"n":1,"s":"x","a":[1],"u":1,"free":1,"r":1,"v":1,"x":[]},5,[1]]
dynamic on enum: <Undefined variable $v> Error: Cannot create dynamic property E::$p; Exception: E:Undefined variable $v; [{"p":3,"n":1,"s":"x","a":[1],"u":1,"free":1,"r":1,"v":1,"x":[]},5,[1]]
free: <Undefined variable $v> Exception: E:Undefined variable $v; [{"p":3,"n":1,"s":"x","a":[1],"u":1,"free":null,"r":1,"v":1,"x":[]},5,[1]]
new property: <Undefined variable $v> Exception: E:Undefined variable $v; [{"p":3,"n":1,"s":"x","a":[1],"u":1,"free":1,"r":1,"v":1,"x":[],"fresh":null},5,[1]]
element read: <Undefined array key "k"> Exception: E:Undefined array key "k"; [{"p":3,"n":1,"s":"x","a":[1],"u":1,"free":1,"r":1,"v":1,"x":[]},5,[1]]
property read: <Undefined property: O::$none> Exception: E:Undefined property: O::$none; [{"p":3,"n":1,"s":"x","a":[1],"u":1,"free":1,"r":1,"v":1,"x":[]},5,[1]]
call argument: <Undefined variable $v> Exception: E:Undefined variable $v; [{"p":3,"n":1,"s":"x","a":[1],"u":1,"free":1,"r":1,"v":1,"x":[]},5,[1]]
parameter: <Undefined variable $v> Exception: E:Undefined variable $v; [{"p":3,"n":1,"s":"x","a":[1],"u":1,"free":1,"r":1,"v":1,"x":[]},5,[1]]
closure object: <Undefined variable $v> Exception: E:Undefined variable $v; [{"p":3,"n":1,"s":"x","a":[1],"u":1,"free":1,"r":1,"v":1,"x":[]},5,[1]]
nullsafe value: <Undefined variable $v> Exception: E:Undefined variable $v; [{"p":3,"n":1,"s":"x","a":[1],"u":1,"free":1,"r":1,"v":1,"x":[]},5,[1]]
ternary: <Undefined variable $v> Exception: E:Undefined variable $v; [{"p":3,"n":1,"s":"x","a":[1],"u":1,"free":1,"r":1,"v":1,"x":[]},5,[1]]
loop: <Undefined variable $w> Exception: E:Undefined variable $w; [{"p":1,"n":1,"s":"x","a":[1],"u":1,"free":1,"r":1,"v":1,"x":[]},5,[1]]
