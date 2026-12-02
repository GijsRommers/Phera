<?php
// Arguments sent from the interpreter loop: to built-ins the VM answers
// itself (class_exists, is_a, method_exists, is_callable, ...), to variadic
// built-ins, and properties and variables sent by reference.
namespace App;

function show($label, $value) { echo $label, ': ', var_export($value, true), "\n"; }

interface Shape {}
class Box implements Shape {
    public $items = [1, 2, 3];
    public array $typed = [4, 5];
    private $hidden = ['h'];
    public $scalar = 'abc';
    public function method() {}
    public function pop() { return array_pop($this->items); }
    public function popHidden() { return array_pop($this->hidden); }
    public function popTyped() { return array_pop($this->typed); }
    public function shiftOther(Box $other) { return array_shift($other->items); }
    public function popUnset() {
        unset($this->items);
        try {
            return array_pop($this->items);
        } catch (\TypeError $e) {
            return get_class($e) . ': ' . $e->getMessage();
        }
    }
    public function hidden() { return $this->hidden; }
}

class Magic {
    private $data = ['list' => [7, 8]];
    public function __get($name) { echo "__get($name)\n"; return $this->data[$name]; }
    public function popMagic() { return array_pop($this->list); }
}

function intrinsics(string $class, $object, $name) {
    show('class_exists', class_exists($class));
    show('class_exists false', class_exists($class . 'Nope', false));
    show('is_a', is_a($object, $class));
    show('is_a string', is_a($class, Shape::class, true));
    show('method_exists', method_exists($object, $name));
    show('method_exists class', method_exists($class, $name));
    show('is_callable', is_callable([$object, $name]));
    show('is_callable name', [is_callable([$object, $name], false, $callableName), $callableName]);
    show('class_implements', class_implements($object));
    show('array_map', array_map('strtoupper', [$name]));
    show('call_user_func', call_user_func('strrev', $name));
    // an int sent where the built-in converts
    show('is_a int', is_a(5, $class));
    // undefined variable: the warning
    show('undefined', class_exists($undefined));
    // a reference
    $alias = $class;
    $r = &$alias;
    show('reference', class_exists($r));
    // extract takes its array by reference when it is a variable
    $vars = ['extracted' => 1];
    extract($vars);
    show('extract', $extracted);
    // named arguments
    show('named', class_exists(autoload: false, class: $class));
}
intrinsics(Box::class, new Box, 'method');

function variadic() {
    $a = [1, 2];
    $b = ['x' => 3];
    $c = [4];
    show('merge 2', array_merge($a, $b));
    show('merge 3', array_merge($a, $b, $c));
    show('merge 0', array_merge());
    show('max', max(3, 9, 4));
    show('sprintf', sprintf('%s-%d-%s', 'a', 5, 'b'));
    // a non-array: the error
    try {
        array_merge($a, 'nope');
    } catch (\TypeError $e) {
        echo get_class($e), ': ', $e->getMessage(), "\n";
    }
    // array_push: by-reference first, variadic values
    array_push($a, 9, 10);
    show('push', $a);
}
variadic();

function properties() {
    $box = new Box;
    show('pop', [$box->pop(), $box->items]);
    show('pop hidden', [$box->popHidden(), $box->hidden()]);
    show('pop typed', [$box->popTyped(), $box->typed]);
    show('shift other', [$box->shiftOther($box), $box->items]);
    $copy = clone $box;
    $copy->pop();
    show('clone independent', [$box->items, $copy->items]);
    show('pop unset', $box->popUnset());
    $magic = new Magic;
    try {
        show('pop magic', $magic->popMagic());
    } catch (\Error $e) {
        echo get_class($e), ': ', $e->getMessage(), "\n";
    }
    // a scalar property sent by reference to a by-reference parameter
    $box2 = new Box;
    settype($box2->scalar, 'array');
    show('settype', $box2->scalar);
    // a property sent by reference to a PHP function
    $box3 = new Box;
    appendTo($box3->items, 'z');
    show('php by ref', $box3->items);
    // object stored in a local
    $local = new Box;
    show('local object', [array_pop($local->items), $local->items]);
}
function appendTo(&$list, $value) { $list[] = $value; }
properties();

// evaluation order: the arguments are evaluated left to right
function trace($label, $value) { echo "eval $label\n"; return $value; }
function order() {
    $box = new Box;
    show('order', in_array(trace('needle', 2), trace('haystack', $box->items), true));
    show('order merge', array_merge(trace('a', [1]), trace('b', [2])));
}
order();
