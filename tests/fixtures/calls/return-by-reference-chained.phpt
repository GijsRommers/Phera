--TEST--
A result by reference that is passed on, walked by reference or sorted
--FILE--
<?php
// A result by reference that another function returns by reference, that a
// loop walks by reference, or that a list or a built-in takes.
class Registry
{
    public array $items = ['a' => 1, 'b' => 2];

    public function &items() { return $this->items; }
    public function &item($key) { return $this->items[$key]; }
    public function &passedOn() { return $this->items(); }
    public function &typed(): array { return $this->items(); }
    public function &itemPassedOn($key) { return $this->item($key); }
    public function &throughVariable() { $items = &$this->items(); return $items; }
    public function &either($which) { return $which ? $this->items() : $this->items; }
    public function &withFinally() { try { return $this->items(); } finally { $this->items['finally'] = 1; } }
    public function copied() { return $this->items(); }
    public static function &of(Registry $registry) { return $registry->itemPassedOn('b'); }
}

set_error_handler(function ($level, $message) {
    echo "[$message]\n";
    return true;
});

function show($what, Registry $registry) { echo $what, ': ', json_encode($registry->items), "\n"; }

for ($round = 0; $round < 3; $round++) {
    $registry = new Registry;
    $items = &$registry->passedOn(); $items['passed on'] = $round; unset($items);
    show('passed on', $registry);
    $items = &$registry->typed(); $items['typed'] = $round; unset($items);
    show('typed', $registry);
    $items = &$registry->throughVariable(); $items['variable'] = $round; unset($items);
    show('through a variable', $registry);
    foreach ($registry->items() as &$item) { $item *= 10; } unset($item);
    show('walked by reference', $registry);
    foreach ($registry->passedOn() as $key => &$item) { $item++; } unset($item);
    show('walked by reference, passed on', $registry);
    foreach ($registry->items() as $key => $item) { $registry->items["$key+"] = $item; }
    show('walked by value while it grows', $registry);
    $item = &$registry->itemPassedOn('a'); $item = 99; unset($item);
    show('an element', $registry);
    $item = &Registry::of($registry); $item = 98; unset($item);
    show('an element through a static method', $registry);
    $items = &$registry->either(true); $items['either'] = 5; unset($items);
    show('a condition is no variable', $registry);
    $items = &$registry->withFinally(); $items['last'] = 5; unset($items);
    show('finally', $registry);
    $items = $registry->copied(); $items['copy'] = 1;
    $items = $registry->passedOn(); $items['copy'] = 1;
    $items = $registry->items() ?: 1; $items['copy'] = 1;
    show('copies', $registry);
    [$all, $one] = [$registry->items(), $registry->itemPassedOn('a')]; $all = $one;
    show('in a list', $registry);
    sort($registry->items());
    show('sorted', $registry);
}
--EXPECT--
passed on: {"a":1,"b":2,"passed on":0}
typed: {"a":1,"b":2,"passed on":0,"typed":0}
through a variable: {"a":1,"b":2,"passed on":0,"typed":0,"variable":0}
walked by reference: {"a":10,"b":20,"passed on":0,"typed":0,"variable":0}
walked by reference, passed on: {"a":11,"b":21,"passed on":1,"typed":1,"variable":1}
walked by value while it grows: {"a":11,"b":21,"passed on":1,"typed":1,"variable":1,"a+":11,"b+":21,"passed on+":1,"typed+":1,"variable+":1}
an element: {"a":99,"b":21,"passed on":1,"typed":1,"variable":1,"a+":11,"b+":21,"passed on+":1,"typed+":1,"variable+":1}
an element through a static method: {"a":99,"b":98,"passed on":1,"typed":1,"variable":1,"a+":11,"b+":21,"passed on+":1,"typed+":1,"variable+":1}
[Only variable references should be returned by reference]
a condition is no variable: {"a":99,"b":98,"passed on":1,"typed":1,"variable":1,"a+":11,"b+":21,"passed on+":1,"typed+":1,"variable+":1}
finally: {"a":99,"b":98,"passed on":1,"typed":1,"variable":1,"a+":11,"b+":21,"passed on+":1,"typed+":1,"variable+":1,"finally":1,"last":5}
copies: {"a":99,"b":98,"passed on":1,"typed":1,"variable":1,"a+":11,"b+":21,"passed on+":1,"typed+":1,"variable+":1,"finally":1,"last":5}
in a list: {"a":99,"b":98,"passed on":1,"typed":1,"variable":1,"a+":11,"b+":21,"passed on+":1,"typed+":1,"variable+":1,"finally":1,"last":5}
sorted: [1,1,1,1,1,1,1,5,11,21,98,99]
passed on: {"a":1,"b":2,"passed on":1}
typed: {"a":1,"b":2,"passed on":1,"typed":1}
through a variable: {"a":1,"b":2,"passed on":1,"typed":1,"variable":1}
walked by reference: {"a":10,"b":20,"passed on":10,"typed":10,"variable":10}
walked by reference, passed on: {"a":11,"b":21,"passed on":11,"typed":11,"variable":11}
walked by value while it grows: {"a":11,"b":21,"passed on":11,"typed":11,"variable":11,"a+":11,"b+":21,"passed on+":11,"typed+":11,"variable+":11}
an element: {"a":99,"b":21,"passed on":11,"typed":11,"variable":11,"a+":11,"b+":21,"passed on+":11,"typed+":11,"variable+":11}
an element through a static method: {"a":99,"b":98,"passed on":11,"typed":11,"variable":11,"a+":11,"b+":21,"passed on+":11,"typed+":11,"variable+":11}
[Only variable references should be returned by reference]
a condition is no variable: {"a":99,"b":98,"passed on":11,"typed":11,"variable":11,"a+":11,"b+":21,"passed on+":11,"typed+":11,"variable+":11}
finally: {"a":99,"b":98,"passed on":11,"typed":11,"variable":11,"a+":11,"b+":21,"passed on+":11,"typed+":11,"variable+":11,"finally":1,"last":5}
copies: {"a":99,"b":98,"passed on":11,"typed":11,"variable":11,"a+":11,"b+":21,"passed on+":11,"typed+":11,"variable+":11,"finally":1,"last":5}
in a list: {"a":99,"b":98,"passed on":11,"typed":11,"variable":11,"a+":11,"b+":21,"passed on+":11,"typed+":11,"variable+":11,"finally":1,"last":5}
sorted: [1,5,11,11,11,11,11,11,11,21,98,99]
passed on: {"a":1,"b":2,"passed on":2}
typed: {"a":1,"b":2,"passed on":2,"typed":2}
through a variable: {"a":1,"b":2,"passed on":2,"typed":2,"variable":2}
walked by reference: {"a":10,"b":20,"passed on":20,"typed":20,"variable":20}
walked by reference, passed on: {"a":11,"b":21,"passed on":21,"typed":21,"variable":21}
walked by value while it grows: {"a":11,"b":21,"passed on":21,"typed":21,"variable":21,"a+":11,"b+":21,"passed on+":21,"typed+":21,"variable+":21}
an element: {"a":99,"b":21,"passed on":21,"typed":21,"variable":21,"a+":11,"b+":21,"passed on+":21,"typed+":21,"variable+":21}
an element through a static method: {"a":99,"b":98,"passed on":21,"typed":21,"variable":21,"a+":11,"b+":21,"passed on+":21,"typed+":21,"variable+":21}
[Only variable references should be returned by reference]
a condition is no variable: {"a":99,"b":98,"passed on":21,"typed":21,"variable":21,"a+":11,"b+":21,"passed on+":21,"typed+":21,"variable+":21}
finally: {"a":99,"b":98,"passed on":21,"typed":21,"variable":21,"a+":11,"b+":21,"passed on+":21,"typed+":21,"variable+":21,"finally":1,"last":5}
copies: {"a":99,"b":98,"passed on":21,"typed":21,"variable":21,"a+":11,"b+":21,"passed on+":21,"typed+":21,"variable+":21,"finally":1,"last":5}
in a list: {"a":99,"b":98,"passed on":21,"typed":21,"variable":21,"a+":11,"b+":21,"passed on+":21,"typed+":21,"variable+":21,"finally":1,"last":5}
sorted: [1,5,11,21,21,21,21,21,21,21,98,99]
