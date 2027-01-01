--TEST--
Several loaders: the order, the list changing meanwhile, and a name that is being loaded
--FILE--
<?php
function declareIt($name) { eval("class $name {}"); }
$log = [];
$first = function ($name) use (&$log) { $log[] = "first $name"; };
$second = function ($name) use (&$log) { $log[] = "second $name"; if ($name !== 'Missing') declareIt($name); return 'ignored'; };
$third = function ($name) use (&$log) { $log[] = "third $name"; };
spl_autoload_register($first);
spl_autoload_register($second);
spl_autoload_register($third);
function show() { global $log; echo implode(', ', $log), "\n"; $log = []; }
new A1; show();
try { new Missing; } catch (Error $e) { echo get_class($e), ' ', $e->getMessage(), ' ', $e->getLine(), "\n"; } show();
var_dump(class_exists('Missing')); show();
var_dump(class_exists('Missing', false)); show();

// A loader that takes itself, or a later one, out of the list.
$self = function ($name) use (&$self, &$log) { $log[] = "self $name"; spl_autoload_unregister($self); declareIt($name); };
spl_autoload_register($self, true, true);
new A2; show();
new A3; show();
$drops = function ($name) use (&$drops, $second, &$log) {
    $log[] = "drops $name";
    spl_autoload_unregister($second);
    spl_autoload_register(function ($name) use (&$log) { $log[] = "late $name"; declareIt($name); });
};
spl_autoload_register($drops, true, true);
new A4; show();
spl_autoload_unregister($drops);

// The same name while it is being loaded, and other names.
foreach (spl_autoload_functions() as $loader) spl_autoload_unregister($loader);
spl_autoload_register(function ($name) use (&$log) {
    $log[] = "> $name";
    $log[] = json_encode([class_exists($name, false), class_exists($name), class_exists(strtoupper($name)), is_callable("$name::f")]);
    try { new $name; } catch (Error $e) { $log[] = $e->getMessage(); }
    if ($name === 'Outer') { new Inner; $log[] = json_encode([class_exists('Inner', false), class_exists('Outer', false)]); }
    if ($name === 'Inner') { try { Outer::f(); } catch (Error $e) { $log[] = $e->getMessage(); } }
    declareIt($name);
    $log[] = "< $name " . json_encode(class_exists($name, false));
});
new Outer; show();
new Inner; show();

// It declares another class that was asked for, or the class under another case.
spl_autoload_register(function ($name) use (&$log) { $log[] = "extra $name"; });
foreach (spl_autoload_functions() as $loader) spl_autoload_unregister($loader);
spl_autoload_register(function ($name) use (&$log) { $log[] = $name; eval('class ' . strtoupper($name) . ' { const C = __CLASS__; }'); });
echo lower::C, ' ', \Lower::C, ' ', get_class(new LoweR), "\n"; show();
namespace_test();
function namespace_test() { foreach (spl_autoload_functions() as $loader) spl_autoload_unregister($loader);
    spl_autoload_register(function ($name) { echo $name, "\n"; eval('namespace App\Model; class User { const C = 1; }'); });
    echo \App\Model\User::C, "\n"; }
--EXPECT--
first A1, second A1
Error Class "Missing" not found 12
first Missing, second Missing, third Missing
bool(false)
first Missing, second Missing, third Missing
bool(false)

self A2
first A3, second A3
drops A4, first A4, third A4, late A4
> Outer, [false,false,false,false], Class "Outer" not found, > Inner, [false,false,false,false], Class "Inner" not found, Class "Outer" not found, < Inner true, [true,false], < Outer true

LOWER LOWER LOWER
lower
App\Model\User
1
