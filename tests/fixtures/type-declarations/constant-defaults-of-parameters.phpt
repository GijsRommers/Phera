--TEST--
The value of a constant default is checked as an argument
--FILE--
<?php
// The default of a parameter is checked as an argument the caller passed is.
const S5='5', SA='abc', N=null, F15=1.5, F2=2.0, I7=7, T=true, ARR=[1];
class St { function __toString() { return 'st'; } }
function i(int $a = S5) { var_dump($a); } function i2(int $a = F15) { var_dump($a); } function i3(int $a = F2) { var_dump($a); } function s(string $a = I7) { var_dump($a); }
function n(int $a = N) { var_dump($a); } function b(bool $a = I7) { var_dump($a); } function fl(float $a = I7) { var_dump($a); } function ib(int $a = T) { var_dump($a); }
function u(int|string $a = F15) { var_dump($a); } function cl(St $a = I7) { var_dump($a); } function ca(callable $a = SA) { var_dump($a); } function it(iterable $a = ARR) { var_dump($a); }
function two(int $x, string $y = 'q', int $z = SA) { var_dump($x); } function en(?int $a = SA) {} function sw(string $s = new St) { var_dump($s); }
abstract class AA { function m(self $x = I7) {} static function sm(self|int $x = ARR) {} } class BB extends AA {}
$run = function(string $n, callable $c) { echo "== $n\n"; try { $c(); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), ' @', ($e->getFile() === __FILE__ ? 'here' : 'elsewhere'), ':', $e->getLine(), "\n", $e->getTraceAsString(), "\n"; } };
set_error_handler(function($no, $m, $f, $l) { echo "[$m:$l]\n"; return true; });
foreach (['i','i2','i3','s','n','b','fl','ib','u','cl','ca','it','en','sw'] as $f) { $run($f, fn() => $f()); $run("cuf $f", $f); }
$run('two', fn() => two(1)); $run('two named', fn() => two(x: 1, y: 'z'));
$run('BB', fn() => (new BB)->m()); $run('BB', fn() => BB::sm());
$run('map', fn() => array_map('two', [1])); $run('usort', function() { $a=[2,1]; usort($a, function($a, $b, int $c = SA) { return 0; }); });
$run('gen', function() { $g = (function(int $q = SA) { yield 1; }); $g(); });
$run('anon', fn() => new class { function __construct(int $q = SA) {} });
class Ma { function __call($n, $a) { return i4(); } public int $h { get { return i4(); } } } function i4(int $p = SA) {} $run('mg', fn() => (new Ma)->zz()); $run('hk', fn() => (new Ma)->h);
$run('bound', fn() => Closure::bind(function(int $z = SA) {}, null)());
$run('fcc i', fn() => i(...)()); $run('fcc', n(...));
?>
--EXPECTF--
== i
int(5)
== cuf i
int(5)
== i2
[Implicit conversion from float 1.5 to int loses precision:5]
int(1)
== cuf i2
[Implicit conversion from float 1.5 to int loses precision:5]
int(1)
== i3
int(2)
== cuf i3
int(2)
== s
string(1) "7"
== cuf s
string(1) "7"
== n
TypeError: n(): Argument #1 ($a) must be of type int, null given, called in %s on line 12 @here:6
#0 %s(12): n()
#1 %s(10): {closure:%s:12}()
#2 %s(12): {closure:%s:10}('n', Object(Closure))
#3 {main}
== cuf n
TypeError: n(): Argument #1 ($a) must be of type int, null given, called in %s on line 10 @here:6
#0 %s(10): n()
#1 %s(12): {closure:%s:10}('cuf n', 'n')
#2 {main}
== b
bool(true)
== cuf b
bool(true)
== fl
float(7)
== cuf fl
float(7)
== ib
int(1)
== cuf ib
int(1)
== u
[Implicit conversion from float 1.5 to int loses precision:7]
int(1)
== cuf u
[Implicit conversion from float 1.5 to int loses precision:7]
int(1)
== cl
TypeError: cl(): Argument #1 ($a) must be of type St, int given, called in %s on line 12 @here:7
#0 %s(12): cl()
#1 %s(10): {closure:%s:12}()
#2 %s(12): {closure:%s:10}('cl', Object(Closure))
#3 {main}
== cuf cl
TypeError: cl(): Argument #1 ($a) must be of type St, int given, called in %s on line 10 @here:7
#0 %s(10): cl()
#1 %s(12): {closure:%s:10}('cuf cl', 'cl')
#2 {main}
== ca
TypeError: ca(): Argument #1 ($a) must be of type callable, string given, called in %s on line 12 @here:7
#0 %s(12): ca()
#1 %s(10): {closure:%s:12}()
#2 %s(12): {closure:%s:10}('ca', Object(Closure))
#3 {main}
== cuf ca
TypeError: ca(): Argument #1 ($a) must be of type callable, string given, called in %s on line 10 @here:7
#0 %s(10): ca()
#1 %s(12): {closure:%s:10}('cuf ca', 'ca')
#2 {main}
== it
array(1) {
  [0]=>
  int(1)
}
== cuf it
array(1) {
  [0]=>
  int(1)
}
== en
TypeError: en(): Argument #1 ($a) must be of type ?int, string given, called in %s on line 12 @here:8
#0 %s(12): en()
#1 %s(10): {closure:%s:12}()
#2 %s(12): {closure:%s:10}('en', Object(Closure))
#3 {main}
== cuf en
TypeError: en(): Argument #1 ($a) must be of type ?int, string given, called in %s on line 10 @here:8
#0 %s(10): en()
#1 %s(12): {closure:%s:10}('cuf en', 'en')
#2 {main}
== sw
string(2) "st"
== cuf sw
string(2) "st"
== two
TypeError: two(): Argument #3 ($z) must be of type int, string given, called in %s on line 13 @here:8
#0 %s(13): two(1)
#1 %s(10): {closure:%s:13}()
#2 %s(13): {closure:%s:10}('two', Object(Closure))
#3 {main}
== two named
TypeError: two(): Argument #3 ($z) must be of type int, string given, called in %s on line 13 @here:8
#0 %s(13): two(1, 'z')
#1 %s(10): {closure:%s:13}()
#2 %s(13): {closure:%s:10}('two named', Object(Closure))
#3 {main}
== BB
TypeError: AA::m(): Argument #1 ($x) must be of type AA, int given, called in %s on line 14 @here:9
#0 %s(14): AA->m()
#1 %s(10): {closure:%s:14}()
#2 %s(14): {closure:%s:10}('BB', Object(Closure))
#3 {main}
== BB
TypeError: AA::sm(): Argument #1 ($x) must be of type AA|int, array given, called in %s on line 14 @here:9
#0 %s(14): AA::sm()
#1 %s(10): {closure:%s:14}()
#2 %s(14): {closure:%s:10}('BB', Object(Closure))
#3 {main}
== map
TypeError: two(): Argument #3 ($z) must be of type int, string given @here:8
#0 [internal function]: two(1)
#1 %s(15): array_map('two', Array)
#2 %s(10): {closure:%s:15}()
#3 %s(15): {closure:%s:10}('map', Object(Closure))
#4 {main}
== usort
TypeError: {closure:{closure:%s:15}:15}(): Argument #3 ($c) must be of type int, string given @here:15
#0 [internal function]: {closure:{closure:%s:15}:15}(2, 1)
#1 %s(15): usort(Array, Object(Closure))
#2 %s(10): {closure:%s:15}()
#3 %s(15): {closure:%s:10}('usort', Object(Closure))
#4 {main}
== gen
TypeError: {closure:{closure:%s:16}:16}(): Argument #1 ($q) must be of type int, string given, called in %s on line 16 @here:16
#0 %s(16): {closure:{closure:%s:16}:16}()
#1 %s(10): {closure:%s:16}()
#2 %s(16): {closure:%s:10}('gen', Object(Closure))
#3 {main}
== anon
TypeError: class@anonymous(): Argument #1 ($q) must be of type int, string given, called in %s on line 17 @here:17
#0 %s(17): class@anonymous->__construct()
#1 %s(10): {closure:%s:17}()
#2 %s(17): {closure:%s:10}('anon', Object(Closure))
#3 {main}
== mg
TypeError: i4(): Argument #1 ($p) must be of type int, string given, called in %s on line 18 @here:18
#0 %s(18): i4()
#1 %s(18): Ma->__call('zz', Array)
#2 %s(10): {closure:%s:18}()
#3 %s(18): {closure:%s:10}('mg', Object(Closure))
#4 {main}
== hk
TypeError: i4(): Argument #1 ($p) must be of type int, string given, called in %s on line 18 @here:18
#0 %s(18): i4()
#1 %s(18): Ma->$h::get()
#2 %s(10): {closure:%s:18}()
#3 %s(18): {closure:%s:10}('hk', Object(Closure))
#4 {main}
== bound
TypeError: {closure:{closure:%s:19}:19}(): Argument #1 ($z) must be of type int, string given, called in %s on line 19 @here:19
#0 %s(19): {closure:{closure:%s:19}:19}()
#1 %s(10): {closure:%s:19}()
#2 %s(19): {closure:%s:10}('bound', Object(Closure))
#3 {main}
== fcc i
int(5)
== fcc
TypeError: n(): Argument #1 ($a) must be of type int, null given, called in %s on line 10 @here:6
#0 %s(10): n()
#1 %s(20): {closure:%s:10}('fcc', Object(Closure))
#2 {main}
