--TEST--
Changing a part of a property from outside the scope that may set it
--FILE--
<?php
// Changing part of a value from outside the scope that may set it.
function attempt(string $title, callable $code): void { echo "-- $title\n"; try { $code(); } catch (Throwable $error) { do { echo get_class($error), ": ", $error->getMessage(), "\n"; } while ($error = $error->getPrevious()); } }
class Guarded {
    public private(set) array $list = [1, 'k' => [2]]; public private(set) ?array $none = null; public private(set) int $number = 3;
    public readonly array $fixed; public private(set) array $unset; public private(set) stdClass $object;
    function __construct() { $this->fixed = [1, 'k' => [2]]; $this->object = new stdClass; }
}
set_error_handler(function ($level, $message) { echo "warning: $message\n"; return true; });
foreach (['list', 'none', 'number', 'fixed', 'unset'] as $name) {
    echo "$name\n";
    $object = new Guarded;
    attempt('++', fn() => $object->$name++);
    attempt('+= 1', fn() => $object->$name += 1);
    attempt('[0] = 1', fn() => $object->$name[0] = 1);
    attempt('[0][1] = 1', fn() => $object->$name[0][1] = 1);
    attempt('[0]++', fn() => $object->$name[0]++);
    attempt("['k'][0]--", fn() => $object->$name['k'][0]--);
    attempt("['new'] .= 'x'", fn() => $object->$name['new'] .= 'x');
    attempt("['new'] ??= 'x'", fn() => $object->$name['new'] ??= 'x');
    attempt("['k'] ??= 'x'", fn() => $object->$name['k'] ??= 'x');
    attempt("unset(['k'][0])", function () use ($object, $name) { unset($object->$name['k'][0]); });
    attempt("&['k']", function () use ($object, $name) { $r = &$object->$name['k']; });
    attempt("['k'] = &", function () use ($object, $name) { $r = 1; $object->$name['k'] = &$r; });
    attempt('[] = 1', fn() => $object->$name[] = 1);
    attempt('foreach', function () use ($object, $name) { foreach ($object->$name['k'] as &$value) echo "loop\n"; });
    attempt('sort()', function () use ($object, $name) { sort($object->$name); });
    attempt('value', function () use ($object, $name) { echo json_encode($object->$name), "\n"; });
}
$object = new Guarded;
$object->object->list[] = 1; $object->object->list[2]['k'] = 1; unset($object->object->list[0]);
echo json_encode($object->object), "\n";
--EXPECT--
list
-- ++
Error: Cannot modify private(set) property Guarded::$list from global scope
TypeError: Cannot increment array
-- += 1
TypeError: Unsupported operand types: array + int
-- [0] = 1
Error: Cannot indirectly modify private(set) property Guarded::$list from global scope
-- [0][1] = 1
Error: Cannot indirectly modify private(set) property Guarded::$list from global scope
-- [0]++
Error: Cannot indirectly modify private(set) property Guarded::$list from global scope
-- ['k'][0]--
Error: Cannot indirectly modify private(set) property Guarded::$list from global scope
-- ['new'] .= 'x'
Error: Cannot indirectly modify private(set) property Guarded::$list from global scope
-- ['new'] ??= 'x'
Error: Cannot indirectly modify private(set) property Guarded::$list from global scope
-- ['k'] ??= 'x'
-- unset(['k'][0])
Error: Cannot indirectly modify private(set) property Guarded::$list from global scope
-- &['k']
Error: Cannot indirectly modify private(set) property Guarded::$list from global scope
-- ['k'] = &
Error: Cannot indirectly modify private(set) property Guarded::$list from global scope
-- [] = 1
Error: Cannot indirectly modify private(set) property Guarded::$list from global scope
-- foreach
Error: Cannot indirectly modify private(set) property Guarded::$list from global scope
-- sort()
Error: Cannot indirectly modify private(set) property Guarded::$list from global scope
-- value
{"0":1,"k":[2]}
none
-- ++
Error: Cannot modify private(set) property Guarded::$none from global scope
-- += 1
Error: Cannot modify private(set) property Guarded::$none from global scope
-- [0] = 1
Error: Cannot indirectly modify private(set) property Guarded::$none from global scope
-- [0][1] = 1
Error: Cannot indirectly modify private(set) property Guarded::$none from global scope
-- [0]++
Error: Cannot indirectly modify private(set) property Guarded::$none from global scope
-- ['k'][0]--
Error: Cannot indirectly modify private(set) property Guarded::$none from global scope
-- ['new'] .= 'x'
Error: Cannot indirectly modify private(set) property Guarded::$none from global scope
-- ['new'] ??= 'x'
Error: Cannot indirectly modify private(set) property Guarded::$none from global scope
-- ['k'] ??= 'x'
Error: Cannot indirectly modify private(set) property Guarded::$none from global scope
-- unset(['k'][0])
Error: Cannot indirectly modify private(set) property Guarded::$none from global scope
-- &['k']
Error: Cannot indirectly modify private(set) property Guarded::$none from global scope
-- ['k'] = &
Error: Cannot indirectly modify private(set) property Guarded::$none from global scope
-- [] = 1
Error: Cannot indirectly modify private(set) property Guarded::$none from global scope
-- foreach
Error: Cannot indirectly modify private(set) property Guarded::$none from global scope
-- sort()
Error: Cannot indirectly modify private(set) property Guarded::$none from global scope
-- value
null
number
-- ++
Error: Cannot modify private(set) property Guarded::$number from global scope
-- += 1
Error: Cannot modify private(set) property Guarded::$number from global scope
-- [0] = 1
Error: Cannot indirectly modify private(set) property Guarded::$number from global scope
-- [0][1] = 1
Error: Cannot indirectly modify private(set) property Guarded::$number from global scope
-- [0]++
Error: Cannot indirectly modify private(set) property Guarded::$number from global scope
-- ['k'][0]--
Error: Cannot indirectly modify private(set) property Guarded::$number from global scope
-- ['new'] .= 'x'
Error: Cannot indirectly modify private(set) property Guarded::$number from global scope
-- ['new'] ??= 'x'
Error: Cannot indirectly modify private(set) property Guarded::$number from global scope
-- ['k'] ??= 'x'
Error: Cannot indirectly modify private(set) property Guarded::$number from global scope
-- unset(['k'][0])
Error: Cannot indirectly modify private(set) property Guarded::$number from global scope
-- &['k']
Error: Cannot indirectly modify private(set) property Guarded::$number from global scope
-- ['k'] = &
Error: Cannot indirectly modify private(set) property Guarded::$number from global scope
-- [] = 1
Error: Cannot indirectly modify private(set) property Guarded::$number from global scope
-- foreach
Error: Cannot indirectly modify private(set) property Guarded::$number from global scope
-- sort()
Error: Cannot indirectly modify private(set) property Guarded::$number from global scope
-- value
3
fixed
-- ++
Error: Cannot modify readonly property Guarded::$fixed
TypeError: Cannot increment array
-- += 1
TypeError: Unsupported operand types: array + int
-- [0] = 1
Error: Cannot indirectly modify readonly property Guarded::$fixed
-- [0][1] = 1
Error: Cannot indirectly modify readonly property Guarded::$fixed
-- [0]++
Error: Cannot indirectly modify readonly property Guarded::$fixed
-- ['k'][0]--
Error: Cannot indirectly modify readonly property Guarded::$fixed
-- ['new'] .= 'x'
Error: Cannot indirectly modify readonly property Guarded::$fixed
-- ['new'] ??= 'x'
Error: Cannot indirectly modify readonly property Guarded::$fixed
-- ['k'] ??= 'x'
-- unset(['k'][0])
Error: Cannot indirectly modify readonly property Guarded::$fixed
-- &['k']
Error: Cannot indirectly modify readonly property Guarded::$fixed
-- ['k'] = &
Error: Cannot indirectly modify readonly property Guarded::$fixed
-- [] = 1
Error: Cannot indirectly modify readonly property Guarded::$fixed
-- foreach
Error: Cannot indirectly modify readonly property Guarded::$fixed
-- sort()
Error: Cannot indirectly modify readonly property Guarded::$fixed
-- value
{"0":1,"k":[2]}
unset
-- ++
Error: Typed property Guarded::$unset must not be accessed before initialization
-- += 1
Error: Typed property Guarded::$unset must not be accessed before initialization
-- [0] = 1
Error: Cannot indirectly modify private(set) property Guarded::$unset from global scope
-- [0][1] = 1
Error: Cannot indirectly modify private(set) property Guarded::$unset from global scope
-- [0]++
Error: Typed property Guarded::$unset must not be accessed before initialization
-- ['k'][0]--
Error: Typed property Guarded::$unset must not be accessed before initialization
-- ['new'] .= 'x'
Error: Typed property Guarded::$unset must not be accessed before initialization
-- ['new'] ??= 'x'
Error: Cannot indirectly modify private(set) property Guarded::$unset from global scope
-- ['k'] ??= 'x'
Error: Cannot indirectly modify private(set) property Guarded::$unset from global scope
-- unset(['k'][0])
-- &['k']
Error: Cannot indirectly modify private(set) property Guarded::$unset from global scope
-- ['k'] = &
Error: Cannot indirectly modify private(set) property Guarded::$unset from global scope
-- [] = 1
Error: Cannot indirectly modify private(set) property Guarded::$unset from global scope
-- foreach
Error: Cannot indirectly modify private(set) property Guarded::$unset from global scope
-- sort()
Error: Cannot indirectly modify private(set) property Guarded::$unset from global scope
-- value
Error: Typed property Guarded::$unset must not be accessed before initialization
{"list":{"2":{"k":1}}}
