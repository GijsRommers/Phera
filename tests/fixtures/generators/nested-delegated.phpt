--TEST--
A nested foreach can resume a delegated generator up to a callback and a throw
--FILE--
<?php
function counted() {
    yield 11 => 1;
    yield 12 => 2;
    echo "call once\n";
    yield 13 => 3;
    return 17;
}
function forward($items) {
    return yield from $items;
}
$numbers = counted();
$view = forward(forward($numbers));
foreach (addOne($view) as $k => $v) {
    echo "$k=$v/", $numbers->current(), "\n";
}
echo $view->getReturn(), "\n";

function source() {
    try {
        yield 'a' => 1;
        yield 'b' => 2;
        echo "callback\n";
        yield 'c' => 3;
        throw new RuntimeException("stop");
    } finally {
        echo "source done\n";
    }
}
function relay($items) {
    try {
        yield from $items;
    } finally {
        echo "relay done\n";
    }
}
function addOne($items) {
    try {
        foreach ($items as $k => $v) yield $k => $v + 1;
    } catch (RuntimeException $e) {
        echo $e->getMessage(), "\n";
    }
    yield 'd' => 5;
}
$leaf = source();
$wrapper = relay(relay($leaf));
foreach (addOne($wrapper) as $key => $value) {
    echo "$key=$value/", $wrapper->current(), '/', $leaf->current(), "\n";
}
?>
--EXPECT--
11=2/1
12=3/2
call once
13=4/3
d=5/
17
a=2/1/1
b=3/2/2
callback
c=4/3/3
source done
relay done
relay done
stop
d=5//
