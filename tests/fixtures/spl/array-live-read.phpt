--TEST--
ArrayObject and ArrayIterator normalize borrowed keys and observe live changes
--FILE--
<?php
$inner = [1, 2, 3];
foreach ([ArrayIterator::class, ArrayObject::class] as $class) {
    $source = new $class($inner);
    $source[] = 4;
    $source[2] = 9;
    $source['02'] = 'leading';
    $source['name'] = 'string';
    $source['-1'] = 8;
    $source['-0'] = 7;
    foreach (['0','02',2,'-0',-1,'name'] as $k) echo "$k=", $source[$k], " ";
    echo $source->count(), "\n";
    $live = $source instanceof ArrayObject ? $source->getIterator() : $source;
    foreach ($live as $k=>$v) {
        echo "$k=$v ";
        if ($k === 0) { unset($source[1]); $source[] = 5; }
    }
    echo "|",json_encode($inner), "\n";
    $copy = $source->getArrayCopy();
    $source[0] = 42;
    echo $copy[0], "|", $source[0], "\n";
}
--EXPECT--
0=1 02=leading 2=9 -0=7 -1=8 name=string 8
0=1 2=9 3=4 02=leading name=string -1=8 -0=7 4=5 |[1,2,3]
1|42
0=1 02=leading 2=9 -0=7 -1=8 name=string 8
0=1 2=9 3=4 02=leading name=string -1=8 -0=7 4=5 |[1,2,3]
1|42
