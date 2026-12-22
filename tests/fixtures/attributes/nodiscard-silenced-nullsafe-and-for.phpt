--TEST--
nodiscard-silenced-nullsafe-and-for
--FILE--
<?php
// A call behind `@` or `?->` and in the lists of a `for` is as unused as `f();`.
namespace N { #[\NoDiscard] function inns() { return 1; } }
namespace {
#[NoDiscard] function f(): int { return 1; }
class A { #[NoDiscard] function m() { return $this; } #[NoDiscard] static function s() { return 1; } function t() { @$this->m(); @self::s(); @static::s(); } }
$a = new A; $n = 'f'; $c = #[NoDiscard] fn() => 1;
set_error_handler(function ($level, $message) { echo ' WARN ', $message; });
$e = function ($l) { echo "\n$l:"; };
$e('@f'); @f();
$e('@later'); @later();
$e('@cond'); if (true) { #[NoDiscard] function cond() {} } @cond();
$e('@dyn'); @$n();
$e('@closure'); @$c();
$e('@method'); @$a->m();
$e('@static'); @A::s();
$e('@this'); $a->t();
$e('@nullsafe'); @$a?->m();
$e('@@f'); @@f();
$e('(@f)'); (@f());
$e('@cuf'); @call_user_func('f');
$e('cuf'); call_user_func('f');
$e('for @f'); for (@f(); false;);
$e('for @m'); for (@$a->m(); false;);
$e('for later'); for (later(); false;);
$e('for step'); for ($i = 0; f(), $i < 1; $i++, $a?->m());
$e('null'); $z = null; $z?->m();
$e('chain'); $a?->m()->m();
$e('used'); $x = @f(); $x = $a?->m(); true && f(); (void) @f(); (void) $a?->m(); if (@f()) {}
$e('@ns'); @N\inns();
$e('@builtin'); @(clone $a);
$e('nothing'); f();
#[NoDiscard] function later() { return 1; }
}
--EXPECTF--

@f: WARN The return value of function f() should either be used or intentionally ignored by casting it as (void)
@later: WARN The return value of function later() should either be used or intentionally ignored by casting it as (void)
@cond: WARN The return value of function cond() should either be used or intentionally ignored by casting it as (void)
@dyn: WARN The return value of function f() should either be used or intentionally ignored by casting it as (void)
@closure: WARN The return value of function {closure:%s:%d}() should either be used or intentionally ignored by casting it as (void)
@method: WARN The return value of method A::m() should either be used or intentionally ignored by casting it as (void)
@static: WARN The return value of method A::s() should either be used or intentionally ignored by casting it as (void)
@this: WARN The return value of method A::m() should either be used or intentionally ignored by casting it as (void) WARN The return value of method A::s() should either be used or intentionally ignored by casting it as (void) WARN The return value of method A::s() should either be used or intentionally ignored by casting it as (void)
@nullsafe: WARN The return value of method A::m() should either be used or intentionally ignored by casting it as (void)
@@f: WARN The return value of function f() should either be used or intentionally ignored by casting it as (void)
(@f): WARN The return value of function f() should either be used or intentionally ignored by casting it as (void)
@cuf: WARN The return value of function f() should either be used or intentionally ignored by casting it as (void)
cuf: WARN The return value of function f() should either be used or intentionally ignored by casting it as (void)
for @f: WARN The return value of function f() should either be used or intentionally ignored by casting it as (void)
for @m: WARN The return value of method A::m() should either be used or intentionally ignored by casting it as (void)
for later: WARN The return value of function later() should either be used or intentionally ignored by casting it as (void)
for step: WARN The return value of function f() should either be used or intentionally ignored by casting it as (void) WARN The return value of method A::m() should either be used or intentionally ignored by casting it as (void) WARN The return value of function f() should either be used or intentionally ignored by casting it as (void)
null:
chain: WARN The return value of method A::m() should either be used or intentionally ignored by casting it as (void)
used:
@ns: WARN The return value of function N\inns() should either be used or intentionally ignored by casting it as (void)
@builtin:
nothing: WARN The return value of function f() should either be used or intentionally ignored by casting it as (void)
