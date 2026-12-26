--TEST--
SplFixedArray reads the live size and values and keeps nested cursors independent
--FILE--
<?php
$a = SplFixedArray::fromArray(['a',null,'c']);
foreach ($a as $k => $v) {
    echo "$k=$v\n";
    if ($k === 0) {
        $a->setSize(4);
        $a[2] = 'new';
        $a[3] = 'd';
        foreach ($a as $i => $x) echo "inner $i=$x\n";
    }
    if ($k === 2) $a->setSize(2);
}
foreach ($a as $v) echo "again=$v\n";
?>
--EXPECT--
0=a
inner 0=a
inner 1=
inner 2=new
inner 3=d
1=
2=new
again=a
again=
