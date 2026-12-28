--TEST--
unused-results-in-backtraces
--FILE--
<?php
// What leaves with an unused result, and who catches what its destructor does.
class D { function __construct(public $n, public $held = null) {} function __destruct() { $t = debug_backtrace(); echo "~$this->n"; foreach ($t as $f) echo ' ', $f['function'], '@', $f['line'] ?? '-'; echo "\n"; } }
class T extends D { function __destruct() { parent::__destruct(); throw new Exception("from $this->n"); } }
class P { private function __destruct() { echo "never\n"; } static function own() { $x = new D('own local'); return new P; } }
class Calls { function __destruct() { echo "~calls\n"; helper(); @helper(); echo "called\n"; } }
function helper() { $x = new D('helper local'); return new D('helper result'); }
function show($e) { while ($e) { echo '  ', get_class($e), ' ', $e->getMessage(), ' line ', $e->getLine(); foreach ($e->getTrace() as $f) echo ' ', $f['function'], '@', $f['line'] ?? '-'; echo "\n"; $e = $e->getPrevious(); } }
function attempt($f) { echo "$f\n"; try { $f(); echo "  went on\n"; } catch (Throwable $e) { show($e); } }
function own_catch() { $x = new D('local'); try { return new T('result'); } catch (Exception $e) { echo "wrong place\n"; } finally { echo "finally\n"; } }
function both() { $a = new T('a'); $b = new T('b'); return new T('result'); }
function calls_both() { try { both(); } catch (Exception $e) { show($e); return; } echo "wrong\n"; }
function calls_none() { $z = new D('of the caller'); both(); echo "wrong\n"; }
function private_one() { $x = new D('local'); return new P; }
function calls_private() { private_one(); }
function calls_own() { P::own(); }
function through_calls() { $x = new D('local'); return new Calls; }
function calls_calls() { through_calls(); }
function in_loop() { foreach ([new D('iterated'), new D('second')] as $v) { $v = null; return new D('from the loop'); } }
function calls_loop() { in_loop(); @in_loop(); }
function in_generator_loop() { foreach ((function () { try { $x = new D('in the generator'); yield 1; } finally { echo "closed\n"; } })() as $v) { return new D('beside a generator'); } }
function calls_generator_loop() { in_generator_loop(); }
function returns_generator() { $x = new D('local'); $g = (function () { try { $y = new D('of the generator'); yield 1; } finally { echo "closed\n"; } })(); $g->current(); $l = [$g]; $g = null; return $l[0]; }
function calls_returns_generator() { returns_generator(); }
function returns_fresh_generator() { $x = new D('local'); return (function () { try { yield new D('never made'); } finally { echo "not run\n"; } })(); }
function calls_fresh() { returns_fresh_generator(); }
function checked(): D|int { $x = new D('local'); return new D('checked'); }
function text(): string { $x = new D('local'); return new class { function __toString() { echo "text\n"; return 'text'; } function __destruct() { echo "~text\n"; } }; }
function calls_checked() { checked(); text(); }
function &reference() { $x = new D('local'); return new D('no reference'); }
function calls_reference() { @reference(); }
function finally_replaces() { $x = new D('local'); try { return new D('first'); } finally { return new D('second'); } }
function finally_local() { $a = new D('a'); $r = new D('returned variable'); $z = new D('z'); try { return $r; } finally { $r = 1; echo "f\n"; } }
function nested() { try { try { return new D('nested'); } finally { echo "inner\n"; } } finally { $z = new D('of the finally'); echo "outer\n"; } }
function calls_finally() { finally_replaces(); @finally_replaces(); finally_local(); nested(); @nested(); }
class M {
    function __call($n, $a) { $x = new D('local'); return new D("result of $n"); }
    static function __callStatic($n, $a) { $x = new D('local'); return new D("static $n"); }
    function __get($n) { $x = new D('local'); return new D("get $n"); }
    function __set($n, $v) { $x = new D('local'); return new D("set $n"); }
    function __construct($d = 0) { if ($d) { $x = new D('local'); return new D('of the constructor'); } }
    function __invoke() { $x = new D('local'); return new D('invoked'); }
    function many(...$all) { $x = new D('local'); return new D('of many'); }
    function chain() { $x = new D('local'); return $this; }
}
function calls_magic() { $m = new M; $m->some(1); @$m->some(1); M::other(); $m->x; $m->x = 1; new M(1); $m(); @$m(); $m->many(new D('one'), new D('two')); @$m->many(new D('three')); (new M)->chain()->many(); (new M)->chain(); }
function deep($n) { $x = new D("level $n"); if ($n) { deep($n - 1); } return new D("deep $n"); }
function calls_deep() { deep(2); }
function buffers() { ob_start(); helper(); $s = ob_get_clean(); echo strlen($s), "\n"; ob_start(fn($b) => strtoupper($b)); helper(); ob_end_flush(); }
function natives() { array_map('helper', []); usort($GLOBALS['list'], function ($a, $b) { helper(); return $a <=> $b; }); array_walk($GLOBALS['list'], function () { helper(); }); iterator_apply(new ArrayIterator([1]), function () { helper(); return true; }); }
function fibers() { $f = new Fiber(function () { helper(); Fiber::suspend(1); $x = new D('fiber local'); (function () { $y = new D('inside'); return new class { function __destruct() { echo "suspends\n"; Fiber::suspend(2); echo "resumed\n"; } }; })(); return 3; }); $f->start(); echo $f->resume(), "\n"; $f->resume(); echo $f->getReturn(), "\n"; }
function generators() { $g = (function () { helper(); yield 1; @helper(); $x = new D('of the generator'); return new D('generator result'); })(); foreach ($g as $v) echo "$v\n"; }
function keeps() { $x = new D('local'); return new class { public $n = 'kept'; function __destruct() { echo "stored\n"; $GLOBALS['kept'] = $this; } }; }
function calls_keeps() { keeps(); echo $GLOBALS['kept']->n, "\n"; keeps(); unset($GLOBALS['kept']); }
function handler() { set_error_handler(function ($no, $message) { echo "handler: $message\n"; return true; }); undefined_one(); @undefined_one(); restore_error_handler(); }
function undefined_one() { $x = new D('local'); return new D($nothing ?? $missing); }
function hot() { $sum = 0; for ($i = 0; $i < 30000; $i++) { $sum += work($i); } echo $sum, ' ', Count::$n, ' ', Count::$where, "\n"; }
class Count { static $n = 0; static $where = ''; function __destruct() { self::$n++; if (self::$n % 4000 == 0) self::$where .= debug_backtrace()[1]['function'] . ' '; } }
function made($i) { $l = [$i]; if ($i % 3) { return new Count; } return $l; }
function made_finally($i) { try { return new Count; } finally { $i++; } }
function work($i) { made($i); @made($i); made_finally($i); return $i & 1; }
$list = [2, 1]; $guard = new D('guard');
foreach (['own_catch', 'calls_both', 'calls_none', 'calls_private', 'calls_own', 'calls_calls', 'calls_loop', 'calls_generator_loop', 'calls_returns_generator', 'calls_fresh', 'calls_checked', 'calls_reference', 'calls_finally', 'calls_magic', 'calls_deep', 'buffers', 'natives', 'fibers', 'generators', 'calls_keeps', 'handler', 'hot'] as $f) attempt($f);
echo "end\n";
--EXPECT--
own_catch
finally
~result __destruct@4 __destruct@10 own_catch@9 attempt@63
~local __destruct@9 attempt@63
  Exception from result line 4 __destruct@10 own_catch@9 attempt@63
