--TEST--
$this ?? $other without an object throws; isset($this) and empty($this) do not
--FILE--
<?php
// `$this ?? $other` reads $this, so it throws without an object. Only isset()
// and empty() may ask whether there is one.

function show(string $label, callable $run): void
{
    echo $label, ': ';
    try {
        $value = $run();
        echo is_object($value) ? $value::class : var_export($value, true), "\n";
    } catch (Throwable $error) {
        echo $error::class, ' "', $error->getMessage(), '" on line ', $error->getLine(), "\n";
    }
}

function other(): string
{
    echo '[other ran] ';
    return 'other';
}

function in_function() { return $this ?? 'x'; }
function skips_the_right_side() { return $this ?? other(); }
function with_throw() { return $this ?? throw new Exception('right side'); }
function in_parentheses() { return ($this) ?? 'x'; }
function twice() { return $this ?? $this ?? 'x'; }
function second_in_chain() { return $undefined ?? $this ?? 'x'; }
function not_reached() { $set = 'set'; return $set ?? $this ?? 'x'; }
function on_the_right() { return $undefined ?? $this; }
function as_condition() { if ($this ?? false) { return 'yes'; } return 'no'; }
function as_negated_condition() { return !($this ?? true); }
function in_ternary() { return ($this ?? false) ? 'yes' : 'no'; }
function in_text() { return 'a' . ($this ?? 'x'); }
function in_array_literal() { return [other(), $this ?? 'x']; }
function as_argument() { return strlen($this ?? 'x'); }
function assigned_if_null() { $a = null; $a ??= $this ?? 'x'; return $a; }
function assigned_if_null_is_set() { $a = 'a'; $a ??= $this ?? 'x'; return $a; }
function in_match() { return match (true) { default => $this ?? 'x' }; }
function on_other_lines()
{
    return
        $this
        ?? 'x';
}
function in_finally()
{
    try {
        return $this ?? 'x';
    } finally {
        echo '[finally] ';
    }
}
function variable_variable() { $name = 'this'; return $$name ?? 'x'; }

function property() { return $this->a ?? 'x'; }
function nullsafe_property() { return $this?->a ?? 'x'; }
function element() { return $this['a'] ?? 'x'; }
function property_assigned_if_null() { $this->a ??= 'x'; }
function empty_property() { return empty($this->a); }

function is_set() { return isset($this); }
function is_empty() { return empty($this); }
function is_set_condition() { return isset($this) ? $this : 'none'; }
function is_empty_condition() { if (empty($this)) { return 'none'; } return $this; }

foreach ([
    'in_function', 'skips_the_right_side', 'with_throw', 'in_parentheses', 'twice', 'second_in_chain',
    'not_reached', 'on_the_right', 'as_condition', 'as_negated_condition', 'in_ternary', 'in_text',
    'in_array_literal', 'as_argument', 'assigned_if_null', 'assigned_if_null_is_set', 'in_match',
    'on_other_lines', 'in_finally', 'variable_variable', 'property', 'nullsafe_property', 'element',
    'property_assigned_if_null', 'empty_property', 'is_set', 'is_empty', 'is_set_condition',
    'is_empty_condition',
] as $function) {
    show($function, $function);
}

class Holder
{
    static function inStatic() { return $this ?? 'x'; }
    static function emptyInStatic() { return empty($this); }
    static function issetInStatic() { return isset($this); }
    static function closureInStatic() { return (function () { return $this ?? 'x'; })(); }
    static function arrowInStatic() { return (fn() => $this ?? 'x')(); }
    function method() { return $this ?? other(); }
    function condition() { return ($this ?? false) ? 'yes' : 'no'; }
    function closure() { return (function () { return $this ?? 'x'; })(); }
    function arrow() { return (fn() => $this ?? 'x')(); }
    function staticClosure() { return (static function () { return $this ?? 'x'; })(); }
    function staticArrow() { return (static fn() => $this ?? 'x')(); }
    function callsStatic() { return self::inStatic(); }
    function generator() { yield $this ?? 'x'; }
    static function staticGenerator() { yield $this ?? 'x'; }
}

