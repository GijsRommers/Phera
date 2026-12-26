--TEST--
What a return hands over: types, references, results in use, destructors, constructors and deep calls
--FILE--
<?php
class Loud {
    public function __construct(public string $name) {}
    public function __destruct() { echo "[", $this->name, " gone]"; }
}
class Quiet { public int $n = 1; }

// Every kind of value through every kind of return type.
function untyped($v) { $a = 1; $b = "x" . $v[0]; return $v[1]; }
function mixed_($v): mixed { return $v[1]; }
function int_($v): int { return $v[1]; }
function bool_($v): bool { return $v[1]; }
function falseString($v): string|false { return $v[1]; }
function trueInt($v): int|true { return $v[1]; }
function nullable($v): ?array { return $v[1]; }
function iterable_($v): iterable { return $v[1]; }
function callable_($v): callable { return $v[1]; }
function object_($v): object { return $v[1]; }
function quiet($v): Quiet { return $v[1]; }
function quietOrFalse($v): Quiet|false { return $v[1]; }
function resource_($v) { $r = $v[1]; return $r; }

$values = [null, true, false, 7, 2.0, "text", "strlen", "te" . strrev("tx"), [], [1, 2],
    new Quiet, new ArrayObject([3]), fn() => 1, STDIN];
$functions = ['untyped', 'mixed_', 'int_', 'bool_', 'falseString', 'trueInt', 'nullable',
    'iterable_', 'callable_', 'object_', 'quiet', 'quietOrFalse', 'resource_'];
foreach ([1, 2] as $round) {
    foreach ($functions as $f) {
        echo $f, ":";
        foreach ($values as $i => $value) {
            try {
                $result = $f([$i, $value]);
                echo " ", $result === $value ? "same" : get_debug_type($result);
            } catch (TypeError $e) {
                echo " (", substr($e->getMessage(), strpos($e->getMessage(), "must")), " line ", $e->getLine(), ")";
            }
        }
        echo "\n";
    }
}

