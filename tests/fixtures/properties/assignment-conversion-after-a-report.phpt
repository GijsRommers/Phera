--TEST--
A declared type converts the result of a compound assignment that reported something itself
--FILE--
<?php
class C
{
    public int $p = 9;
    public ?int $q = 9;
    public float $f = 9;
    public static int $s = 9;
    public static array $list = [];
    public $held;
}
$throws = 0;
set_error_handler(function ($level, $message) use (&$throws) {
    global $o;
    echo '  ', $message, ' [p=', $o->p, ' s=', C::$s, "]\n";
    if ($throws && --$throws === 0) throw new Exception($message);
    return true;
});
$o = new C;
$o->held = new C;
$local = &$o->p;
$list = [1 => &$o->p, 'in' => [&$o->q]];
C::$list = [&$o->q];
$ways = [
    'variable' => function () use (&$local) { return $local /= "5x"; },
    'variable, unused' => function () use (&$local) { $local /= "5x"; return 'none'; },
    'static' => function () { return C::$s /= "5x"; },
    'property' => function () use ($o) { return $o->p /= "5x"; },
    'property of a property' => function () use ($o) { return $o->held->p /= "5x"; },
    'element' => function () use (&$list) { return $list[1] /= "5x"; },
    'element below' => function () use (&$list) { return $list['in'][0] /= "5x"; },
    'static element' => function () { return C::$list[0] /= "5x"; },
    'dynamic name' => function () use ($o) { $n = 'p'; return $o->$n /= "5x"; },
    'power' => function () use (&$local) { return $local **= "-1x"; },
    'plus' => function () use (&$local) { return $local += "1.5x"; },
    'float' => function () use ($o) { return $o->f += "1.5x"; },
    'inside' => function () use (&$local) { return [$local /= "5x", $local /= "2x"]; },
    'from a missing one' => function () use (&$local) { return $local += $missing + 1.5; },
    'missing key' => function () use (&$local) { $a = []; return $local += $a['k'] . '1.5'; },
];
foreach ([0, 2, 4] as $at) {
    echo "=== throws at $at\n";
    foreach ($ways as $name => $way) {
        $o->p = $o->q = $o->f = $o->held->p = C::$s = 9;
        $throws = $at;
        echo $name, "\n";
        try {
            $result = $way();
            echo '  result ', json_encode($result);
        } catch (Throwable $e) {
            do echo '  ', get_class($e), ': ', $e->getMessage(); while ($e = $e->getPrevious());
        }
        $throws = 0;
        echo ' then ', json_encode([$o->p, $o->q, $o->f, $o->held->p, C::$s]), "\n";
    }
}

// The rest of what the instruction stores waits for the second report too.
function branch() { $x = 5; $r = &$GLOBALS['o']->p; $r = 9; if ($r /= "2x") echo "  yes $r\n"; while (($r -= "1.5x") > 0) echo "  $r\n"; return $r; }
var_dump(branch());
--EXPECT--
=== throws at 0
variable
  A non-numeric value encountered [p=9 s=9]
  Implicit conversion from float 1.8 to int loses precision [p=9 s=9]
  result 1 then [1,9,9,9,9]
variable, unused
  A non-numeric value encountered [p=9 s=9]
  Implicit conversion from float 1.8 to int loses precision [p=9 s=9]
  result "none" then [1,9,9,9,9]
static
  A non-numeric value encountered [p=9 s=9]
  Implicit conversion from float 1.8 to int loses precision [p=9 s=9]
  result 1 then [9,9,9,9,1]
property
  A non-numeric value encountered [p=9 s=9]
  Implicit conversion from float 1.8 to int loses precision [p=9 s=9]
  result 1 then [1,9,9,9,9]
property of a property
  A non-numeric value encountered [p=9 s=9]
  Implicit conversion from float 1.8 to int loses precision [p=9 s=9]
  result 1 then [9,9,9,1,9]
element
  A non-numeric value encountered [p=9 s=9]
  Implicit conversion from float 1.8 to int loses precision [p=9 s=9]
  result 1 then [1,9,9,9,9]
element below
  A non-numeric value encountered [p=9 s=9]
  Implicit conversion from float 1.8 to int loses precision [p=9 s=9]
  result 1 then [9,1,9,9,9]
static element
  A non-numeric value encountered [p=9 s=9]
  Implicit conversion from float 1.8 to int loses precision [p=9 s=9]
  result 1 then [9,1,9,9,9]
