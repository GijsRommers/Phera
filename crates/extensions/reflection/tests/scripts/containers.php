<?php
$input = ['a' => 1, 'b' => 2];
foreach ([ArrayObject::class, ArrayIterator::class] as $class) {
    $container = new $class($input, ArrayObject::ARRAY_AS_PROPS);
    $container['c'] = 3;
    var_dump($input, $container->getArrayCopy(), $container->getFlags());
    $container->__construct([3]);
    var_dump($container->getArrayCopy());
}
ob_start();
echo 'outer';
ob_start();
echo "inner\x00";
$len = ob_get_length();
$level = ob_get_level();
$contents = ob_get_contents();
$inner = ob_get_clean();
ob_start(fn($bytes, $phase) => strtoupper($bytes));
echo 'handler';
ob_end_flush();
$outer = ob_get_clean();
var_dump($level, $len, $contents, $inner, $outer);