calls_both
~result __destruct@4 __destruct@11 both@12 calls_both@9 attempt@63
~a __destruct@4 __destruct@12 calls_both@9 attempt@63
~b __destruct@4 __destruct@12 calls_both@9 attempt@63
  Exception from b line 4 __destruct@12 calls_both@9 attempt@63
  Exception from a line 4 __destruct@12 calls_both@9 attempt@63
  Exception from result line 4 __destruct@11 both@12 calls_both@9 attempt@63
  went on
calls_none
~result __destruct@4 __destruct@11 both@13 calls_none@9 attempt@63
~a __destruct@4 __destruct@13 calls_none@9 attempt@63
~b __destruct@4 __destruct@13 calls_none@9 attempt@63
~of the caller __destruct@9 attempt@63
  Exception from b line 4 __destruct@13 calls_none@9 attempt@63
  Exception from a line 4 __destruct@13 calls_none@9 attempt@63
  Exception from result line 4 __destruct@11 both@13 calls_none@9 attempt@63
calls_private
~local __destruct@15 calls_private@9 attempt@63
  Error Call to private P::__destruct() from global scope line 14 private_one@15 calls_private@9 attempt@63
calls_own
never
~own local __destruct@16 calls_own@9 attempt@63
  went on
calls_calls
~calls
~helper result __destruct@7 helper@6 __destruct@17 through_calls@18 calls_calls@9 attempt@63
~helper local __destruct@6 __destruct@17 through_calls@18 calls_calls@9 attempt@63
~helper result __destruct@7 helper@6 __destruct@17 through_calls@18 calls_calls@9 attempt@63
~helper local __destruct@6 __destruct@17 through_calls@18 calls_calls@9 attempt@63
called
~local __destruct@18 calls_calls@9 attempt@63
  went on