dynamic name
  A non-numeric value encountered [p=9 s=9]
  Implicit conversion from float 1.8 to int loses precision [p=9 s=9]
  result 1 then [1,9,9,9,9]
power
  A non-numeric value encountered [p=9 s=9]
  Implicit conversion from float 0.1111111111111111 to int loses precision [p=9 s=9]
  result 0 then [0,9,9,9,9]
plus
  A non-numeric value encountered [p=9 s=9]
  Implicit conversion from float 10.5 to int loses precision [p=9 s=9]
  result 10 then [10,9,9,9,9]
float
  A non-numeric value encountered [p=9 s=9]
  result 10.5 then [9,9,10.5,9,9]
inside
  A non-numeric value encountered [p=9 s=9]
  Implicit conversion from float 1.8 to int loses precision [p=9 s=9]
  A non-numeric value encountered [p=1 s=9]
  Implicit conversion from float 0.5 to int loses precision [p=1 s=9]
  result [1,0] then [0,9,9,9,9]
from a missing one
  Undefined variable $missing [p=9 s=9]
  Implicit conversion from float 10.5 to int loses precision [p=9 s=9]
  result 10 then [10,9,9,9,9]
missing key
  Undefined array key "k" [p=9 s=9]
  Implicit conversion from float 10.5 to int loses precision [p=9 s=9]
  result 10 then [10,9,9,9,9]
=== throws at 2
variable
  A non-numeric value encountered [p=9 s=9]
  Implicit conversion from float 1.8 to int loses precision [p=9 s=9]
  TypeError: Cannot assign float to reference held by property C::$p of type int  Exception: Implicit conversion from float 1.8 to int loses precision then [9,9,9,9,9]
variable, unused
  A non-numeric value encountered [p=9 s=9]
  Implicit conversion from float 1.8 to int loses precision [p=9 s=9]
  TypeError: Cannot assign float to reference held by property C::$p of type int  Exception: Implicit conversion from float 1.8 to int loses precision then [9,9,9,9,9]
static
  A non-numeric value encountered [p=9 s=9]
  Implicit conversion from float 1.8 to int loses precision [p=9 s=9]
  Exception: Implicit conversion from float 1.8 to int loses precision then [9,9,9,9,9]
property
  A non-numeric value encountered [p=9 s=9]
  Implicit conversion from float 1.8 to int loses precision [p=9 s=9]
  TypeError: Cannot assign float to reference held by property C::$p of type int  Exception: Implicit conversion from float 1.8 to int loses precision then [9,9,9,9,9]
property of a property
  A non-numeric value encountered [p=9 s=9]
  Implicit conversion from float 1.8 to int loses precision [p=9 s=9]
  Exception: Implicit conversion from float 1.8 to int loses precision then [9,9,9,9,9]
element
  A non-numeric value encountered [p=9 s=9]
  Implicit conversion from float 1.8 to int loses precision [p=9 s=9]
  TypeError: Cannot assign float to reference held by property C::$p of type int  Exception: Implicit conversion from float 1.8 to int loses precision then [9,9,9,9,9]
element below
  A non-numeric value encountered [p=9 s=9]
  Implicit conversion from float 1.8 to int loses precision [p=9 s=9]
  TypeError: Cannot assign float to reference held by property C::$q of type ?int  Exception: Implicit conversion from float 1.8 to int loses precision then [9,9,9,9,9]
static element
  A non-numeric value encountered [p=9 s=9]
  Implicit conversion from float 1.8 to int loses precision [p=9 s=9]
  TypeError: Cannot assign float to reference held by property C::$q of type ?int  Exception: Implicit conversion from float 1.8 to int loses precision then [9,9,9,9,9]
dynamic name
  A non-numeric value encountered [p=9 s=9]
  Implicit conversion from float 1.8 to int loses precision [p=9 s=9]
  TypeError: Cannot assign float to reference held by property C::$p of type int  Exception: Implicit conversion from float 1.8 to int loses precision then [9,9,9,9,9]
power
  A non-numeric value encountered [p=9 s=9]
  Implicit conversion from float 0.1111111111111111 to int loses precision [p=9 s=9]
  TypeError: Cannot assign float to reference held by property C::$p of type int  Exception: Implicit conversion from float 0.1111111111111111 to int loses precision then [9,9,9,9,9]
plus
  A non-numeric value encountered [p=9 s=9]
  Implicit conversion from float 10.5 to int loses precision [p=9 s=9]
  TypeError: Cannot assign float to reference held by property C::$p of type int  Exception: Implicit conversion from float 10.5 to int loses precision then [9,9,9,9,9]
