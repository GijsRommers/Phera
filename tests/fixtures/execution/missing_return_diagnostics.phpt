--TEST--
Typed fallthrough, closure scope, never and anonymous class return errors
--FILE--
<?php
function f(): never { $x = 1; }
class B {
    public function make() { return fn(): int => "x"; }
    public function fail(): never { $x = 1; }
    public function late() { return static fn(): static => new B; }
    public function noValue(): static {}
}
class C extends B {}
function wrong(): B { return new class {}; }
function noInt(): int {}
function wrong2(): int { return true ? new class extends C {} : 1; }
foreach (['f', [new B,'fail'], (new B)->make(), (new C)->late(), 'wrong', 'noInt', 'wrong2', [new C, 'noValue']] as $cb) {
    try { $cb(); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
}
function nullable(): ?int {}
function implicitMixed(): mixed {}
function explicitNull(): ?int {return null;}
foreach (['nullable', 'implicitMixed', 'explicitNull'] as $name) {
    try { var_dump($name()); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
}
--EXPECT--
f(): never-returning function must not implicitly return
B::fail(): never-returning method must not implicitly return
B::{closure:B::make():4}(): Return value must be of type int, string returned
B::{closure:B::late():6}(): Return value must be of type C, B returned
wrong(): Return value must be of type B, class@anonymous returned
noInt(): Return value must be of type int, none returned
wrong2(): Return value must be of type int, C@anonymous returned
B::noValue(): Return value must be of type C, none returned
nullable(): Return value must be of type ?int, none returned
implicitMixed(): Return value must be of type mixed, none returned
NULL