show('static method', ['Holder', 'inStatic']);
show('empty in static method', ['Holder', 'emptyInStatic']);
show('isset in static method', ['Holder', 'issetInStatic']);
show('closure in static method', ['Holder', 'closureInStatic']);
show('arrow function in static method', ['Holder', 'arrowInStatic']);
$holder = new Holder;
foreach (['method', 'condition', 'closure', 'arrow', 'staticClosure', 'staticArrow', 'callsStatic'] as $method) {
    show($method, [$holder, $method]);
}
show('generator', fn() => $holder->generator()->current());
show('static generator', fn() => Holder::staticGenerator()->current());

show('static closure', static function () { return $this ?? 'x'; });
show('static arrow function', static fn() => $this ?? 'x');
show('closure', function () { return $this ?? 'x'; });
show('bound closure', Closure::bind(function () { return $this ?? 'x'; }, $holder));
show('closure bound to a class only', Closure::bind(function () { return $this ?? 'x'; }, null, 'Holder'));

function often($count)
{
    $caught = 0;
    for ($i = 0; $i < $count; $i++) {
        try {
            $value = $this ?? $i;
        } catch (Error) {
            $caught++;
        }
    }
    return $caught;
}
echo 'often: ', often(3000), "\n";

echo 'top level isset: ';
var_dump(isset($this));
echo 'top level empty: ';
var_dump(empty($this));
echo 'top level: ';
try {
    var_dump($this ?? 'x');
} catch (Error $error) {
    echo $error->getMessage(), ' on line ', $error->getLine(), "\n";
}
echo "uncaught:\n";
echo $this ?? 'x';
echo "not reached\n";
--EXPECTF--
in_function: Error "Using $this when not in object context" on line 22
skips_the_right_side: Error "Using $this when not in object context" on line 23
with_throw: Error "Using $this when not in object context" on line 24
in_parentheses: Error "Using $this when not in object context" on line 25
twice: Error "Using $this when not in object context" on line 26
second_in_chain: Error "Using $this when not in object context" on line 27
not_reached: 'set'
on_the_right: Error "Using $this when not in object context" on line 29
as_condition: Error "Using $this when not in object context" on line 30
as_negated_condition: Error "Using $this when not in object context" on line 31
in_ternary: Error "Using $this when not in object context" on line 32
in_text: Error "Using $this when not in object context" on line 33
in_array_literal: [other ran] Error "Using $this when not in object context" on line 34
as_argument: Error "Using $this when not in object context" on line 35
assigned_if_null: Error "Using $this when not in object context" on line 36
assigned_if_null_is_set: 'a'
in_match: Error "Using $this when not in object context" on line 38
on_other_lines: Error "Using $this when not in object context" on line 42
in_finally: [finally] Error "Using $this when not in object context" on line 48
variable_variable: 'x'
property: Error "Using $this when not in object context" on line 55
nullsafe_property: Error "Using $this when not in object context" on line 56
element: Error "Using $this when not in object context" on line 57
property_assigned_if_null: Error "Using $this when not in object context" on line 58
empty_property: Error "Using $this when not in object context" on line 59
is_set: false
is_empty: true
is_set_condition: 'none'
is_empty_condition: 'none'
static method: Error "Using $this when not in object context" on line 79
empty in static method: true
isset in static method: false
closure in static method: Error "Using $this when not in object context" on line 82
arrow function in static method: Error "Using $this when not in object context" on line 83
method: Holder
condition: 'yes'
closure: Holder
arrow: Holder
staticClosure: Error "Using $this when not in object context" on line 88
staticArrow: Error "Using $this when not in object context" on line 89
callsStatic: Error "Using $this when not in object context" on line 79
generator: Holder
static generator: Error "Using $this when not in object context" on line 92
static closure: Error "Using $this when not in object context" on line 107
static arrow function: Error "Using $this when not in object context" on line 108
closure: Error "Using $this when not in object context" on line 109
bound closure: Holder
closure bound to a class only: Error "Using $this when not in object context" on line 111
often: 3000
top level isset: bool(false)
top level empty: bool(true)
top level: Using $this when not in object context on line 133
uncaught:

Fatal error: Uncaught Error: Using $this when not in object context in %s:138
Stack trace:
#0 {main}
  thrown in %s on line 138
