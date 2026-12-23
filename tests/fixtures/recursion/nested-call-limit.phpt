--TEST--
A call that is nested too deep does not go on elsewhere
--FILE--
<?php
class Node {
    static $calls;
    function __get($name) { self::$calls++; return (new Node)->$name; }
    function __invoke() { self::$calls++; $a = [1, 2]; usort($a, new Node); return 0; }
    function __clone() { self::$calls++; clone $this; }
    static function __callStatic($name, $arguments) {
        self::$calls++;
        return array_map(fn () => Node::$name(), [1]);
    }
}
$node = new Node;
foreach ([
    fn () => $node->name,
    fn () => $node(),
    fn () => clone $node,
    fn () => Node::name(),
] as $endless) {
    Node::$calls = 0;
    try {
        $endless();
    } catch (Error $error) {
        echo get_class($error), ' on line ', $error->getLine(), ' ';
    }
    var_dump(Node::$calls > 1000 && Node::$calls < 17000);
}
--EXPECTF--
Error on line 4 bool(true)
Error on line 5 bool(true)
Error on line 6 bool(true)
Error on line 9 bool(true)
