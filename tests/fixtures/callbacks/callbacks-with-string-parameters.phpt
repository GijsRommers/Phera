--TEST--
A callback with a string parameter converts an object before it runs
--FILE--
<?php
// A callback with a string parameter gets the text of an object that has
// __toString(), which runs before the callback is entered.
class Text {
    function __construct(public $text) {}
    function __toString(): string {
        echo "[$this->text]";
        return $this->text;
    }
}
class Refused {
    function __toString(): string { throw new Exception('refused'); }
}
class Handler {
    function __invoke(string $a) { return $a; }
    function method(string $a) { return $a; }
    static function call(string $a) { return $a; }
}
function joined(string $a, ?string $b = null) { return "$a|$b"; }
$one = new Text('one');
$two = new Text('two');
$tests = [
    'array_map' => fn () => array_map('joined', [$one, 'plain', $two]),
    'array_map of two' => fn () => array_map('joined', [$one, 'plain'], ['x', $two]),
    'array_map of three' => fn () => array_map(fn (string $a, string $b, string $c) => $a . $b . $c, [$one], ['x'], [$two]),
    'array_map with keys' => fn () => array_map(fn (string $a) => $a, ['k' => $one]),
    'array_map with a union' => fn () => array_map(fn (int|string $a) => $a, [$one]),
    'array_map of methods' => fn () => [array_map(new Handler, [$one]), array_map([new Handler, 'method'], [$one]), array_map('Handler::call', [$one]), array_map((new Handler)->method(...), [$one])],
    'array_map in array_map' => fn () => array_map(fn (string $a) => array_map(fn (string $b) => $a . $b, [$two]), [$one, $two]),
    'array_filter' => fn () => count(array_filter([$one, 'plain'], fn (string $a) => $a === 'one')),
    'array_filter with keys' => fn () => count(array_filter([$one, 'plain'], fn (string $a, $key) => $a === 'one', ARRAY_FILTER_USE_BOTH)),
    'array_reduce' => fn () => array_reduce([$one, 'plain'], fn (string $sum, string $a) => $sum . $a, $two),
    'usort' => function () use ($one, $two) {
        $values = [$two, $one];
        usort($values, fn (string $a, string $b) => $a <=> $b);
        return $values[0]->text;
    },
    'uasort' => function () use ($one, $two) {
        $values = [$two, $one];
        uasort($values, fn (string $a, string $b) => $a <=> $b);
        return array_keys($values);
    },
    'array_walk' => function () use ($one) {
        $values = [$one];
        return array_walk($values, function (string $value) { echo $value; });
    },
    'call_user_func' => fn () => \call_user_func('joined', $one, $two),
    'array_find' => fn () => array_find([$one], fn (string $a) => $a === 'one')->text,
    'array_map that throws' => fn () => array_map('joined', [$one, new Refused, $two]),
    'usort that throws' => function () {
        $values = [new Refused, new Refused];
        usort($values, 'joined');
    },
];
foreach ($tests as $name => $test) {
    echo $name, ': ';
    try {
        echo json_encode($test()), "\n";
    } catch (Throwable $error) {
        echo get_class($error), ' ', $error->getMessage(), "\n";
    }
}
--EXPECT--
array_map: [one][two]["one|","plain|","two|"]
array_map of two: [one][two]["one|x","plain|two"]
array_map of three: [one][two]["onextwo"]
array_map with keys: [one]{"k":"one"}
array_map with a union: [one]["one"]
array_map of methods: [one][one][one][one][["one"],["one"],["one"],["one"]]
array_map in array_map: [one][two][two][two][["onetwo"],["twotwo"]]
array_filter: [one]1
array_filter with keys: [one]1
array_reduce: [two][one]"twooneplain"
usort: [two][one]"one"
uasort: [two][one][1,0]
array_walk: [one]onetrue
call_user_func: [one][two]"one|two"
array_find: [one]"one"
array_map that throws: [one]Exception refused
usort that throws: Exception refused