calls_loop
~iterated __destruct@19 in_loop@20 calls_loop@9 attempt@63
~second __destruct@19 in_loop@20 calls_loop@9 attempt@63
~from the loop __destruct@19 in_loop@20 calls_loop@9 attempt@63
~iterated __destruct@19 in_loop@20 calls_loop@9 attempt@63
~second __destruct@19 in_loop@20 calls_loop@9 attempt@63
~from the loop __destruct@19 in_loop@20 calls_loop@9 attempt@63
  went on
calls_generator_loop
closed
~in the generator __destruct@21 in_generator_loop@22 calls_generator_loop@9 attempt@63
~beside a generator __destruct@21 in_generator_loop@22 calls_generator_loop@9 attempt@63
  went on
calls_returns_generator
~local __destruct@24 calls_returns_generator@9 attempt@63
closed
~of the generator __destruct@24 calls_returns_generator@9 attempt@63
  went on
calls_fresh
~local __destruct@26 calls_fresh@9 attempt@63
  went on
calls_checked
~checked __destruct@27 checked@29 calls_checked@9 attempt@63
~local __destruct@29 calls_checked@9 attempt@63
text
~text
~local __destruct@29 calls_checked@9 attempt@63
  went on
calls_reference
~no reference __destruct@30 reference@31 calls_reference@9 attempt@63
~local __destruct@31 calls_reference@9 attempt@63
  went on
calls_finally
~first __destruct@32 finally_replaces@35 calls_finally@9 attempt@63
~second __destruct@32 finally_replaces@35 calls_finally@9 attempt@63
~local __destruct@35 calls_finally@9 attempt@63
~first __destruct@32 finally_replaces@35 calls_finally@9 attempt@63
~second __destruct@32 finally_replaces@35 calls_finally@9 attempt@63
~local __destruct@35 calls_finally@9 attempt@63
f
~returned variable __destruct@33 finally_local@35 calls_finally@9 attempt@63
~a __destruct@35 calls_finally@9 attempt@63
~z __destruct@35 calls_finally@9 attempt@63
inner
outer
~nested __destruct@34 nested@35 calls_finally@9 attempt@63
~of the finally __destruct@35 calls_finally@9 attempt@63
inner
outer
~nested __destruct@34 nested@35 calls_finally@9 attempt@63
~of the finally __destruct@35 calls_finally@9 attempt@63
  went on
