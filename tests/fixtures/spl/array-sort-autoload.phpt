--TEST--
ArrayObject and ArrayIterator autoload string and array comparators before validation
--FILE--
<?php
spl_autoload_register(function ($class) {
    echo "loading $class\n";
    eval('class '.$class.' { static function go($x, $y) { return $x <=> $y; } }');
});
$i = 0;
foreach ([new ArrayObject(['a' => 2, 'b' => 1]), new ArrayIterator(['a' => 2, 'b' => 1])] as $object) {
    $object->uasort('Lazy'.++$i.'::go');
    echo json_encode($object->getArrayCopy()), "\n";
    $object->uksort(['Lazy'.++$i, 'go']);
    echo json_encode($object->getArrayCopy()), "\n";
}
--EXPECT--
loading Lazy1
{"b":1,"a":2}
loading Lazy2
{"a":2,"b":1}
loading Lazy3
{"b":1,"a":2}
loading Lazy4
{"a":2,"b":1}
