--TEST--
Assignments and returned values that a declared type converts, with an error handler
--FILE--
<?php
set_error_handler(function ($n, $m) { echo "[$m @", debug_backtrace()[1]['function'] ?? '', '] '; return true; });
class T {
    public int $n = 0; public string $s = ''; public float $f = 0.0; public ?bool $b = null; public $any; public static int $sn = 0; public int|string $u = 0;
    function one($v) { return $this->n = $v; }
    function two($v) { $x = $this->n = $v; return $x; }
    function three($v) { $x = $y = $this->f = $v; return [$x, $y]; }
    function four($v): mixed { return $this->s = !$v; }
    function five($o, $v) { return $o->n = $v; }
    function six($o, $p, $v) { return $o->$p = $v; }
    function seven($v) { return self::$sn = $v; }
    function eight($v) { return $this->n += $v; }
    function nine($v) { $o = $this; return $o?->n; }
    function ten($v) { $this->any = $this->b = $v; return $this->any; }
    function eleven($v) { $r = &$this->f; return $r = $v; }
    function twelve($v) { return $this->u = $v; }
    function id(int $v) { return $v; }
    function thirteen($v) { return $this->id($this->n = $v); }
    function fourteen($v) { if ($this->n = $v) { return 'yes'; } return 'no'; }
    function fifteen($v): int { return $v; }
    function sixteen($v): float { return $v; }
    function seventeen($v): string { return $v; }
    function eighteen($v): bool { return $v; }
    static function nineteen($v): int { return $v; }
    function twenty(int $v): float { return $v; }
    function twentyone($v = 2.5): int { return $v; }
}
function plain($v): int { return $v; }
$t = new T;
foreach (['1', '2.0', 1.0, 1.5, true, false, 7, '0', NAN, 'x', null] as $v) {
    echo json_encode(is_nan((float) $v) ? 'nan' : $v), "\n";
    for ($i = 0; $i < 3; $i++) {
        foreach (['one', 'two', 'three', 'four', 'seven', 'eight', 'nine', 'ten', 'eleven', 'twelve', 'thirteen', 'fourteen', 'fifteen', 'sixteen', 'seventeen', 'eighteen', 'nineteen'] as $m) {
            try { echo $m, ' '; var_dump($t->$m($v)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
        }
        try { var_dump($t->one($v)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
        try { var_dump($t->fifteen($v)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
        try { var_dump(T::nineteen($v)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
        try { var_dump(plain($v)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
        try { var_dump($t->five($t, $v)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
        try { var_dump($t->six($t, 'n', $v)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
        try { var_dump($t->six($t, 'any', $v)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
        var_dump($t->twenty(3), $t->twentyone());
        try { var_dump($t->n = $v); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
        try { $q = $t->s = $v; var_dump($q); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
    }
}
--EXPECT--
"1"
one int(1)
two int(1)
three array(2) {
  [0]=>
  float(1)
  [1]=>
  float(1)
}
four string(0) ""
seven int(1)
eight int(2)
nine int(2)
ten bool(true)
eleven float(1)
twelve string(1) "1"
thirteen int(1)
fourteen string(3) "yes"
fifteen int(1)
sixteen float(1)
seventeen string(1) "1"
eighteen bool(true)
nineteen int(1)
int(1)
int(1)
int(1)
int(1)
int(1)
int(1)
string(1) "1"
[Implicit conversion from float 2.5 to int loses precision @twentyone] float(3)
int(2)
int(1)
string(1) "1"
one int(1)
two int(1)
three array(2) {
  [0]=>
  float(1)
  [1]=>
  float(1)
}
four string(0) ""
seven int(1)
eight int(2)
nine int(2)
ten bool(true)
eleven float(1)
twelve string(1) "1"
thirteen int(1)
fourteen string(3) "yes"
fifteen int(1)
sixteen float(1)
seventeen string(1) "1"
eighteen bool(true)
nineteen int(1)
int(1)
int(1)
int(1)
int(1)
int(1)
int(1)
string(1) "1"
[Implicit conversion from float 2.5 to int loses precision @twentyone] float(3)
int(2)
int(1)
string(1) "1"
one int(1)
two int(1)
three array(2) {
  [0]=>
  float(1)
  [1]=>
  float(1)
}
four string(0) ""
seven int(1)
eight int(2)
nine int(2)
ten bool(true)
eleven float(1)
twelve string(1) "1"
thirteen int(1)
fourteen string(3) "yes"
fifteen int(1)
sixteen float(1)
seventeen string(1) "1"
eighteen bool(true)
nineteen int(1)
int(1)
int(1)
int(1)
int(1)
int(1)
int(1)
string(1) "1"
[Implicit conversion from float 2.5 to int loses precision @twentyone] float(3)
int(2)
int(1)
string(1) "1"
"2.0"
one int(2)
two int(2)
three array(2) {
  [0]=>
  float(2)
  [1]=>
  float(2)
}
four string(0) ""
seven int(2)
eight int(4)
nine int(4)
ten bool(true)
eleven float(2)
twelve string(3) "2.0"
thirteen int(2)
fourteen string(3) "yes"
fifteen int(2)
sixteen float(2)
seventeen string(3) "2.0"
eighteen bool(true)
nineteen int(2)
int(2)
int(2)
int(2)
int(2)
int(2)
int(2)
string(3) "2.0"
[Implicit conversion from float 2.5 to int loses precision @twentyone] float(3)
int(2)
int(2)
string(3) "2.0"
one int(2)
two int(2)
three array(2) {
  [0]=>
  float(2)
  [1]=>
  float(2)
}
four string(0) ""
seven int(2)
eight int(4)
nine int(4)
ten bool(true)
eleven float(2)
twelve string(3) "2.0"
thirteen int(2)
fourteen string(3) "yes"
fifteen int(2)
sixteen float(2)
seventeen string(3) "2.0"
eighteen bool(true)
nineteen int(2)
int(2)
int(2)
int(2)
int(2)
int(2)
int(2)
string(3) "2.0"
[Implicit conversion from float 2.5 to int loses precision @twentyone] float(3)
int(2)
int(2)
string(3) "2.0"
one int(2)
two int(2)
three array(2) {
  [0]=>
  float(2)
  [1]=>
  float(2)
}
four string(0) ""
seven int(2)
eight int(4)
nine int(4)
ten bool(true)
eleven float(2)
twelve string(3) "2.0"
thirteen int(2)
fourteen string(3) "yes"
fifteen int(2)
sixteen float(2)
seventeen string(3) "2.0"
eighteen bool(true)
nineteen int(2)
int(2)
int(2)
int(2)
int(2)
int(2)
int(2)
string(3) "2.0"
[Implicit conversion from float 2.5 to int loses precision @twentyone] float(3)
int(2)
int(2)
string(3) "2.0"
1
one int(1)
two int(1)
three array(2) {
  [0]=>
  float(1)
  [1]=>
  float(1)
}
four string(0) ""
seven int(1)
eight int(2)
nine int(2)
ten bool(true)
eleven float(1)
twelve int(1)
thirteen int(1)
fourteen string(3) "yes"
fifteen int(1)
sixteen float(1)
seventeen string(1) "1"
eighteen bool(true)
nineteen int(1)
int(1)
int(1)
int(1)
int(1)
int(1)
int(1)
float(1)
[Implicit conversion from float 2.5 to int loses precision @twentyone] float(3)
int(2)
int(1)
string(1) "1"
one int(1)
two int(1)
three array(2) {
  [0]=>
  float(1)
  [1]=>
  float(1)
}
four string(0) ""
seven int(1)
eight int(2)
nine int(2)
ten bool(true)
eleven float(1)
twelve int(1)
thirteen int(1)
fourteen string(3) "yes"
fifteen int(1)
sixteen float(1)
seventeen string(1) "1"
eighteen bool(true)
nineteen int(1)
int(1)
int(1)
int(1)
int(1)
int(1)
int(1)
float(1)
[Implicit conversion from float 2.5 to int loses precision @twentyone] float(3)
int(2)
int(1)
string(1) "1"
one int(1)
two int(1)
three array(2) {
  [0]=>
  float(1)
  [1]=>
  float(1)
}
four string(0) ""
seven int(1)
eight int(2)
nine int(2)
ten bool(true)
eleven float(1)
twelve int(1)
thirteen int(1)
fourteen string(3) "yes"
fifteen int(1)
sixteen float(1)
seventeen string(1) "1"
eighteen bool(true)
nineteen int(1)
int(1)
int(1)
int(1)
int(1)
int(1)
int(1)
float(1)
[Implicit conversion from float 2.5 to int loses precision @twentyone] float(3)
int(2)
int(1)
string(1) "1"
1.5
one [Implicit conversion from float 1.5 to int loses precision @one] int(1)
two [Implicit conversion from float 1.5 to int loses precision @two] int(1)
three array(2) {
  [0]=>
  float(1.5)
  [1]=>
  float(1.5)
}
four string(0) ""
seven [Implicit conversion from float 1.5 to int loses precision @seven] int(1)
eight [Implicit conversion from float 2.5 to int loses precision @eight] int(2)
nine int(2)
ten bool(true)
eleven float(1.5)
twelve [Implicit conversion from float 1.5 to int loses precision @twelve] int(1)
thirteen [Implicit conversion from float 1.5 to int loses precision @thirteen] int(1)
fourteen [Implicit conversion from float 1.5 to int loses precision @fourteen] string(3) "yes"
fifteen [Implicit conversion from float 1.5 to int loses precision @fifteen] int(1)
sixteen float(1.5)
seventeen string(3) "1.5"
eighteen bool(true)
nineteen [Implicit conversion from float 1.5 to int loses precision @nineteen] int(1)
[Implicit conversion from float 1.5 to int loses precision @one] int(1)
[Implicit conversion from float 1.5 to int loses precision @fifteen] int(1)
[Implicit conversion from float 1.5 to int loses precision @nineteen] int(1)
[Implicit conversion from float 1.5 to int loses precision @plain] int(1)
[Implicit conversion from float 1.5 to int loses precision @five] int(1)
[Implicit conversion from float 1.5 to int loses precision @six] int(1)
float(1.5)
[Implicit conversion from float 2.5 to int loses precision @twentyone] float(3)
int(2)
[Implicit conversion from float 1.5 to int loses precision @] int(1)
string(3) "1.5"
one [Implicit conversion from float 1.5 to int loses precision @one] int(1)
two [Implicit conversion from float 1.5 to int loses precision @two] int(1)
three array(2) {
  [0]=>
  float(1.5)
  [1]=>
  float(1.5)
}
four string(0) ""
seven [Implicit conversion from float 1.5 to int loses precision @seven] int(1)
eight [Implicit conversion from float 2.5 to int loses precision @eight] int(2)
nine int(2)
ten bool(true)
eleven float(1.5)
twelve [Implicit conversion from float 1.5 to int loses precision @twelve] int(1)
thirteen [Implicit conversion from float 1.5 to int loses precision @thirteen] int(1)
fourteen [Implicit conversion from float 1.5 to int loses precision @fourteen] string(3) "yes"
fifteen [Implicit conversion from float 1.5 to int loses precision @fifteen] int(1)
sixteen float(1.5)
seventeen string(3) "1.5"
eighteen bool(true)
nineteen [Implicit conversion from float 1.5 to int loses precision @nineteen] int(1)
[Implicit conversion from float 1.5 to int loses precision @one] int(1)
[Implicit conversion from float 1.5 to int loses precision @fifteen] int(1)
[Implicit conversion from float 1.5 to int loses precision @nineteen] int(1)
[Implicit conversion from float 1.5 to int loses precision @plain] int(1)
[Implicit conversion from float 1.5 to int loses precision @five] int(1)
[Implicit conversion from float 1.5 to int loses precision @six] int(1)
float(1.5)
[Implicit conversion from float 2.5 to int loses precision @twentyone] float(3)
int(2)
[Implicit conversion from float 1.5 to int loses precision @] int(1)
string(3) "1.5"
one [Implicit conversion from float 1.5 to int loses precision @one] int(1)
two [Implicit conversion from float 1.5 to int loses precision @two] int(1)
three array(2) {
  [0]=>
  float(1.5)
  [1]=>
  float(1.5)
}
four string(0) ""
seven [Implicit conversion from float 1.5 to int loses precision @seven] int(1)
eight [Implicit conversion from float 2.5 to int loses precision @eight] int(2)
nine int(2)
ten bool(true)
eleven float(1.5)
twelve [Implicit conversion from float 1.5 to int loses precision @twelve] int(1)
thirteen [Implicit conversion from float 1.5 to int loses precision @thirteen] int(1)
fourteen [Implicit conversion from float 1.5 to int loses precision @fourteen] string(3) "yes"
fifteen [Implicit conversion from float 1.5 to int loses precision @fifteen] int(1)
sixteen float(1.5)
seventeen string(3) "1.5"
eighteen bool(true)
nineteen [Implicit conversion from float 1.5 to int loses precision @nineteen] int(1)
[Implicit conversion from float 1.5 to int loses precision @one] int(1)
[Implicit conversion from float 1.5 to int loses precision @fifteen] int(1)
[Implicit conversion from float 1.5 to int loses precision @nineteen] int(1)
[Implicit conversion from float 1.5 to int loses precision @plain] int(1)
[Implicit conversion from float 1.5 to int loses precision @five] int(1)
[Implicit conversion from float 1.5 to int loses precision @six] int(1)
float(1.5)
[Implicit conversion from float 2.5 to int loses precision @twentyone] float(3)
int(2)
[Implicit conversion from float 1.5 to int loses precision @] int(1)
string(3) "1.5"
true
one int(1)
two int(1)
three array(2) {
  [0]=>
  float(1)
  [1]=>
  float(1)
}
four string(0) ""
seven int(1)
eight int(2)
nine int(2)
ten bool(true)
eleven float(1)
twelve int(1)
thirteen int(1)
fourteen string(3) "yes"
fifteen int(1)
sixteen float(1)
seventeen string(1) "1"
eighteen bool(true)
nineteen int(1)
int(1)
int(1)
int(1)
int(1)
int(1)
int(1)
bool(true)
[Implicit conversion from float 2.5 to int loses precision @twentyone] float(3)
int(2)
int(1)
string(1) "1"
one int(1)
two int(1)
three array(2) {
  [0]=>
  float(1)
  [1]=>
  float(1)
}
four string(0) ""
seven int(1)
eight int(2)
nine int(2)
ten bool(true)
eleven float(1)
twelve int(1)
thirteen int(1)
fourteen string(3) "yes"
fifteen int(1)
sixteen float(1)
seventeen string(1) "1"
eighteen bool(true)
nineteen int(1)
int(1)
int(1)
int(1)
int(1)
int(1)
int(1)
bool(true)
[Implicit conversion from float 2.5 to int loses precision @twentyone] float(3)
int(2)
int(1)
string(1) "1"
one int(1)
two int(1)
three array(2) {
  [0]=>
  float(1)
  [1]=>
  float(1)
}
four string(0) ""
seven int(1)
eight int(2)
nine int(2)
ten bool(true)
eleven float(1)
twelve int(1)
thirteen int(1)
fourteen string(3) "yes"
fifteen int(1)
sixteen float(1)
seventeen string(1) "1"
eighteen bool(true)
nineteen int(1)
int(1)
int(1)
int(1)
int(1)
int(1)
int(1)
bool(true)
[Implicit conversion from float 2.5 to int loses precision @twentyone] float(3)
int(2)
int(1)
string(1) "1"
false
one int(0)
two int(0)
three array(2) {
  [0]=>
  float(0)
  [1]=>
  float(0)
}
four string(1) "1"
seven int(0)
eight int(0)
nine int(0)
ten bool(false)
eleven float(0)
twelve int(0)
thirteen int(0)
fourteen string(2) "no"
fifteen int(0)
sixteen float(0)
seventeen string(0) ""
eighteen bool(false)
nineteen int(0)
int(0)
int(0)
int(0)
int(0)
int(0)
int(0)
bool(false)
[Implicit conversion from float 2.5 to int loses precision @twentyone] float(3)
int(2)
int(0)
string(0) ""
one int(0)
two int(0)
three array(2) {
  [0]=>
  float(0)
  [1]=>
  float(0)
}
four string(1) "1"
seven int(0)
eight int(0)
nine int(0)
ten bool(false)
eleven float(0)
twelve int(0)
thirteen int(0)
fourteen string(2) "no"
fifteen int(0)
sixteen float(0)
seventeen string(0) ""
eighteen bool(false)
nineteen int(0)
int(0)
int(0)
int(0)
int(0)
int(0)
int(0)
bool(false)
[Implicit conversion from float 2.5 to int loses precision @twentyone] float(3)
int(2)
int(0)
string(0) ""
one int(0)
two int(0)
three array(2) {
  [0]=>
  float(0)
  [1]=>
  float(0)
}
four string(1) "1"
seven int(0)
eight int(0)
nine int(0)
ten bool(false)
eleven float(0)
twelve int(0)
thirteen int(0)
fourteen string(2) "no"
fifteen int(0)
sixteen float(0)
seventeen string(0) ""
eighteen bool(false)
nineteen int(0)
int(0)
int(0)
int(0)
int(0)
int(0)
int(0)
bool(false)
[Implicit conversion from float 2.5 to int loses precision @twentyone] float(3)
int(2)
int(0)
string(0) ""
7
one int(7)
two int(7)
three array(2) {
  [0]=>
  float(7)
  [1]=>
  float(7)
}
four string(0) ""
seven int(7)
eight int(14)
nine int(14)
ten bool(true)
eleven float(7)
twelve int(7)
thirteen int(7)
fourteen string(3) "yes"
fifteen int(7)
sixteen float(7)
seventeen string(1) "7"
eighteen bool(true)
nineteen int(7)
int(7)
int(7)
int(7)
int(7)
int(7)
int(7)
int(7)
[Implicit conversion from float 2.5 to int loses precision @twentyone] float(3)
int(2)
int(7)
string(1) "7"
one int(7)
two int(7)
three array(2) {
  [0]=>
  float(7)
  [1]=>
  float(7)
}
four string(0) ""
seven int(7)
eight int(14)
nine int(14)
ten bool(true)
eleven float(7)
twelve int(7)
thirteen int(7)
fourteen string(3) "yes"
fifteen int(7)
sixteen float(7)
seventeen string(1) "7"
eighteen bool(true)
nineteen int(7)
int(7)
int(7)
int(7)
int(7)
int(7)
int(7)
int(7)
[Implicit conversion from float 2.5 to int loses precision @twentyone] float(3)
int(2)
int(7)
string(1) "7"
one int(7)
two int(7)
three array(2) {
  [0]=>
  float(7)
  [1]=>
  float(7)
}
four string(0) ""
seven int(7)
eight int(14)
nine int(14)
ten bool(true)
eleven float(7)
twelve int(7)
thirteen int(7)
fourteen string(3) "yes"
fifteen int(7)
sixteen float(7)
seventeen string(1) "7"
eighteen bool(true)
nineteen int(7)
int(7)
int(7)
int(7)
int(7)
int(7)
int(7)
int(7)
[Implicit conversion from float 2.5 to int loses precision @twentyone] float(3)
int(2)
int(7)
string(1) "7"
"0"
one int(0)
two int(0)
three array(2) {
  [0]=>
  float(0)
  [1]=>
  float(0)
}
four string(1) "1"
seven int(0)
eight int(0)
nine int(0)
ten bool(false)
eleven float(0)
twelve string(1) "0"
thirteen int(0)
fourteen string(2) "no"
fifteen int(0)
sixteen float(0)
seventeen string(1) "0"
eighteen bool(false)
nineteen int(0)
int(0)
int(0)
int(0)
int(0)
int(0)
int(0)
string(1) "0"
[Implicit conversion from float 2.5 to int loses precision @twentyone] float(3)
int(2)
int(0)
string(1) "0"
one int(0)
two int(0)
three array(2) {
  [0]=>
  float(0)
  [1]=>
  float(0)
}
four string(1) "1"
seven int(0)
eight int(0)
nine int(0)
ten bool(false)
eleven float(0)
twelve string(1) "0"
thirteen int(0)
fourteen string(2) "no"
fifteen int(0)
sixteen float(0)
seventeen string(1) "0"
eighteen bool(false)
nineteen int(0)
int(0)
int(0)
int(0)
int(0)
int(0)
int(0)
string(1) "0"
[Implicit conversion from float 2.5 to int loses precision @twentyone] float(3)
int(2)
int(0)
string(1) "0"
one int(0)
two int(0)
three array(2) {
  [0]=>
  float(0)
  [1]=>
  float(0)
}
four string(1) "1"
seven int(0)
eight int(0)
nine int(0)
ten bool(false)
eleven float(0)
twelve string(1) "0"
thirteen int(0)
fourteen string(2) "no"
fifteen int(0)
sixteen float(0)
seventeen string(1) "0"
eighteen bool(false)
nineteen int(0)
int(0)
int(0)
int(0)
int(0)
int(0)
int(0)
string(1) "0"
[Implicit conversion from float 2.5 to int loses precision @twentyone] float(3)
int(2)
int(0)
string(1) "0"
"nan"
one Cannot assign float to property T::$n of type int
two Cannot assign float to property T::$n of type int
three array(2) {
  [0]=>
  float(NAN)
  [1]=>
  float(NAN)
}
four [unexpected NAN value was coerced to bool @four] string(0) ""
seven Cannot assign float to property T::$sn of type int
eight Cannot assign float to property T::$n of type int
nine int(0)
ten [unexpected NAN value was coerced to bool @ten] bool(true)
eleven float(NAN)
twelve [unexpected NAN value was coerced to string @twelve] string(3) "NAN"
thirteen Cannot assign float to property T::$n of type int
fourteen Cannot assign float to property T::$n of type int
fifteen T::fifteen(): Return value must be of type int, float returned
sixteen float(NAN)
seventeen [unexpected NAN value was coerced to string @seventeen] string(3) "NAN"
eighteen [unexpected NAN value was coerced to bool @eighteen] bool(true)
nineteen T::nineteen(): Return value must be of type int, float returned
Cannot assign float to property T::$n of type int
T::fifteen(): Return value must be of type int, float returned
T::nineteen(): Return value must be of type int, float returned
plain(): Return value must be of type int, float returned
Cannot assign float to property T::$n of type int
Cannot assign float to property T::$n of type int
float(NAN)
[Implicit conversion from float 2.5 to int loses precision @twentyone] float(3)
int(2)
Cannot assign float to property T::$n of type int
[unexpected NAN value was coerced to string @] string(3) "NAN"
one Cannot assign float to property T::$n of type int
two Cannot assign float to property T::$n of type int
three array(2) {
  [0]=>
  float(NAN)
  [1]=>
  float(NAN)
}
four [unexpected NAN value was coerced to bool @four] string(0) ""
seven Cannot assign float to property T::$sn of type int
eight Cannot assign float to property T::$n of type int
nine int(0)
ten [unexpected NAN value was coerced to bool @ten] bool(true)
eleven float(NAN)
twelve [unexpected NAN value was coerced to string @twelve] string(3) "NAN"
thirteen Cannot assign float to property T::$n of type int
fourteen Cannot assign float to property T::$n of type int
fifteen T::fifteen(): Return value must be of type int, float returned
sixteen float(NAN)
seventeen [unexpected NAN value was coerced to string @seventeen] string(3) "NAN"
eighteen [unexpected NAN value was coerced to bool @eighteen] bool(true)
nineteen T::nineteen(): Return value must be of type int, float returned
Cannot assign float to property T::$n of type int
T::fifteen(): Return value must be of type int, float returned
T::nineteen(): Return value must be of type int, float returned
plain(): Return value must be of type int, float returned
Cannot assign float to property T::$n of type int
Cannot assign float to property T::$n of type int
float(NAN)
[Implicit conversion from float 2.5 to int loses precision @twentyone] float(3)
int(2)
Cannot assign float to property T::$n of type int
[unexpected NAN value was coerced to string @] string(3) "NAN"
one Cannot assign float to property T::$n of type int
two Cannot assign float to property T::$n of type int
three array(2) {
  [0]=>
  float(NAN)
  [1]=>
  float(NAN)
}
four [unexpected NAN value was coerced to bool @four] string(0) ""
seven Cannot assign float to property T::$sn of type int
eight Cannot assign float to property T::$n of type int
nine int(0)
ten [unexpected NAN value was coerced to bool @ten] bool(true)
eleven float(NAN)
twelve [unexpected NAN value was coerced to string @twelve] string(3) "NAN"
thirteen Cannot assign float to property T::$n of type int
fourteen Cannot assign float to property T::$n of type int
fifteen T::fifteen(): Return value must be of type int, float returned
sixteen float(NAN)
seventeen [unexpected NAN value was coerced to string @seventeen] string(3) "NAN"
eighteen [unexpected NAN value was coerced to bool @eighteen] bool(true)
nineteen T::nineteen(): Return value must be of type int, float returned
Cannot assign float to property T::$n of type int
T::fifteen(): Return value must be of type int, float returned
T::nineteen(): Return value must be of type int, float returned
plain(): Return value must be of type int, float returned
Cannot assign float to property T::$n of type int
Cannot assign float to property T::$n of type int
float(NAN)
[Implicit conversion from float 2.5 to int loses precision @twentyone] float(3)
int(2)
Cannot assign float to property T::$n of type int
[unexpected NAN value was coerced to string @] string(3) "NAN"
"x"
one Cannot assign string to property T::$n of type int
two Cannot assign string to property T::$n of type int
three Cannot assign string to property T::$f of type float
four string(0) ""
seven Cannot assign string to property T::$sn of type int
eight Unsupported operand types: int + string
nine int(0)
ten bool(true)
eleven Cannot assign string to reference held by property T::$f of type float
twelve string(1) "x"
thirteen Cannot assign string to property T::$n of type int
fourteen Cannot assign string to property T::$n of type int
fifteen T::fifteen(): Return value must be of type int, string returned
sixteen T::sixteen(): Return value must be of type float, string returned
seventeen string(1) "x"
eighteen bool(true)
nineteen T::nineteen(): Return value must be of type int, string returned
Cannot assign string to property T::$n of type int
T::fifteen(): Return value must be of type int, string returned
T::nineteen(): Return value must be of type int, string returned
plain(): Return value must be of type int, string returned
Cannot assign string to property T::$n of type int
Cannot assign string to property T::$n of type int
string(1) "x"
[Implicit conversion from float 2.5 to int loses precision @twentyone] float(3)
int(2)
Cannot assign string to property T::$n of type int
string(1) "x"
one Cannot assign string to property T::$n of type int
two Cannot assign string to property T::$n of type int
three Cannot assign string to property T::$f of type float
four string(0) ""
seven Cannot assign string to property T::$sn of type int
eight Unsupported operand types: int + string
nine int(0)
ten bool(true)
eleven Cannot assign string to reference held by property T::$f of type float
twelve string(1) "x"
thirteen Cannot assign string to property T::$n of type int
fourteen Cannot assign string to property T::$n of type int
fifteen T::fifteen(): Return value must be of type int, string returned
sixteen T::sixteen(): Return value must be of type float, string returned
seventeen string(1) "x"
eighteen bool(true)
nineteen T::nineteen(): Return value must be of type int, string returned
Cannot assign string to property T::$n of type int
T::fifteen(): Return value must be of type int, string returned
T::nineteen(): Return value must be of type int, string returned
plain(): Return value must be of type int, string returned
Cannot assign string to property T::$n of type int
Cannot assign string to property T::$n of type int
string(1) "x"
[Implicit conversion from float 2.5 to int loses precision @twentyone] float(3)
int(2)
Cannot assign string to property T::$n of type int
string(1) "x"
one Cannot assign string to property T::$n of type int
two Cannot assign string to property T::$n of type int
three Cannot assign string to property T::$f of type float
four string(0) ""
seven Cannot assign string to property T::$sn of type int
eight Unsupported operand types: int + string
nine int(0)
ten bool(true)
eleven Cannot assign string to reference held by property T::$f of type float
twelve string(1) "x"
thirteen Cannot assign string to property T::$n of type int
fourteen Cannot assign string to property T::$n of type int
fifteen T::fifteen(): Return value must be of type int, string returned
sixteen T::sixteen(): Return value must be of type float, string returned
seventeen string(1) "x"
eighteen bool(true)
nineteen T::nineteen(): Return value must be of type int, string returned
Cannot assign string to property T::$n of type int
T::fifteen(): Return value must be of type int, string returned
T::nineteen(): Return value must be of type int, string returned
plain(): Return value must be of type int, string returned
Cannot assign string to property T::$n of type int
Cannot assign string to property T::$n of type int
string(1) "x"
[Implicit conversion from float 2.5 to int loses precision @twentyone] float(3)
int(2)
Cannot assign string to property T::$n of type int
string(1) "x"
null
one Cannot assign null to property T::$n of type int
two Cannot assign null to property T::$n of type int
three Cannot assign null to property T::$f of type float
four string(1) "1"
seven Cannot assign null to property T::$sn of type int
eight int(0)
nine int(0)
ten NULL
eleven Cannot assign null to reference held by property T::$f of type float
twelve Cannot assign null to property T::$u of type string|int
thirteen Cannot assign null to property T::$n of type int
fourteen Cannot assign null to property T::$n of type int
fifteen T::fifteen(): Return value must be of type int, null returned
sixteen T::sixteen(): Return value must be of type float, null returned
seventeen T::seventeen(): Return value must be of type string, null returned
eighteen T::eighteen(): Return value must be of type bool, null returned
nineteen T::nineteen(): Return value must be of type int, null returned
Cannot assign null to property T::$n of type int
T::fifteen(): Return value must be of type int, null returned
T::nineteen(): Return value must be of type int, null returned
plain(): Return value must be of type int, null returned
Cannot assign null to property T::$n of type int
Cannot assign null to property T::$n of type int
NULL
[Implicit conversion from float 2.5 to int loses precision @twentyone] float(3)
int(2)
Cannot assign null to property T::$n of type int
Cannot assign null to property T::$s of type string
one Cannot assign null to property T::$n of type int
two Cannot assign null to property T::$n of type int
three Cannot assign null to property T::$f of type float
four string(1) "1"
seven Cannot assign null to property T::$sn of type int
eight int(0)
nine int(0)
ten NULL
eleven Cannot assign null to reference held by property T::$f of type float
twelve Cannot assign null to property T::$u of type string|int
thirteen Cannot assign null to property T::$n of type int
fourteen Cannot assign null to property T::$n of type int
fifteen T::fifteen(): Return value must be of type int, null returned
sixteen T::sixteen(): Return value must be of type float, null returned
seventeen T::seventeen(): Return value must be of type string, null returned
eighteen T::eighteen(): Return value must be of type bool, null returned
nineteen T::nineteen(): Return value must be of type int, null returned
Cannot assign null to property T::$n of type int
T::fifteen(): Return value must be of type int, null returned
T::nineteen(): Return value must be of type int, null returned
plain(): Return value must be of type int, null returned
Cannot assign null to property T::$n of type int
Cannot assign null to property T::$n of type int
NULL
[Implicit conversion from float 2.5 to int loses precision @twentyone] float(3)
int(2)
Cannot assign null to property T::$n of type int
Cannot assign null to property T::$s of type string
one Cannot assign null to property T::$n of type int
two Cannot assign null to property T::$n of type int
three Cannot assign null to property T::$f of type float
four string(1) "1"
seven Cannot assign null to property T::$sn of type int
eight int(0)
nine int(0)
ten NULL
eleven Cannot assign null to reference held by property T::$f of type float
twelve Cannot assign null to property T::$u of type string|int
thirteen Cannot assign null to property T::$n of type int
fourteen Cannot assign null to property T::$n of type int
fifteen T::fifteen(): Return value must be of type int, null returned
sixteen T::sixteen(): Return value must be of type float, null returned
seventeen T::seventeen(): Return value must be of type string, null returned
eighteen T::eighteen(): Return value must be of type bool, null returned
nineteen T::nineteen(): Return value must be of type int, null returned
Cannot assign null to property T::$n of type int
T::fifteen(): Return value must be of type int, null returned
T::nineteen(): Return value must be of type int, null returned
plain(): Return value must be of type int, null returned
Cannot assign null to property T::$n of type int
Cannot assign null to property T::$n of type int
NULL
[Implicit conversion from float 2.5 to int loses precision @twentyone] float(3)
int(2)
Cannot assign null to property T::$n of type int
Cannot assign null to property T::$s of type string
