--TEST--
isset() of an element in a method, by the type of its parameter
--FILE--
<?php
class A { private $r = ['a' => 1, 0 => 'z', 1 => null, '7' => 1]; public $n = 0;
  function any($k) { return isset($this->r[$k]); } function int(int $k) { return isset($this->r[$k]); } function str(string $k) { return isset($this->r[$k]); }
  function maybe(?int $k) { return isset($this->r[$k]); } function flt(float $k) { return isset($this->r[$k]); } function boo(bool $k) { return isset($this->r[$k]); } function either(int|string $k) { return isset($this->r[$k]); } }
set_error_handler(function ($n, $m, $f, $l) { echo "[$l] $m\n"; return true; });
class S { function __toString() { return 'a'; } }
$o = new A;
for ($i = 0; $i < 3; $i++) foreach (['any', 'int', 'str', 'maybe', 'flt', 'boo', 'either'] as $m) foreach (['a', 0, 1, true, false, null, 7, '7', 1.0, 0.5, 'q', [], new S] as $k) {
  echo $m, ' ', is_object($k) ? 'S' : json_encode($k), ' '; try { var_dump($o->$m($k)); } catch (TypeError $e) { echo preg_replace('/, called.*/', '', $e->getMessage()), "\n"; } }
for ($i = 0; $i < 3; $i++) { var_dump($o->any(true), $o->any(false), $o->int(true), $o->int(false), $o->boo(false), $o->str('a'), $o->either('7')); try { var_dump($o->str(false)); } catch (TypeError $e) { echo "te\n"; } }
--EXPECT--
any "a" bool(true)
any 0 bool(true)
any 1 bool(false)
any true bool(false)
any false bool(true)
any null [3] Using null as an array offset is deprecated, use an empty string instead
bool(false)
any 7 bool(true)
any "7" bool(true)
any 1 bool(false)
any 0.5 [3] Implicit conversion from float 0.5 to int loses precision
bool(true)
any "q" bool(false)
any [] Cannot access offset of type array in isset or empty
any S Cannot access offset of type S in isset or empty
int "a" A::int(): Argument #1 ($k) must be of type int, string given
int 0 bool(true)
int 1 bool(false)
int true bool(false)
int false bool(true)
int null A::int(): Argument #1 ($k) must be of type int, null given
int 7 bool(true)
int "7" bool(true)
int 1 bool(false)
int 0.5 [3] Implicit conversion from float 0.5 to int loses precision
bool(true)
int "q" A::int(): Argument #1 ($k) must be of type int, string given
int [] A::int(): Argument #1 ($k) must be of type int, array given
int S A::int(): Argument #1 ($k) must be of type int, S given
str "a" bool(true)
str 0 bool(true)
str 1 bool(false)
str true bool(false)
str false bool(false)
str null A::str(): Argument #1 ($k) must be of type string, null given
str 7 bool(true)
str "7" bool(true)
str 1 bool(false)
str 0.5 bool(false)
str "q" bool(false)
str [] A::str(): Argument #1 ($k) must be of type string, array given
str S bool(true)
maybe "a" A::maybe(): Argument #1 ($k) must be of type ?int, string given
maybe 0 bool(true)
maybe 1 bool(false)
maybe true bool(false)
maybe false bool(true)
maybe null [4] Using null as an array offset is deprecated, use an empty string instead
bool(false)
maybe 7 bool(true)
maybe "7" bool(true)
maybe 1 bool(false)
maybe 0.5 [4] Implicit conversion from float 0.5 to int loses precision
bool(true)
maybe "q" A::maybe(): Argument #1 ($k) must be of type ?int, string given
maybe [] A::maybe(): Argument #1 ($k) must be of type ?int, array given
maybe S A::maybe(): Argument #1 ($k) must be of type ?int, S given
flt "a" A::flt(): Argument #1 ($k) must be of type float, string given
flt 0 bool(true)
flt 1 bool(false)
flt true bool(false)
flt false bool(true)
flt null A::flt(): Argument #1 ($k) must be of type float, null given
flt 7 bool(true)
flt "7" bool(true)
flt 1 bool(false)
flt 0.5 [4] Implicit conversion from float 0.5 to int loses precision
bool(true)
flt "q" A::flt(): Argument #1 ($k) must be of type float, string given
flt [] A::flt(): Argument #1 ($k) must be of type float, array given
flt S A::flt(): Argument #1 ($k) must be of type float, S given
boo "a" bool(false)
boo 0 bool(true)
boo 1 bool(false)
boo true bool(false)
boo false bool(true)
boo null A::boo(): Argument #1 ($k) must be of type bool, null given
boo 7 bool(false)
boo "7" bool(false)
boo 1 bool(false)
boo 0.5 bool(false)
boo "q" bool(false)
boo [] A::boo(): Argument #1 ($k) must be of type bool, array given
boo S A::boo(): Argument #1 ($k) must be of type bool, S given
either "a" bool(true)
either 0 bool(true)
either 1 bool(false)
either true bool(false)
either false bool(true)
either null A::either(): Argument #1 ($k) must be of type string|int, null given
either 7 bool(true)
either "7" bool(true)
either 1 bool(false)
either 0.5 [4] Implicit conversion from float 0.5 to int loses precision
bool(true)
either "q" bool(false)
either [] A::either(): Argument #1 ($k) must be of type string|int, array given
either S bool(true)
any "a" bool(true)
any 0 bool(true)
any 1 bool(false)
any true bool(false)
any false bool(true)
any null [3] Using null as an array offset is deprecated, use an empty string instead
bool(false)
any 7 bool(true)
any "7" bool(true)
any 1 bool(false)
any 0.5 [3] Implicit conversion from float 0.5 to int loses precision
bool(true)
any "q" bool(false)
any [] Cannot access offset of type array in isset or empty
any S Cannot access offset of type S in isset or empty
int "a" A::int(): Argument #1 ($k) must be of type int, string given
int 0 bool(true)
int 1 bool(false)
int true bool(false)
int false bool(true)
int null A::int(): Argument #1 ($k) must be of type int, null given
int 7 bool(true)
int "7" bool(true)
int 1 bool(false)
int 0.5 [3] Implicit conversion from float 0.5 to int loses precision
bool(true)
int "q" A::int(): Argument #1 ($k) must be of type int, string given
int [] A::int(): Argument #1 ($k) must be of type int, array given
int S A::int(): Argument #1 ($k) must be of type int, S given
str "a" bool(true)
str 0 bool(true)
str 1 bool(false)
str true bool(false)
str false bool(false)
str null A::str(): Argument #1 ($k) must be of type string, null given
str 7 bool(true)
str "7" bool(true)
str 1 bool(false)
str 0.5 bool(false)
str "q" bool(false)
str [] A::str(): Argument #1 ($k) must be of type string, array given
str S bool(true)
maybe "a" A::maybe(): Argument #1 ($k) must be of type ?int, string given
maybe 0 bool(true)
maybe 1 bool(false)
maybe true bool(false)
maybe false bool(true)
maybe null [4] Using null as an array offset is deprecated, use an empty string instead
bool(false)
maybe 7 bool(true)
maybe "7" bool(true)
maybe 1 bool(false)
maybe 0.5 [4] Implicit conversion from float 0.5 to int loses precision
bool(true)
maybe "q" A::maybe(): Argument #1 ($k) must be of type ?int, string given
maybe [] A::maybe(): Argument #1 ($k) must be of type ?int, array given
maybe S A::maybe(): Argument #1 ($k) must be of type ?int, S given
flt "a" A::flt(): Argument #1 ($k) must be of type float, string given
flt 0 bool(true)
flt 1 bool(false)
flt true bool(false)
flt false bool(true)
flt null A::flt(): Argument #1 ($k) must be of type float, null given
flt 7 bool(true)
flt "7" bool(true)
flt 1 bool(false)
flt 0.5 [4] Implicit conversion from float 0.5 to int loses precision
bool(true)
flt "q" A::flt(): Argument #1 ($k) must be of type float, string given
flt [] A::flt(): Argument #1 ($k) must be of type float, array given
flt S A::flt(): Argument #1 ($k) must be of type float, S given
boo "a" bool(false)
boo 0 bool(true)
boo 1 bool(false)
boo true bool(false)
boo false bool(true)
boo null A::boo(): Argument #1 ($k) must be of type bool, null given
boo 7 bool(false)
boo "7" bool(false)
boo 1 bool(false)
boo 0.5 bool(false)
boo "q" bool(false)
boo [] A::boo(): Argument #1 ($k) must be of type bool, array given
boo S A::boo(): Argument #1 ($k) must be of type bool, S given
either "a" bool(true)
either 0 bool(true)
either 1 bool(false)
either true bool(false)
either false bool(true)
either null A::either(): Argument #1 ($k) must be of type string|int, null given
either 7 bool(true)
either "7" bool(true)
either 1 bool(false)
either 0.5 [4] Implicit conversion from float 0.5 to int loses precision
bool(true)
either "q" bool(false)
either [] A::either(): Argument #1 ($k) must be of type string|int, array given
either S bool(true)
any "a" bool(true)
any 0 bool(true)
any 1 bool(false)
any true bool(false)
any false bool(true)
any null [3] Using null as an array offset is deprecated, use an empty string instead
bool(false)
any 7 bool(true)
any "7" bool(true)
any 1 bool(false)
any 0.5 [3] Implicit conversion from float 0.5 to int loses precision
bool(true)
any "q" bool(false)
any [] Cannot access offset of type array in isset or empty
any S Cannot access offset of type S in isset or empty
int "a" A::int(): Argument #1 ($k) must be of type int, string given
int 0 bool(true)
int 1 bool(false)
int true bool(false)
int false bool(true)
int null A::int(): Argument #1 ($k) must be of type int, null given
int 7 bool(true)
int "7" bool(true)
int 1 bool(false)
int 0.5 [3] Implicit conversion from float 0.5 to int loses precision
bool(true)
int "q" A::int(): Argument #1 ($k) must be of type int, string given
int [] A::int(): Argument #1 ($k) must be of type int, array given
int S A::int(): Argument #1 ($k) must be of type int, S given
str "a" bool(true)
str 0 bool(true)
str 1 bool(false)
str true bool(false)
str false bool(false)
str null A::str(): Argument #1 ($k) must be of type string, null given
str 7 bool(true)
str "7" bool(true)
str 1 bool(false)
str 0.5 bool(false)
str "q" bool(false)
str [] A::str(): Argument #1 ($k) must be of type string, array given
str S bool(true)
maybe "a" A::maybe(): Argument #1 ($k) must be of type ?int, string given
maybe 0 bool(true)
maybe 1 bool(false)
maybe true bool(false)
maybe false bool(true)
maybe null [4] Using null as an array offset is deprecated, use an empty string instead
bool(false)
maybe 7 bool(true)
maybe "7" bool(true)
maybe 1 bool(false)
maybe 0.5 [4] Implicit conversion from float 0.5 to int loses precision
bool(true)
maybe "q" A::maybe(): Argument #1 ($k) must be of type ?int, string given
maybe [] A::maybe(): Argument #1 ($k) must be of type ?int, array given
maybe S A::maybe(): Argument #1 ($k) must be of type ?int, S given
flt "a" A::flt(): Argument #1 ($k) must be of type float, string given
flt 0 bool(true)
flt 1 bool(false)
flt true bool(false)
flt false bool(true)
flt null A::flt(): Argument #1 ($k) must be of type float, null given
flt 7 bool(true)
flt "7" bool(true)
flt 1 bool(false)
flt 0.5 [4] Implicit conversion from float 0.5 to int loses precision
bool(true)
flt "q" A::flt(): Argument #1 ($k) must be of type float, string given
flt [] A::flt(): Argument #1 ($k) must be of type float, array given
flt S A::flt(): Argument #1 ($k) must be of type float, S given
boo "a" bool(false)
boo 0 bool(true)
boo 1 bool(false)
boo true bool(false)
boo false bool(true)
boo null A::boo(): Argument #1 ($k) must be of type bool, null given
boo 7 bool(false)
boo "7" bool(false)
boo 1 bool(false)
boo 0.5 bool(false)
boo "q" bool(false)
boo [] A::boo(): Argument #1 ($k) must be of type bool, array given
boo S A::boo(): Argument #1 ($k) must be of type bool, S given
either "a" bool(true)
either 0 bool(true)
either 1 bool(false)
either true bool(false)
either false bool(true)
either null A::either(): Argument #1 ($k) must be of type string|int, null given
either 7 bool(true)
either "7" bool(true)
either 1 bool(false)
either 0.5 [4] Implicit conversion from float 0.5 to int loses precision
bool(true)
either "q" bool(false)
either [] A::either(): Argument #1 ($k) must be of type string|int, array given
either S bool(true)
bool(false)
bool(true)
bool(false)
bool(true)
bool(true)
bool(true)
bool(true)
bool(false)
bool(false)
bool(true)
bool(false)
bool(true)
bool(true)
bool(true)
bool(true)
bool(false)
bool(false)
bool(true)
bool(false)
bool(true)
bool(true)
bool(true)
bool(true)
bool(false)
