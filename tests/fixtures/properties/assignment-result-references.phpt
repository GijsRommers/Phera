--TEST--
Results of assignments and updates through references with a declared type, in lists and with hooks
--FILE--
<?php
set_error_handler(function($n,$m){echo "[$m]";return true;});
class C {
    public int $p = 1;
    public ?string $s = "1";
    public static int $q = 1;
    public static ?string $qs = "5";
    public float $f = 1.0;
    public int|string $u = 1;
    public $o;
    public bool $b = false;
    public int|float $n = 1;
    public int|bool $ib = 1;
    public $dyn;
    public array $arr = [1];
}
echo "== globals\n";
unset($r, $s, $f, $x, $y, $z, $v, $g);
C::$q = 1;
C::$qs = "5";
$c = new C;
$g = &$c->p;
function gg(){global $g; return [$g += 1.5,$g = 2.5,++$g,$GLOBALS["g"] += 1.5,$GLOBALS["g"] = 7.5];}
var_dump(gg());
function st(C $c){static $k; $k = 1; $k = &$c->s; return [$k = 5,$k += 1,++$k];}
var_dump(st($c));
function br(&$z){return [$z = 1.5,$z += 1.5];}
var_dump(br($c->p),br(C::$q));
$n = "g";
var_dump($$n = 8.5,$$n += 1.5);
echo "== ref-local\n";
unset($r, $s, $f, $x, $y, $z, $v, $g);
C::$q = 1;
C::$qs = "5";
$c = new C;
$r = &$c->p;
var_dump($r += 1.5,$r -= 0.5,$r .= "5",$r /= 2,$r = 1.5,$r = "7",$r = true,++$r,$r--);
$x = 2.5;
var_dump($r = $x,$x);
$y = $z = $r = $x;
var_dump($y,$z,$x,$r);
$s = &$c->s;
$s = "5";
var_dump(++$s,$s,$s++,--$s,$s += 1,$s = 12,$s = 1.5,$s = true);
$f = &$c->f;
var_dump($f = 3,$f += 1,$f .= "1",$f = "8");
var_dump($c);
echo "== list\n";
unset($r, $s, $f, $x, $y, $z, $v, $g);
C::$q = 1;
C::$qs = "5";
$c = new C;
[$c->p,$c->s] = $v = [1.5,5];
var_dump($c->p,$c->s,$v);
$r = &$c->p;
[$r] = [2.5];
var_dump($r);
foreach([1.5,"3"] as $c->p){var_dump($c->p);}
foreach([4.5] as $r)var_dump($c->p);
var_dump([$c->p] = [3.5]);
echo "== hooks\n";
unset($r, $s, $f, $x, $y, $z, $v, $g);
C::$q = 1;
C::$qs = "5";
$c = new C;
class H {
    public int $a = 1 { set(int|float|string $v) { echo "<set>"; $this->a = (int)$v; } }
    public int $v { get => 5; set { echo "<v>"; } }
    public string $w = "1" { get => $this->w."0"; }
    public int $z = 1 { set => $value*2; }
}
$h = new H;
var_dump($h->a += 1.5,$h->a = 2.5,++$h->a,$h->a++,$h->v += 1.5,++$h->v,$h->w .= 1,$h->w += 1,$h->z += 1.5,$h->z = 3,++$h->z,$h);
--EXPECT--
== globals
[Implicit conversion from float 2.5 to int loses precision][Implicit conversion from float 2.5 to int loses precision][Implicit conversion from float 4.5 to int loses precision][Implicit conversion from float 7.5 to int loses precision]array(5) {
  [0]=>
  int(2)
  [1]=>
  int(2)
  [2]=>
  int(3)
  [3]=>
  int(4)
  [4]=>
  int(7)
}
array(3) {
  [0]=>
  string(1) "5"
  [1]=>
  string(1) "6"
  [2]=>
  string(1) "7"
}
[Implicit conversion from float 1.5 to int loses precision][Implicit conversion from float 2.5 to int loses precision][Implicit conversion from float 1.5 to int loses precision][Implicit conversion from float 2.5 to int loses precision]array(2) {
  [0]=>
  int(1)
  [1]=>
  int(2)
}
array(2) {
  [0]=>
  int(1)
  [1]=>
  int(2)
}
[Implicit conversion from float 8.5 to int loses precision][Implicit conversion from float 9.5 to int loses precision]int(8)
int(9)
== ref-local
[Implicit conversion from float 2.5 to int loses precision][Implicit conversion from float 1.5 to int loses precision][Implicit conversion from float 7.5 to int loses precision][Implicit conversion from float 1.5 to int loses precision]int(2)
int(1)
int(15)
int(7)
int(1)
int(7)
int(1)
int(2)
int(2)
[Implicit conversion from float 2.5 to int loses precision]int(2)
float(2.5)
[Implicit conversion from float 2.5 to int loses precision]int(2)
int(2)
float(2.5)
int(2)
string(1) "6"
string(1) "6"
string(1) "6"
string(1) "6"
string(1) "7"
string(2) "12"
string(3) "1.5"
string(1) "1"
float(3)
float(4)
float(41)
float(8)
object(C)#3 (10) {
  ["p"]=>
  &int(2)
  ["s"]=>
  &string(1) "1"
  ["f"]=>
  &float(8)
  ["u"]=>
  int(1)
  ["o"]=>
  NULL
  ["b"]=>
  bool(false)
  ["n"]=>
  int(1)
  ["ib"]=>
  int(1)
  ["dyn"]=>
  NULL
  ["arr"]=>
  array(1) {
    [0]=>
    int(1)
  }
}
== list
[Implicit conversion from float 1.5 to int loses precision]int(1)
string(1) "5"
array(2) {
  [0]=>
  float(1.5)
  [1]=>
  int(5)
}
[Implicit conversion from float 2.5 to int loses precision]int(2)
[Implicit conversion from float 1.5 to int loses precision]int(1)
int(3)
[Implicit conversion from float 4.5 to int loses precision]int(4)
[Implicit conversion from float 3.5 to int loses precision]array(1) {
  [0]=>
  float(3.5)
}
== hooks
<set><set><set><set>[Implicit conversion from float 6.5 to int loses precision]<v><v>[Implicit conversion from float 2.5 to int loses precision]float(2.5)
float(2.5)
int(3)
int(3)
float(6.5)
int(6)
string(3) "101"
int(1011)
float(2.5)
int(3)
int(7)
object(H)#2 (3) {
  ["a"]=>
  int(4)
  ["w"]=>
  string(4) "1011"
  ["z"]=>
  int(14)
}