calls_magic
~result of some __destruct@37 __call@46 calls_magic@9 attempt@63
~local __destruct@46 calls_magic@9 attempt@63
~result of some __destruct@37 __call@46 calls_magic@9 attempt@63
~local __destruct@46 calls_magic@9 attempt@63
~static other __destruct@38 __callStatic@46 calls_magic@9 attempt@63
~local __destruct@46 calls_magic@9 attempt@63
~local __destruct@46 calls_magic@9 attempt@63
~get x __destruct@46 calls_magic@9 attempt@63
~local __destruct@46 calls_magic@9 attempt@63
~set x __destruct@46 calls_magic@9 attempt@63
~of the constructor __destruct@41 __construct@46 calls_magic@9 attempt@63
~local __destruct@46 calls_magic@9 attempt@63
~invoked __destruct@42 __invoke@46 calls_magic@9 attempt@63
~local __destruct@46 calls_magic@9 attempt@63
~invoked __destruct@42 __invoke@46 calls_magic@9 attempt@63
~local __destruct@46 calls_magic@9 attempt@63
~of many __destruct@43 many@46 calls_magic@9 attempt@63
~local __destruct@46 calls_magic@9 attempt@63
~one __destruct@46 calls_magic@9 attempt@63
~two __destruct@46 calls_magic@9 attempt@63
~of many __destruct@43 many@46 calls_magic@9 attempt@63
~local __destruct@46 calls_magic@9 attempt@63
~three __destruct@46 calls_magic@9 attempt@63
~local __destruct@46 calls_magic@9 attempt@63
~of many __destruct@43 many@46 calls_magic@9 attempt@63
~local __destruct@46 calls_magic@9 attempt@63
~local __destruct@46 calls_magic@9 attempt@63
  went on
calls_deep
~deep 0 __destruct@47 deep@47 deep@47 deep@48 calls_deep@9 attempt@63
~level 0 __destruct@47 deep@47 deep@48 calls_deep@9 attempt@63
~deep 1 __destruct@47 deep@47 deep@48 calls_deep@9 attempt@63
~level 1 __destruct@47 deep@48 calls_deep@9 attempt@63
~deep 2 __destruct@47 deep@48 calls_deep@9 attempt@63
~level 2 __destruct@48 calls_deep@9 attempt@63
  went on
buffers
108
~HELPER RESULT __DESTRUCT@7 HELPER@49 BUFFERS@9 ATTEMPT@63
~HELPER LOCAL __DESTRUCT@49 BUFFERS@9 ATTEMPT@63
  went on
natives
~helper result __destruct@7 helper@50 {closure:natives():50}@- usort@50 natives@9 attempt@63
~helper local __destruct@50 {closure:natives():50}@- usort@50 natives@9 attempt@63
~helper result __destruct@7 helper@50 {closure:natives():50}@- array_walk@50 natives@9 attempt@63
~helper local __destruct@50 {closure:natives():50}@- array_walk@50 natives@9 attempt@63
~helper result __destruct@7 helper@50 {closure:natives():50}@- array_walk@50 natives@9 attempt@63
~helper local __destruct@50 {closure:natives():50}@- array_walk@50 natives@9 attempt@63
~helper result __destruct@7 helper@50 {closure:natives():50}@- iterator_apply@50 natives@9 attempt@63
~helper local __destruct@50 {closure:natives():50}@- iterator_apply@50 natives@9 attempt@63
  went on
fibers
~helper result __destruct@7 helper@51 {closure:fibers():51}@- start@51 fibers@9 attempt@63
~helper local __destruct@51 {closure:fibers():51}@- start@51 fibers@9 attempt@63
suspends
2
resumed
~inside __destruct@51 {closure:fibers():51}@- resume@51 fibers@9 attempt@63
~fiber local __destruct@- resume@51 fibers@9 attempt@63
3
  went on
generators
~helper result __destruct@7 helper@52 {closure:generators():52}@52 generators@9 attempt@63
~helper local __destruct@52 {closure:generators():52}@52 generators@9 attempt@63
1
~helper result __destruct@7 helper@52 {closure:generators():52}@52 generators@9 attempt@63
~helper local __destruct@52 {closure:generators():52}@52 generators@9 attempt@63
~of the generator __destruct@52 generators@9 attempt@63
~generator result __destruct@9 attempt@63
  went on
calls_keeps
stored
~local __destruct@54 calls_keeps@9 attempt@63
kept
stored
~local __destruct@54 calls_keeps@9 attempt@63
  went on
handler
handler: Undefined variable $missing
~ __destruct@56 undefined_one@55 handler@9 attempt@63
~local __destruct@55 handler@9 attempt@63
handler: Undefined variable $missing
~ __destruct@56 undefined_one@55 handler@9 attempt@63
~local __destruct@55 handler@9 attempt@63
  went on
hot
15000 70000 made made made made made_finally made_finally made_finally made made made made made_finally made_finally made_finally made made made 
  went on
end
~guard __destruct@-
