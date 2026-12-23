--TEST--
An update of a static property through an object gives one notice
--FILE--
<?php
// `$object->name += 1` is one access: PHP says once that `name` is a static
// property of the class.
set_error_handler(function ($level, $message) { echo "[$message]\n"; return true; });
#[AllowDynamicProperties] class Counter { public static $count = 1; public $next; }
class Reader { public static $count = 1; function __get($name) { echo "get $name\n"; return 5; } }
#[AllowDynamicProperties] class Writer { public static $count = 1; function __set($name, $value) { echo "set $name\n"; } }
class Both { public static $count = 1; function __get($name) { echo "get $name\n"; return 5; } function __set($name, $value) { echo "set $name\n"; } }
$cases = [
    'assign' => function ($o) { $o->count = 5; },
    'add' => function ($o) { $o->count += 2; },
    'increment' => function ($o) { $o->count++; },
    'decrement' => function ($o) { return --$o->count; },
    'append text' => function ($o) { $o->count .= 'x'; },
    'default' => function ($o) { $o->count ??= 3; },
];
foreach (['Counter', 'Reader', 'Writer', 'Both'] as $class) {
    $object = new $class;
    foreach ($cases as $name => $case) { echo "$class, $name:\n"; $case($object); }
    echo $class::$count, ' ', json_encode($object), "\n";
}
echo "nested:\n";
$o = new Counter;
$o->next = new Counter;
$o->next->count += 1; echo "--\n";
$o->next->count += 1; echo "--\n";
$list = [$o]; $list[0]->count += 1; echo "--\n"; $list[0]->count -= 1;
echo "in a loop:\n";
for ($i = 0; $i < 3; $i++) { try { $o->count += []; } catch (TypeError $e) { echo $e->getMessage(), "\n"; } }
class Own { public static $total = 1; private $x; function f() { $this->total = 4; $this->total++; return $this->total; } static function g($o) { $o->total -= 1; } }
$own = new Own; var_dump($own->f()); Own::g($own); var_dump(Own::$total);
?>
--EXPECT--
Counter, assign:
[Accessing static property Counter::$count as non static]
Counter, add:
[Accessing static property Counter::$count as non static]
Counter, increment:
[Accessing static property Counter::$count as non static]
Counter, decrement:
[Accessing static property Counter::$count as non static]
Counter, append text:
[Accessing static property Counter::$count as non static]
Counter, default:
1 {"next":null,"count":"7x"}
Reader, assign:
[Accessing static property Reader::$count as non static]
[Creation of dynamic property Reader::$count is deprecated]
Reader, add:
Reader, increment:
Reader, decrement:
Reader, append text:
Reader, default:
1 {"count":"7x"}
Writer, assign:
set count
Writer, add:
[Accessing static property Writer::$count as non static]
[Undefined property: Writer::$count]
Writer, increment:
[Accessing static property Writer::$count as non static]
Writer, decrement:
[Accessing static property Writer::$count as non static]
Writer, append text:
[Accessing static property Writer::$count as non static]
Writer, default:
1 {"count":"2x"}
Both, assign:
set count
Both, add:
get count
set count
Both, increment:
get count
set count
Both, decrement:
get count
set count
Both, append text:
get count
set count
Both, default:
get count
1 {}
nested:
[Accessing static property Counter::$count as non static]
[Undefined property: Counter::$count]
--
[Accessing static property Counter::$count as non static]
--
[Accessing static property Counter::$count as non static]
[Undefined property: Counter::$count]
--
[Accessing static property Counter::$count as non static]
in a loop:
[Accessing static property Counter::$count as non static]
Unsupported operand types: int + array
[Accessing static property Counter::$count as non static]
Unsupported operand types: int + array
[Accessing static property Counter::$count as non static]
Unsupported operand types: int + array
[Accessing static property Own::$total as non static]
[Creation of dynamic property Own::$total is deprecated]
[Accessing static property Own::$total as non static]
[Accessing static property Own::$total as non static]
int(5)
[Accessing static property Own::$total as non static]
int(1)