// Without a value.
function nothing() {}
function nothingVoid(): void { $x = [1]; }
function bareReturn($x) { if ($x) return; echo "no "; return; }
function missing(): ?int {}
function undefined_() { return $nope; }
foreach ([1, 2] as $round) {
    var_dump(nothing(), nothingVoid(), bareReturn($round === 1), @undefined_());
    try { var_dump(missing()); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
}

// References: by value out of a reference, a static, a global, and by reference.
function counter() { static $n = 0; $n++; return $n; }
function viaGlobal() { global $shared; $shared[] = count($shared); return $shared; }
function outOfReference(array &$list): array { $list[] = 1; return $list; }
function &inside(array &$list) { return $list[0]; }
$shared = []; $list = [10];
for ($i = 0; $i < 3; $i++) {
    $copy = viaGlobal(); $copy[] = "copy";
    $out = outOfReference($list); $out[0] = 99;
    $ref = &inside($list); $ref++;
    echo counter(), " ", count($copy), " ", count($shared), " ", json_encode($list), " ", json_encode($out), "\n";
}

// The register the result goes to still holds something.
function make(string $name): Loud { return new Loud($name); }
function pass(Loud $l): Loud { $other = $l; return $l; }
function text(int $n): string { return "n" . $n; }
for ($i = 0; $i < 3; $i++) {
    $kept = make("kept$i");
    $kept = pass($kept);
    $string = text($i);
    $string = text($i + 10);
    echo $kept->name, " ", $string, "\n";
}

// The order in which a return lets go.
class Holder {
    private array $all = [];
    public function __construct(public string $id) { $this->all[] = new Loud("in $id"); }
    public function first(): Loud { $a = new Loud("a"); $b = [new Loud("b")]; $c = new Loud("c"); return $c; }
    public function self(): static { $x = new Loud("local"); return $this; }
    public function count(): int { $x = new Loud("x"); $y = $x; $z = new Loud("z"); return count($this->all); }
    public static function of(string $id): static { $t = new Loud("temporary"); return new static($id); }
    public function __destruct() { echo "[holder ", $this->id, "]"; }
}
foreach ([1, 2] as $round) {
    $h = new Holder("h$round");
    echo $h->first()->name, "\n";
    $h->first(); echo "\n";
    echo $h->count(), "\n";
    echo $h->self()->self()->count(), "\n";
    Holder::of("unused"); echo "\n";
    (new Holder("chained"))->self()->count(); echo "\n";
    $f = function (int $n) use ($h) { $l = new Loud("closure $n"); return [$l, $n]; };
    [$l, $n] = $f($round); echo $l->name, $n, "\n";
    $f($round + 5); echo "\n";
}
unset($h, $f, $l); echo "\n";

// A constructor's `return`, and one that throws on the way out.
class Early { public $v = 0; public function __construct(bool $stop) { if ($stop) { return; } $this->v = 1; } }
function throwing(int $n): int { $l = new Loud("thrown $n"); if ($n === 1) { throw new Exception("at $n"); } return $n; }
foreach ([true, false] as $stop) {
    $e = new Early($stop); echo $e->v, "\n";
    try { echo throwing((int) $stop), "\n"; } catch (Exception $x) { echo $x->getMessage(), "\n"; }
    unset($x);
    echo "\n";
}
function fromFinally() { $a = new Loud("try"); try { return text(strlen(throwing(1))); } catch (Exception) { return "caught"; } finally { $b = new Loud("finally"); } }
function finallyWins() { try { return text(throwing(1)); } finally { return "finally"; } }
echo fromFinally(), "\n", finallyWins(), "\n";

// Many registers, most of them empty, and deep recursion.
function wide($a, $b = [1], $c = "c") {
    $d = $a + 1; $e = $b; $f = $c . $d; $g = [$d, $e, [$f, $a]]; $h = null; $i = $g; $j = 1.5 * $a;
    if ($a > 1) { $k = new Quiet; $l = [$k, $k]; return $l[1]->n + strlen($f) + count($g); }
    return $j;
}
function depth(int $n, array $seen): array { if ($n === 0) return $seen; $seen[] = $n; $own = "$n:" . count($seen); $r = depth($n - 1, $seen); $r[] = $own; return $r; }
for ($i = 0; $i < 4; $i++) echo wide($i), " ", count(depth(50 * $i, [])), "\n";
echo "end\n";
--EXPECT--
untyped: same same same same same same same same same same same same same same
mixed_: same same same same same same same same same same same same same same
int_: (must be of type int, null returned line 11) int int same int (must be of type int, string returned line 11) (must be of type int, string returned line 11) (must be of type int, string returned line 11) (must be of type int, array returned line 11) (must be of type int, array returned line 11) (must be of type int, Quiet returned line 11) (must be of type int, ArrayObject returned line 11) (must be of type int, Closure returned line 11) (must be of type int, resource returned line 11)
bool_: (must be of type bool, null returned line 12) same same bool bool bool bool bool (must be of type bool, array returned line 12) (must be of type bool, array returned line 12) (must be of type bool, Quiet returned line 12) (must be of type bool, ArrayObject returned line 12) (must be of type bool, Closure returned line 12) (must be of type bool, resource returned line 12)
falseString: (must be of type string|false, null returned line 13) string same string string same same same (must be of type string|false, array returned line 13) (must be of type string|false, array returned line 13) (must be of type string|false, Quiet returned line 13) (must be of type string|false, ArrayObject returned line 13) (must be of type string|false, Closure returned line 13) (must be of type string|false, resource returned line 13)
trueInt: (must be of type int|true, null returned line 14) same int same int (must be of type int|true, string returned line 14) (must be of type int|true, string returned line 14) (must be of type int|true, string returned line 14) (must be of type int|true, array returned line 14) (must be of type int|true, array returned line 14) (must be of type int|true, Quiet returned line 14) (must be of type int|true, ArrayObject returned line 14) (must be of type int|true, Closure returned line 14) (must be of type int|true, resource returned line 14)
nullable: same (must be of type ?array, true returned line 15) (must be of type ?array, false returned line 15) (must be of type ?array, int returned line 15) (must be of type ?array, float returned line 15) (must be of type ?array, string returned line 15) (must be of type ?array, string returned line 15) (must be of type ?array, string returned line 15) same same (must be of type ?array, Quiet returned line 15) (must be of type ?array, ArrayObject returned line 15) (must be of type ?array, Closure returned line 15) (must be of type ?array, resource returned line 15)
iterable_: (must be of type Traversable|array, null returned line 16) (must be of type Traversable|array, true returned line 16) (must be of type Traversable|array, false returned line 16) (must be of type Traversable|array, int returned line 16) (must be of type Traversable|array, float returned line 16) (must be of type Traversable|array, string returned line 16) (must be of type Traversable|array, string returned line 16) (must be of type Traversable|array, string returned line 16) same same (must be of type Traversable|array, Quiet returned line 16) same (must be of type Traversable|array, Closure returned line 16) (must be of type Traversable|array, resource returned line 16)
callable_: (must be of type callable, null returned line 17) (must be of type callable, true returned line 17) (must be of type callable, false returned line 17) (must be of type callable, int returned line 17) (must be of type callable, float returned line 17) same same same (must be of type callable, array returned line 17) (must be of type callable, array returned line 17) (must be of type callable, Quiet returned line 17) (must be of type callable, ArrayObject returned line 17) same (must be of type callable, resource returned line 17)
object_: (must be of type object, null returned line 18) (must be of type object, true returned line 18) (must be of type object, false returned line 18) (must be of type object, int returned line 18) (must be of type object, float returned line 18) (must be of type object, string returned line 18) (must be of type object, string returned line 18) (must be of type object, string returned line 18) (must be of type object, array returned line 18) (must be of type object, array returned line 18) same same same (must be of type object, resource returned line 18)
quiet: (must be of type Quiet, null returned line 19) (must be of type Quiet, true returned line 19) (must be of type Quiet, false returned line 19) (must be of type Quiet, int returned line 19) (must be of type Quiet, float returned line 19) (must be of type Quiet, string returned line 19) (must be of type Quiet, string returned line 19) (must be of type Quiet, string returned line 19) (must be of type Quiet, array returned line 19) (must be of type Quiet, array returned line 19) same (must be of type Quiet, ArrayObject returned line 19) (must be of type Quiet, Closure returned line 19) (must be of type Quiet, resource returned line 19)
quietOrFalse: (must be of type Quiet|false, null returned line 20) (must be of type Quiet|false, true returned line 20) same (must be of type Quiet|false, int returned line 20) (must be of type Quiet|false, float returned line 20) (must be of type Quiet|false, string returned line 20) (must be of type Quiet|false, string returned line 20) (must be of type Quiet|false, string returned line 20) (must be of type Quiet|false, array returned line 20) (must be of type Quiet|false, array returned line 20) same (must be of type Quiet|false, ArrayObject returned line 20) (must be of type Quiet|false, Closure returned line 20) (must be of type Quiet|false, resource returned line 20)
resource_: same same same same same same same same same same same same same same
untyped: same same same same same same same same same same same same same same
mixed_: same same same same same same same same same same same same same same
int_: (must be of type int, null returned line 11) int int same int (must be of type int, string returned line 11) (must be of type int, string returned line 11) (must be of type int, string returned line 11) (must be of type int, array returned line 11) (must be of type int, array returned line 11) (must be of type int, Quiet returned line 11) (must be of type int, ArrayObject returned line 11) (must be of type int, Closure returned line 11) (must be of type int, resource returned line 11)
bool_: (must be of type bool, null returned line 12) same same bool bool bool bool bool (must be of type bool, array returned line 12) (must be of type bool, array returned line 12) (must be of type bool, Quiet returned line 12) (must be of type bool, ArrayObject returned line 12) (must be of type bool, Closure returned line 12) (must be of type bool, resource returned line 12)
falseString: (must be of type string|false, null returned line 13) string same string string same same same (must be of type string|false, array returned line 13) (must be of type string|false, array returned line 13) (must be of type string|false, Quiet returned line 13) (must be of type string|false, ArrayObject returned line 13) (must be of type string|false, Closure returned line 13) (must be of type string|false, resource returned line 13)
trueInt: (must be of type int|true, null returned line 14) same int same int (must be of type int|true, string returned line 14) (must be of type int|true, string returned line 14) (must be of type int|true, string returned line 14) (must be of type int|true, array returned line 14) (must be of type int|true, array returned line 14) (must be of type int|true, Quiet returned line 14) (must be of type int|true, ArrayObject returned line 14) (must be of type int|true, Closure returned line 14) (must be of type int|true, resource returned line 14)
nullable: same (must be of type ?array, true returned line 15) (must be of type ?array, false returned line 15) (must be of type ?array, int returned line 15) (must be of type ?array, float returned line 15) (must be of type ?array, string returned line 15) (must be of type ?array, string returned line 15) (must be of type ?array, string returned line 15) same same (must be of type ?array, Quiet returned line 15) (must be of type ?array, ArrayObject returned line 15) (must be of type ?array, Closure returned line 15) (must be of type ?array, resource returned line 15)
iterable_: (must be of type Traversable|array, null returned line 16) (must be of type Traversable|array, true returned line 16) (must be of type Traversable|array, false returned line 16) (must be of type Traversable|array, int returned line 16) (must be of type Traversable|array, float returned line 16) (must be of type Traversable|array, string returned line 16) (must be of type Traversable|array, string returned line 16) (must be of type Traversable|array, string returned line 16) same same (must be of type Traversable|array, Quiet returned line 16) same (must be of type Traversable|array, Closure returned line 16) (must be of type Traversable|array, resource returned line 16)
callable_: (must be of type callable, null returned line 17) (must be of type callable, true returned line 17) (must be of type callable, false returned line 17) (must be of type callable, int returned line 17) (must be of type callable, float returned line 17) same same same (must be of type callable, array returned line 17) (must be of type callable, array returned line 17) (must be of type callable, Quiet returned line 17) (must be of type callable, ArrayObject returned line 17) same (must be of type callable, resource returned line 17)
object_: (must be of type object, null returned line 18) (must be of type object, true returned line 18) (must be of type object, false returned line 18) (must be of type object, int returned line 18) (must be of type object, float returned line 18) (must be of type object, string returned line 18) (must be of type object, string returned line 18) (must be of type object, string returned line 18) (must be of type object, array returned line 18) (must be of type object, array returned line 18) same same same (must be of type object, resource returned line 18)
quiet: (must be of type Quiet, null returned line 19) (must be of type Quiet, true returned line 19) (must be of type Quiet, false returned line 19) (must be of type Quiet, int returned line 19) (must be of type Quiet, float returned line 19) (must be of type Quiet, string returned line 19) (must be of type Quiet, string returned line 19) (must be of type Quiet, string returned line 19) (must be of type Quiet, array returned line 19) (must be of type Quiet, array returned line 19) same (must be of type Quiet, ArrayObject returned line 19) (must be of type Quiet, Closure returned line 19) (must be of type Quiet, resource returned line 19)
quietOrFalse: (must be of type Quiet|false, null returned line 20) (must be of type Quiet|false, true returned line 20) same (must be of type Quiet|false, int returned line 20) (must be of type Quiet|false, float returned line 20) (must be of type Quiet|false, string returned line 20) (must be of type Quiet|false, string returned line 20) (must be of type Quiet|false, string returned line 20) (must be of type Quiet|false, array returned line 20) (must be of type Quiet|false, array returned line 20) same (must be of type Quiet|false, ArrayObject returned line 20) (must be of type Quiet|false, Closure returned line 20) (must be of type Quiet|false, resource returned line 20)
resource_: same same same same same same same same same same same same same same
NULL
NULL
NULL
NULL
missing(): Return value must be of type ?int, none returned
no NULL
NULL
NULL
NULL
missing(): Return value must be of type ?int, none returned
1 2 1 [11,1] [99,1]
2 3 2 [100,1,1] [100,1,1]
3 4 3 [100,1,1,1] [100,1,1,1]
kept0 n10
[kept0 gone]kept1 n11
[kept1 gone]kept2 n12
[a gone][b gone][c gone]c
[a gone][b gone][c gone]
[x gone][z gone]1
[local gone][local gone][x gone][z gone]1
[holder unused][in unused gone][temporary gone]
[local gone][x gone][z gone][holder chained][in chained gone]
closure 11
[closure 6 gone]
[a gone][b gone][c gone]c
[a gone][b gone][c gone]
[x gone][z gone]1
[local gone][local gone][x gone][z gone]1
[holder unused][in unused gone][temporary gone]
[local gone][x gone][z gone][holder chained][in chained gone]
[holder h1][in h1 gone][closure 1 gone]closure 22
[closure 7 gone]
[holder h2][in h2 gone][closure 2 gone]
0
[thrown 1 gone]at 1

1
[thrown 0 gone]0

[thrown 1 gone][try gone][finally gone]caught
[thrown 1 gone]finally
0 0
1.5 100
6 200
6 300
end
[kept2 gone]