float
  A non-numeric value encountered [p=9 s=9]
  result 10.5 then [9,9,10.5,9,9]
inside
  A non-numeric value encountered [p=9 s=9]
  Implicit conversion from float 1.8 to int loses precision [p=9 s=9]
  TypeError: Cannot assign float to reference held by property C::$p of type int  Exception: Implicit conversion from float 1.8 to int loses precision then [9,9,9,9,9]
from a missing one
  Undefined variable $missing [p=9 s=9]
  Implicit conversion from float 10.5 to int loses precision [p=9 s=9]
  TypeError: Cannot assign float to reference held by property C::$p of type int  Exception: Implicit conversion from float 10.5 to int loses precision then [9,9,9,9,9]
missing key
  Undefined array key "k" [p=9 s=9]
  Implicit conversion from float 10.5 to int loses precision [p=9 s=9]
  TypeError: Cannot assign float to reference held by property C::$p of type int  Exception: Implicit conversion from float 10.5 to int loses precision then [9,9,9,9,9]
=== throws at 4
variable
  A non-numeric value encountered [p=9 s=9]
  Implicit conversion from float 1.8 to int loses precision [p=9 s=9]
  result 1 then [1,9,9,9,9]
variable, unused
  A non-numeric value encountered [p=9 s=9]
  Implicit conversion from float 1.8 to int loses precision [p=9 s=9]
  result "none" then [1,9,9,9,9]
static
  A non-numeric value encountered [p=9 s=9]
  Implicit conversion from float 1.8 to int loses precision [p=9 s=9]
  result 1 then [9,9,9,9,1]
property
  A non-numeric value encountered [p=9 s=9]
  Implicit conversion from float 1.8 to int loses precision [p=9 s=9]
  result 1 then [1,9,9,9,9]
property of a property
  A non-numeric value encountered [p=9 s=9]
  Implicit conversion from float 1.8 to int loses precision [p=9 s=9]
  result 1 then [9,9,9,1,9]
element
  A non-numeric value encountered [p=9 s=9]
  Implicit conversion from float 1.8 to int loses precision [p=9 s=9]
  result 1 then [1,9,9,9,9]
element below
  A non-numeric value encountered [p=9 s=9]
  Implicit conversion from float 1.8 to int loses precision [p=9 s=9]
  result 1 then [9,1,9,9,9]
static element
  A non-numeric value encountered [p=9 s=9]
  Implicit conversion from float 1.8 to int loses precision [p=9 s=9]
  result 1 then [9,1,9,9,9]
dynamic name
  A non-numeric value encountered [p=9 s=9]
  Implicit conversion from float 1.8 to int loses precision [p=9 s=9]
  result 1 then [1,9,9,9,9]
power
  A non-numeric value encountered [p=9 s=9]
  Implicit conversion from float 0.1111111111111111 to int loses precision [p=9 s=9]
  result 0 then [0,9,9,9,9]
plus
  A non-numeric value encountered [p=9 s=9]
  Implicit conversion from float 10.5 to int loses precision [p=9 s=9]
  result 10 then [10,9,9,9,9]
float
  A non-numeric value encountered [p=9 s=9]
  result 10.5 then [9,9,10.5,9,9]
inside
  A non-numeric value encountered [p=9 s=9]
  Implicit conversion from float 1.8 to int loses precision [p=9 s=9]
  A non-numeric value encountered [p=1 s=9]
  Implicit conversion from float 0.5 to int loses precision [p=1 s=9]
  TypeError: Cannot assign float to reference held by property C::$p of type int  Exception: Implicit conversion from float 0.5 to int loses precision then [1,9,9,9,9]
from a missing one
  Undefined variable $missing [p=9 s=9]
  Implicit conversion from float 10.5 to int loses precision [p=9 s=9]
  result 10 then [10,9,9,9,9]
missing key
  Undefined array key "k" [p=9 s=9]
  Implicit conversion from float 10.5 to int loses precision [p=9 s=9]
  result 10 then [10,9,9,9,9]
  A non-numeric value encountered [p=9 s=9]
  Implicit conversion from float 4.5 to int loses precision [p=9 s=9]
  yes 4
  A non-numeric value encountered [p=4 s=9]
  Implicit conversion from float 2.5 to int loses precision [p=4 s=9]
  2
  A non-numeric value encountered [p=2 s=9]
  Implicit conversion from float 0.5 to int loses precision [p=2 s=9]
int(0)
