--TEST--
A class name with too many backslashes asks the loaders once and finds no class
--FILE--
<?php
spl_autoload_register(function ($name) { echo 'asked for ', json_encode($name), "\n"; $class = trim($name, '\\'); if (!class_exists($class, false)) eval("class $class { const C = 1; }"); });
foreach (['\\\\Twice', '\\Once', '\\\\Once', 'After\\', '\\'] as $name) {
    try { echo get_class(new $name), "\n"; } catch (Error $e) { echo $e->getMessage(), "\n"; }
    try { echo $name::C, "\n"; } catch (Error $e) { echo $e->getMessage(), "\n"; }
    var_dump(class_exists($name));
}
--EXPECT--
asked for "\\Twice"
Class "\\Twice" not found
asked for "\\Twice"
Class "\\Twice" not found
asked for "\\Twice"
bool(false)
asked for "Once"
Once
1
bool(true)
asked for "\\Once"
Class "\\Once" not found
asked for "\\Once"
Class "\\Once" not found
asked for "\\Once"
bool(false)
asked for "After\\"
Class "After\" not found
asked for "After\\"
Class "After\" not found
asked for "After\\"
bool(false)
Class "\" not found
Class "\" not found
bool(false)
