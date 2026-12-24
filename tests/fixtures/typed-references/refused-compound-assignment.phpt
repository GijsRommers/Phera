--TEST--
A refused compound assignment names the reference that holds the property
--FILE--
<?php
// The error of `$object->name .= 'x'` names the reference that holds the property.
function attempt(string $title, callable $code): void { echo "-- $title\n"; try { $code(); } catch (Throwable $error) { do { echo get_class($error), ": ", $error->getMessage(), "\n"; } while ($error = $error->getPrevious()); } }
class Typed { public static int $count = 5; public static ?array $names = null; public ?int $number = 1; public array $list = [1]; }
foreach ([false, true] as $held) {
    $typed = new Typed;
    if ($held) { $a = &Typed::$count; $b = &Typed::$names; $c = &$typed->number; $d = &$typed->list; }
    echo $held ? "held by a reference\n" : "not held\n";
    attempt('static .=', function () { Typed::$count .= 'x'; });
    attempt('static ?array .=', function () { Typed::$names .= 'x'; });
    attempt('static =', function () { Typed::$count = 'x'; });
    attempt('property .=', function () use ($typed) { $typed->number .= 'x'; });
    attempt('property by name .=', function () use ($typed) { $name = 'list'; $typed->$name .= 'x'; });
    attempt('property =', function () use ($typed) { $typed->number = 'x'; });
    Typed::$count = $typed->number = PHP_INT_MAX;
    attempt('static += 1', function () { Typed::$count += 1; });
    attempt('property += 1', function () use ($typed) { $typed->number += 1; });
    attempt('property ++', function () use ($typed) { $typed->number++; });
    var_dump(Typed::$count, $typed->number);
    Typed::$count = 5;
}
--EXPECTF--
not held
-- static .=
TypeError: Cannot assign string to property Typed::$count of type int
-- static ?array .=
TypeError: Cannot assign string to property Typed::$names of type ?array
-- static =
TypeError: Cannot assign string to property Typed::$count of type int
-- property .=
TypeError: Cannot assign string to property Typed::$number of type ?int
-- property by name .=

Warning: Array to string conversion in %s on line 13
TypeError: Cannot assign string to property Typed::$list of type array
-- property =
TypeError: Cannot assign string to property Typed::$number of type ?int
-- static += 1
TypeError: Cannot assign float to property Typed::$count of type int
-- property += 1
TypeError: Cannot assign float to property Typed::$number of type ?int
-- property ++
TypeError: Cannot increment property Typed::$number of type ?int past its maximal value
int(9223372036854775807)
int(9223372036854775807)
held by a reference
-- static .=
TypeError: Cannot assign string to reference held by property Typed::$count of type int
-- static ?array .=
TypeError: Cannot assign string to reference held by property Typed::$names of type ?array
-- static =
TypeError: Cannot assign string to property Typed::$count of type int
-- property .=
TypeError: Cannot assign string to reference held by property Typed::$number of type ?int
-- property by name .=

Warning: Array to string conversion in %s on line 13
TypeError: Cannot assign string to reference held by property Typed::$list of type array
-- property =
TypeError: Cannot assign string to property Typed::$number of type ?int
-- static += 1
TypeError: Cannot assign float to reference held by property Typed::$count of type int
-- property += 1
TypeError: Cannot assign float to reference held by property Typed::$number of type ?int
-- property ++
TypeError: Cannot increment a reference held by property Typed::$number of type ?int past its maximal value
int(9223372036854775807)
int(9223372036854775807)
