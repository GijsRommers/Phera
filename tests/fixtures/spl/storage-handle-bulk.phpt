--TEST--
SplObjectStorage bulk operations preserve order, cursor state and getHash calls
--FILE--
<?php
$keys = [];
for ($i=0; $i<12; ++$i) $keys[] = (object)['id'=>$i];
function describe($s) {
    echo 'cursor=', $s->key(), '/', ($s->valid()?$s->current()->id:'-'), ' ';
    foreach ($s as $i=>$o) echo $i,'=', $o->id, ':', $s[$o], ' ';
    echo "|\n";
}
foreach ([range(0, 9),[4, 2, 1, 3, 10, 5, 6, 8]] as $ids) {
    foreach (['addAll','removeAll','removeAllExcept'] as $name) {
        $a = new SplObjectStorage; $b = new SplObjectStorage;
        foreach ($ids as $i) $a[$keys[$i]] = $i;
        foreach ([11, 5, 6, 1] as $i) $b[$keys[$i]] = "v$i";
        $a->seek(2); $b->seek(1);
        echo $name, ' ', $a->$name($b), ' ', $b->key(), ' ';
        describe($a);
        $a[$keys[3]]=99;
        unset($a[$keys[5]]);
        $a->rewind();
        describe($a);
        $a->seek(1);
        echo 'self ', $a->$name($a), ' ';
        describe($a);
    }
}
class HashStore extends SplObjectStorage {
    function getHash(object $o): string { echo "$o->id "; return (string) $o->id; }
}
$a = new HashStore;
$b = new SplObjectStorage;
foreach ([1, 2, 3] as $i) $a[$keys[$i]]=$i;
$b[$keys[3]]=3;
echo $a->removeAll($b), "\n";
--EXPECT--
addAll 11 1 cursor=0/2 0=0:0 1=1:v1 2=2:2 3=3:3 4=4:4 5=5:v5 6=6:v6 7=7:7 8=8:8 9=9:9 10=11:v11 |
cursor=0/0 0=0:0 1=1:v1 2=2:2 3=3:99 4=4:4 5=6:v6 6=7:7 7=8:8 8=9:9 9=11:v11 |
self 10 cursor=0/1 0=0:0 1=1:v1 2=2:2 3=3:99 4=4:4 5=6:v6 6=7:7 7=8:8 8=9:9 9=11:v11 |
removeAll 7 1 cursor=0/0 0=0:0 1=2:2 2=3:3 3=4:4 4=7:7 5=8:8 6=9:9 |
cursor=0/0 0=0:0 1=2:2 2=3:99 3=4:4 4=7:7 5=8:8 6=9:9 |
self 0 cursor=0/- |
removeAllExcept 3 1 cursor=0/1 0=1:1 1=5:5 2=6:6 |
cursor=0/1 0=1:1 1=6:6 2=3:99 |
self 3 cursor=0/1 0=1:1 1=6:6 2=3:99 |
addAll 9 1 cursor=0/1 0=4:4 1=2:2 2=1:v1 3=3:3 4=10:10 5=5:v5 6=6:v6 7=8:8 8=11:v11 |
cursor=0/4 0=4:4 1=2:2 2=1:v1 3=3:99 4=10:10 5=6:v6 6=8:8 7=11:v11 |
self 8 cursor=0/2 0=4:4 1=2:2 2=1:v1 3=3:99 4=10:10 5=6:v6 6=8:8 7=11:v11 |
removeAll 5 1 cursor=0/4 0=4:4 1=2:2 2=3:3 3=10:10 4=8:8 |
cursor=0/4 0=4:4 1=2:2 2=3:99 3=10:10 4=8:8 |
self 0 cursor=0/- |
removeAllExcept 3 1 cursor=0/1 0=1:1 1=5:5 2=6:6 |
cursor=0/1 0=1:1 1=6:6 2=3:99 |
self 3 cursor=0/1 0=1:1 1=6:6 2=3:99 |
1 2 3 3 3 2
