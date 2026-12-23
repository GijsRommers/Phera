--TEST--
The caller's strict_types applies to a constant default
--FILE--
<?php
declare(strict_types=1);
// The default of a parameter is checked with the caller's strict_types.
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
TypeError: i(): Argument #1 ($a) must be of type int, string given, called in %s on line 13 @here:6
#0 %s(13): i()
#1 %s(11): {closure:%s:13}()
#2 %s(13): {closure:%s:11}('i', Object(Closure))
#3 {main}
== cuf i
TypeError: i(): Argument #1 ($a) must be of type int, string given, called in %s on line 11 @here:6
#0 %s(11): i()
#1 %s(13): {closure:%s:11}('cuf i', 'i')
#2 {main}
== i2
TypeError: i2(): Argument #1 ($a) must be of type int, float given, called in %s on line 13 @here:6
#0 %s(13): i2()
#1 %s(11): {closure:%s:13}()
#2 %s(13): {closure:%s:11}('i2', Object(Closure))
#3 {main}
== cuf i2
TypeError: i2(): Argument #1 ($a) must be of type int, float given, called in %s on line 11 @here:6
#0 %s(11): i2()
#1 %s(13): {closure:%s:11}('cuf i2', 'i2')
#2 {main}
== i3
TypeError: i3(): Argument #1 ($a) must be of type int, float given, called in %s on line 13 @here:6
#0 %s(13): i3()
#1 %s(11): {closure:%s:13}()
#2 %s(13): {closure:%s:11}('i3', Object(Closure))
#3 {main}
== cuf i3
TypeError: i3(): Argument #1 ($a) must be of type int, float given, called in %s on line 11 @here:6
#0 %s(11): i3()
#1 %s(13): {closure:%s:11}('cuf i3', 'i3')
#2 {main}
== s
TypeError: s(): Argument #1 ($a) must be of type string, int given, called in %s on line 13 @here:6
#0 %s(13): s()
#1 %s(11): {closure:%s:13}()
#2 %s(13): {closure:%s:11}('s', Object(Closure))
#3 {main}
== cuf s
TypeError: s(): Argument #1 ($a) must be of type string, int given, called in %s on line 11 @here:6
#0 %s(11): s()
#1 %s(13): {closure:%s:11}('cuf s', 's')
#2 {main}
== n
TypeError: n(): Argument #1 ($a) must be of type int, null given, called in %s on line 13 @here:7
#0 %s(13): n()
#1 %s(11): {closure:%s:13}()
#2 %s(13): {closure:%s:11}('n', Object(Closure))
#3 {main}
== cuf n
TypeError: n(): Argument #1 ($a) must be of type int, null given, called in %s on line 11 @here:7
#0 %s(11): n()
#1 %s(13): {closure:%s:11}('cuf n', 'n')
#2 {main}
== b
TypeError: b(): Argument #1 ($a) must be of type bool, int given, called in %s on line 13 @here:7
#0 %s(13): b()
#1 %s(11): {closure:%s:13}()
#2 %s(13): {closure:%s:11}('b', Object(Closure))
#3 {main}
== cuf b
TypeError: b(): Argument #1 ($a) must be of type bool, int given, called in %s on line 11 @here:7
#0 %s(11): b()
#1 %s(13): {closure:%s:11}('cuf b', 'b')
#2 {main}
== fl
float(7)
== cuf fl
float(7)
== ib
TypeError: ib(): Argument #1 ($a) must be of type int, true given, called in %s on line 13 @here:7
#0 %s(13): ib()
#1 %s(11): {closure:%s:13}()
#2 %s(13): {closure:%s:11}('ib', Object(Closure))
#3 {main}
== cuf ib
TypeError: ib(): Argument #1 ($a) must be of type int, true given, called in %s on line 11 @here:7
#0 %s(11): ib()
#1 %s(13): {closure:%s:11}('cuf ib', 'ib')
#2 {main}
== u
TypeError: u(): Argument #1 ($a) must be of type string|int, float given, called in %s on line 13 @here:8
#0 %s(13): u()
#1 %s(11): {closure:%s:13}()
#2 %s(13): {closure:%s:11}('u', Object(Closure))
#3 {main}
== cuf u
TypeError: u(): Argument #1 ($a) must be of type string|int, float given, called in %s on line 11 @here:8
#0 %s(11): u()
#1 %s(13): {closure:%s:11}('cuf u', 'u')
#2 {main}
== cl
TypeError: cl(): Argument #1 ($a) must be of type St, int given, called in %s on line 13 @here:8
#0 %s(13): cl()
#1 %s(11): {closure:%s:13}()
#2 %s(13): {closure:%s:11}('cl', Object(Closure))
#3 {main}
== cuf cl
TypeError: cl(): Argument #1 ($a) must be of type St, int given, called in %s on line 11 @here:8
#0 %s(11): cl()
#1 %s(13): {closure:%s:11}('cuf cl', 'cl')
#2 {main}
== ca
TypeError: ca(): Argument #1 ($a) must be of type callable, string given, called in %s on line 13 @here:8
#0 %s(13): ca()
#1 %s(11): {closure:%s:13}()
#2 %s(13): {closure:%s:11}('ca', Object(Closure))
#3 {main}
== cuf ca
TypeError: ca(): Argument #1 ($a) must be of type callable, string given, called in %s on line 11 @here:8
#0 %s(11): ca()
#1 %s(13): {closure:%s:11}('cuf ca', 'ca')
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
TypeError: en(): Argument #1 ($a) must be of type ?int, string given, called in %s on line 13 @here:9
#0 %s(13): en()
#1 %s(11): {closure:%s:13}()
#2 %s(13): {closure:%s:11}('en', Object(Closure))
#3 {main}
== cuf en
TypeError: en(): Argument #1 ($a) must be of type ?int, string given, called in %s on line 11 @here:9
#0 %s(11): en()
#1 %s(13): {closure:%s:11}('cuf en', 'en')
#2 {main}
== sw
TypeError: sw(): Argument #1 ($s) must be of type string, St given, called in %s on line 13 @here:9
#0 %s(13): sw()
#1 %s(11): {closure:%s:13}()
#2 %s(13): {closure:%s:11}('sw', Object(Closure))
#3 {main}
== cuf sw
TypeError: sw(): Argument #1 ($s) must be of type string, St given, called in %s on line 11 @here:9
#0 %s(11): sw()
#1 %s(13): {closure:%s:11}('cuf sw', 'sw')
#2 {main}
== two
TypeError: two(): Argument #3 ($z) must be of type int, string given, called in %s on line 14 @here:9
#0 %s(14): two(1)
#1 %s(11): {closure:%s:14}()
#2 %s(14): {closure:%s:11}('two', Object(Closure))
#3 {main}
== two named
TypeError: two(): Argument #3 ($z) must be of type int, string given, called in %s on line 14 @here:9
#0 %s(14): two(1, 'z')
#1 %s(11): {closure:%s:14}()
#2 %s(14): {closure:%s:11}('two named', Object(Closure))
#3 {main}
== BB
TypeError: AA::m(): Argument #1 ($x) must be of type AA, int given, called in %s on line 15 @here:10
#0 %s(15): AA->m()
#1 %s(11): {closure:%s:15}()
#2 %s(15): {closure:%s:11}('BB', Object(Closure))
#3 {main}
== BB
TypeError: AA::sm(): Argument #1 ($x) must be of type AA|int, array given, called in %s on line 15 @here:10
#0 %s(15): AA::sm()
#1 %s(11): {closure:%s:15}()
#2 %s(15): {closure:%s:11}('BB', Object(Closure))
#3 {main}
== map
TypeError: two(): Argument #3 ($z) must be of type int, string given @here:9
#0 [internal function]: two(1)
#1 %s(16): array_map('two', Array)
#2 %s(11): {closure:%s:16}()
#3 %s(16): {closure:%s:11}('map', Object(Closure))
#4 {main}
== usort
TypeError: {closure:{closure:%s:16}:16}(): Argument #3 ($c) must be of type int, string given @here:16
#0 [internal function]: {closure:{closure:%s:16}:16}(2, 1)
#1 %s(16): usort(Array, Object(Closure))
#2 %s(11): {closure:%s:16}()
#3 %s(16): {closure:%s:11}('usort', Object(Closure))
#4 {main}
== gen
TypeError: {closure:{closure:%s:17}:17}(): Argument #1 ($q) must be of type int, string given, called in %s on line 17 @here:17
#0 %s(17): {closure:{closure:%s:17}:17}()
#1 %s(11): {closure:%s:17}()
#2 %s(17): {closure:%s:11}('gen', Object(Closure))
#3 {main}
== anon
TypeError: class@anonymous(): Argument #1 ($q) must be of type int, string given, called in %s on line 18 @here:18
#0 %s(18): class@anonymous->__construct()
#1 %s(11): {closure:%s:18}()
#2 %s(18): {closure:%s:11}('anon', Object(Closure))
#3 {main}
== mg
TypeError: i4(): Argument #1 ($p) must be of type int, string given, called in %s on line 19 @here:19
#0 %s(19): i4()
#1 %s(19): Ma->__call('zz', Array)
#2 %s(11): {closure:%s:19}()
#3 %s(19): {closure:%s:11}('mg', Object(Closure))
#4 {main}
== hk
TypeError: i4(): Argument #1 ($p) must be of type int, string given, called in %s on line 19 @here:19
#0 %s(19): i4()
#1 %s(19): Ma->$h::get()
#2 %s(11): {closure:%s:19}()
#3 %s(19): {closure:%s:11}('hk', Object(Closure))
#4 {main}
== bound
TypeError: {closure:{closure:%s:20}:20}(): Argument #1 ($z) must be of type int, string given, called in %s on line 20 @here:20
#0 %s(20): {closure:{closure:%s:20}:20}()
#1 %s(11): {closure:%s:20}()
#2 %s(20): {closure:%s:11}('bound', Object(Closure))
#3 {main}
== fcc i
TypeError: i(): Argument #1 ($a) must be of type int, string given, called in %s on line 21 @here:6
#0 %s(21): i()
#1 %s(11): {closure:%s:21}()
#2 %s(21): {closure:%s:11}('fcc i', Object(Closure))
#3 {main}
== fcc
TypeError: n(): Argument #1 ($a) must be of type int, null given, called in %s on line 11 @here:7
#0 %s(11): n()
#1 %s(21): {closure:%s:11}('fcc', Object(Closure))
#2 {main}
