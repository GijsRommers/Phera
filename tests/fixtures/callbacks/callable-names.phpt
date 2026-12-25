--TEST--
Every way to name a callable finds or refuses it as PHP does
--FILE--
<?php
ob_start(fn($text) => str_replace([__FILE__, __DIR__ . '/'], ['FILE', ''], $text));
set_error_handler(function ($n, $m) { echo "[$m]"; return true; });
trait T { static function s($x = 0) { return "s$x"; } static function __callStatic($n, $a) { return $n; } }
class UseT { use T; }
function attempt($l, $f) { try { echo $l, ': ', json_encode($f()), "\n"; } catch (Throwable $e) { echo $l, ': ', get_class($e), ' ', $e->getMessage(), "\n"; } }
attempt('cuf string', fn() => call_user_func('T::s', 1));
attempt('cuf array', fn() => call_user_func(['T', 's'], 1));
attempt('direct', fn() => T::s(1));
attempt('variable', function () { $f = 'T::s'; return $f(1); });
attempt('variable array', function () { $f = ['T', 's']; return $f(1); });
attempt('map', fn() => array_map('T::s', [1, 2]));
attempt('map array', fn() => array_map(['T', 's'], [1, 2]));
attempt('usort', function () { $a = [2, 1]; usort($a, 'T::s'); return $a; });
attempt('fcc', fn() => (T::s(...))(1));
attempt('fromCallable', fn() => (Closure::fromCallable('T::s'))(1));
attempt('fromCallable array', fn() => (Closure::fromCallable(['T', 's']))(1));
attempt('is_callable', fn() => is_callable('T::s'));
attempt('magic', fn() => call_user_func('T::other'));
attempt('magic direct', fn() => T::other());
attempt('typed', fn() => (function (callable $c) { return $c(1); })('T::s'));
attempt('using', fn() => [call_user_func('UseT::s', 1), UseT::s(2)]);
attempt('variable in callback', fn() => array_map(function ($x) { $f = 'T::s'; return $f($x); }, [1]));
attempt('reflection', fn() => (new ReflectionMethod('T', 's'))->invoke(null, 3));
class P { function m() { return 'P'; } static function st() { return static::class; } }
class C extends P { function m() { return 'C'; } function t($n) { return call_user_func([$this, $n]); } static function u($n) { return call_user_func([static::class, $n]); } function is($n) { return is_callable([$this, $n]); } function map($n) { return array_map([$this, $n], [1]); } function v($n) { $f = [$this, $n]; return $f(); } }
class Lone { function m() {} function t($n) { return call_user_func([$this, $n]); } function is($n) { return is_callable([$this, $n]); } }
foreach (['parent::m', 'self::m', 'static::m', 'P::m', 'C::m', 'Lone::m', 'Nope::m', 'parent::none', 'parent::st', 'PARENT::m', '::m', 'parent::', 'a::b::c'] as $n) {
 attempt("C $n", fn() => (new C)->t($n)); attempt("C is $n", fn() => (new C)->is($n)); attempt("C static $n", fn() => C::u($n)); attempt("C map $n", fn() => (new C)->map($n)); attempt("C call $n", fn() => (new C)->v($n));
 attempt("Lone $n", fn() => (new Lone)->t($n)); attempt("Lone is $n", fn() => (new Lone)->is($n)); attempt("outside $n", fn() => call_user_func(['Lone', $n]));
}
attempt('string parent', fn() => call_user_func('parent::m'));
attempt('string self', fn() => array_map('self::m', [1]));
class Q { function a() { return call_user_func('parent::m'); } function b() { return call_user_func('self::c'); } function c() { return 'c'; } }
attempt('Q parent', fn() => (new Q)->a()); attempt('Q self', fn() => (new Q)->b());
--EXPECT--
cuf string: "s1"
cuf array: "s1"
direct: [Calling static trait method T::s is deprecated, it should only be called on a class using the trait]"s1"
variable: [Calling static trait method T::s is deprecated, it should only be called on a class using the trait]"s1"
variable array: [Calling static trait method T::s is deprecated, it should only be called on a class using the trait]"s1"
map: ["s1","s2"]
map array: ["s1","s2"]
usort: [2,1]
fcc: [Calling static trait method T::s is deprecated, it should only be called on a class using the trait]"s1"
fromCallable: "s1"
fromCallable array: "s1"
is_callable: true
magic: [Calling static trait method T::other is deprecated, it should only be called on a class using the trait]"other"
magic direct: [Calling static trait method T::other is deprecated, it should only be called on a class using the trait]"other"
typed: [Calling static trait method T::s is deprecated, it should only be called on a class using the trait]"s1"
using: ["s1","s2"]
variable in callback: [Calling static trait method T::s is deprecated, it should only be called on a class using the trait]["s1"]
reflection: "s3"
C parent::m: [Callables of the form ["C", "parent::m"] are deprecated]"P"
C is parent::m: [Callables of the form ["C", "parent::m"] are deprecated]true
C static parent::m: [Callables of the form ["C", "parent::m"] are deprecated]C static parent::m: TypeError call_user_func(): Argument #1 ($callback) must be a valid callback, non-static method P::m() cannot be called statically
C map parent::m: [Callables of the form ["C", "parent::m"] are deprecated]["P"]
C call parent::m: C call parent::m: Error Call to undefined method C::parent::m()
Lone parent::m: Lone parent::m: TypeError call_user_func(): Argument #1 ($callback) must be a valid callback, cannot access "parent" when current class scope has no parent
Lone is parent::m: false
outside parent::m: outside parent::m: TypeError call_user_func(): Argument #1 ($callback) must be a valid callback, cannot access "parent" when current class scope has no parent
C self::m: [Callables of the form ["C", "self::m"] are deprecated]"C"
C is self::m: [Callables of the form ["C", "self::m"] are deprecated]true
C static self::m: [Callables of the form ["C", "self::m"] are deprecated]C static self::m: TypeError call_user_func(): Argument #1 ($callback) must be a valid callback, non-static method C::m() cannot be called statically
C map self::m: [Callables of the form ["C", "self::m"] are deprecated]["C"]
C call self::m: C call self::m: Error Call to undefined method C::self::m()
Lone self::m: [Callables of the form ["Lone", "self::m"] are deprecated]null
Lone is self::m: [Callables of the form ["Lone", "self::m"] are deprecated]true
outside self::m: [Callables of the form ["Lone", "self::m"] are deprecated]outside self::m: TypeError call_user_func(): Argument #1 ($callback) must be a valid callback, non-static method Lone::m() cannot be called statically
C static::m: [Callables of the form ["C", "static::m"] are deprecated]"C"
C is static::m: [Callables of the form ["C", "static::m"] are deprecated]true
C static static::m: [Callables of the form ["C", "static::m"] are deprecated]C static static::m: TypeError call_user_func(): Argument #1 ($callback) must be a valid callback, non-static method C::m() cannot be called statically
C map static::m: [Callables of the form ["C", "static::m"] are deprecated]["C"]
C call static::m: C call static::m: Error Call to undefined method C::static::m()
Lone static::m: [Callables of the form ["Lone", "static::m"] are deprecated]null
Lone is static::m: [Callables of the form ["Lone", "static::m"] are deprecated]true
outside static::m: outside static::m: TypeError call_user_func(): Argument #1 ($callback) must be a valid callback, cannot access "static" when no class scope is active
C P::m: [Callables of the form ["C", "P::m"] are deprecated]"P"
C is P::m: [Callables of the form ["C", "P::m"] are deprecated]true
C static P::m: [Callables of the form ["C", "P::m"] are deprecated]C static P::m: TypeError call_user_func(): Argument #1 ($callback) must be a valid callback, non-static method P::m() cannot be called statically
C map P::m: [Callables of the form ["C", "P::m"] are deprecated]["P"]
C call P::m: C call P::m: Error Call to undefined method C::P::m()
Lone P::m: Lone P::m: TypeError call_user_func(): Argument #1 ($callback) must be a valid callback, class Lone is not a subclass of P
Lone is P::m: false
outside P::m: outside P::m: TypeError call_user_func(): Argument #1 ($callback) must be a valid callback, class Lone is not a subclass of P
C C::m: [Callables of the form ["C", "C::m"] are deprecated]"C"
C is C::m: [Callables of the form ["C", "C::m"] are deprecated]true
C static C::m: [Callables of the form ["C", "C::m"] are deprecated]C static C::m: TypeError call_user_func(): Argument #1 ($callback) must be a valid callback, non-static method C::m() cannot be called statically
C map C::m: [Callables of the form ["C", "C::m"] are deprecated]["C"]
C call C::m: C call C::m: Error Call to undefined method C::C::m()
Lone C::m: Lone C::m: TypeError call_user_func(): Argument #1 ($callback) must be a valid callback, class Lone is not a subclass of C
Lone is C::m: false
outside C::m: outside C::m: TypeError call_user_func(): Argument #1 ($callback) must be a valid callback, class Lone is not a subclass of C
C Lone::m: C Lone::m: TypeError call_user_func(): Argument #1 ($callback) must be a valid callback, class C is not a subclass of Lone
C is Lone::m: false
C static Lone::m: C static Lone::m: TypeError call_user_func(): Argument #1 ($callback) must be a valid callback, class C is not a subclass of Lone
C map Lone::m: C map Lone::m: TypeError array_map(): Argument #1 ($callback) must be a valid callback or null, class C is not a subclass of Lone
C call Lone::m: C call Lone::m: Error Call to undefined method C::Lone::m()
Lone Lone::m: [Callables of the form ["Lone", "Lone::m"] are deprecated]null
Lone is Lone::m: [Callables of the form ["Lone", "Lone::m"] are deprecated]true
outside Lone::m: [Callables of the form ["Lone", "Lone::m"] are deprecated]outside Lone::m: TypeError call_user_func(): Argument #1 ($callback) must be a valid callback, non-static method Lone::m() cannot be called statically
C Nope::m: C Nope::m: TypeError call_user_func(): Argument #1 ($callback) must be a valid callback, class "Nope" not found
C is Nope::m: false
C static Nope::m: C static Nope::m: TypeError call_user_func(): Argument #1 ($callback) must be a valid callback, class "Nope" not found
C map Nope::m: C map Nope::m: TypeError array_map(): Argument #1 ($callback) must be a valid callback or null, class "Nope" not found
C call Nope::m: C call Nope::m: Error Call to undefined method C::Nope::m()
Lone Nope::m: Lone Nope::m: TypeError call_user_func(): Argument #1 ($callback) must be a valid callback, class "Nope" not found
Lone is Nope::m: false
outside Nope::m: outside Nope::m: TypeError call_user_func(): Argument #1 ($callback) must be a valid callback, class "Nope" not found
C parent::none: [Callables of the form ["C", "parent::none"] are deprecated]C parent::none: TypeError call_user_func(): Argument #1 ($callback) must be a valid callback, class P does not have a method "none"
C is parent::none: [Callables of the form ["C", "parent::none"] are deprecated]false
C static parent::none: [Callables of the form ["C", "parent::none"] are deprecated]C static parent::none: TypeError call_user_func(): Argument #1 ($callback) must be a valid callback, class P does not have a method "none"
C map parent::none: [Callables of the form ["C", "parent::none"] are deprecated]C map parent::none: TypeError array_map(): Argument #1 ($callback) must be a valid callback or null, class P does not have a method "none"
C call parent::none: C call parent::none: Error Call to undefined method C::parent::none()
Lone parent::none: Lone parent::none: TypeError call_user_func(): Argument #1 ($callback) must be a valid callback, cannot access "parent" when current class scope has no parent
Lone is parent::none: false
outside parent::none: outside parent::none: TypeError call_user_func(): Argument #1 ($callback) must be a valid callback, cannot access "parent" when current class scope has no parent
C parent::st: [Callables of the form ["C", "parent::st"] are deprecated]"C"
C is parent::st: [Callables of the form ["C", "parent::st"] are deprecated]true
C static parent::st: [Callables of the form ["C", "parent::st"] are deprecated]"C"
C map parent::st: [Callables of the form ["C", "parent::st"] are deprecated]["C"]
C call parent::st: C call parent::st: Error Call to undefined method C::parent::st()
Lone parent::st: Lone parent::st: TypeError call_user_func(): Argument #1 ($callback) must be a valid callback, cannot access "parent" when current class scope has no parent
Lone is parent::st: false
outside parent::st: outside parent::st: TypeError call_user_func(): Argument #1 ($callback) must be a valid callback, cannot access "parent" when current class scope has no parent
C PARENT::m: [Callables of the form ["C", "PARENT::m"] are deprecated]"P"
C is PARENT::m: [Callables of the form ["C", "PARENT::m"] are deprecated]true
C static PARENT::m: [Callables of the form ["C", "PARENT::m"] are deprecated]C static PARENT::m: TypeError call_user_func(): Argument #1 ($callback) must be a valid callback, non-static method P::m() cannot be called statically
C map PARENT::m: [Callables of the form ["C", "PARENT::m"] are deprecated]["P"]
C call PARENT::m: C call PARENT::m: Error Call to undefined method C::PARENT::m()
Lone PARENT::m: Lone PARENT::m: TypeError call_user_func(): Argument #1 ($callback) must be a valid callback, cannot access "parent" when current class scope has no parent
Lone is PARENT::m: false
outside PARENT::m: outside PARENT::m: TypeError call_user_func(): Argument #1 ($callback) must be a valid callback, cannot access "parent" when current class scope has no parent
C ::m: C ::m: TypeError call_user_func(): Argument #1 ($callback) must be a valid callback, invalid function name
C is ::m: false
C static ::m: C static ::m: TypeError call_user_func(): Argument #1 ($callback) must be a valid callback, invalid function name
C map ::m: C map ::m: TypeError array_map(): Argument #1 ($callback) must be a valid callback or null, invalid function name
C call ::m: C call ::m: Error Call to undefined method C::::m()
Lone ::m: Lone ::m: TypeError call_user_func(): Argument #1 ($callback) must be a valid callback, invalid function name
Lone is ::m: false
outside ::m: outside ::m: TypeError call_user_func(): Argument #1 ($callback) must be a valid callback, invalid function name
C parent::: [Callables of the form ["C", "parent::"] are deprecated]C parent::: TypeError call_user_func(): Argument #1 ($callback) must be a valid callback, class P does not have a method ""
C is parent::: [Callables of the form ["C", "parent::"] are deprecated]false
C static parent::: [Callables of the form ["C", "parent::"] are deprecated]C static parent::: TypeError call_user_func(): Argument #1 ($callback) must be a valid callback, class P does not have a method ""
C map parent::: [Callables of the form ["C", "parent::"] are deprecated]C map parent::: TypeError array_map(): Argument #1 ($callback) must be a valid callback or null, class P does not have a method ""
C call parent::: C call parent::: Error Call to undefined method C::parent::()
Lone parent::: Lone parent::: TypeError call_user_func(): Argument #1 ($callback) must be a valid callback, cannot access "parent" when current class scope has no parent
Lone is parent::: false
outside parent::: outside parent::: TypeError call_user_func(): Argument #1 ($callback) must be a valid callback, cannot access "parent" when current class scope has no parent
C a::b::c: C a::b::c: TypeError call_user_func(): Argument #1 ($callback) must be a valid callback, class "a::b" not found
C is a::b::c: false
C static a::b::c: C static a::b::c: TypeError call_user_func(): Argument #1 ($callback) must be a valid callback, class "a::b" not found
C map a::b::c: C map a::b::c: TypeError array_map(): Argument #1 ($callback) must be a valid callback or null, class "a::b" not found
C call a::b::c: C call a::b::c: Error Call to undefined method C::a::b::c()
Lone a::b::c: Lone a::b::c: TypeError call_user_func(): Argument #1 ($callback) must be a valid callback, class "a::b" not found
Lone is a::b::c: false
outside a::b::c: outside a::b::c: TypeError call_user_func(): Argument #1 ($callback) must be a valid callback, class "a::b" not found
string parent: string parent: TypeError call_user_func(): Argument #1 ($callback) must be a valid callback, cannot access "parent" when no class scope is active
string self: string self: TypeError array_map(): Argument #1 ($callback) must be a valid callback or null, cannot access "self" when no class scope is active
Q parent: Q parent: TypeError call_user_func(): Argument #1 ($callback) must be a valid callback, cannot access "parent" when current class scope has no parent
Q self: [Use of "self" in callables is deprecated]"c"
