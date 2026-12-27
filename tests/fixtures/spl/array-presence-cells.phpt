--TEST--
SPL array dimension and method reads distinguish missing keys from null cells
--FILE--
<?php
set_error_handler(function ($err, $message) { echo $message, " "; });
foreach ([new ArrayObject, new ArrayIterator] as $a) {
    $a[2]=null; $a['02']='leading'; $a['key']=4;
    $x =& $a['key'];
    foreach (['2', '02', 2, 'key', 'absent'] as $i) {
        echo $i,' ', (int)isset($a[$i]), (int)$a->offsetExists($i), ' ',json_encode($a->offsetGet($i)),"\n";
    }
    $x = null;
    var_dump(isset($a['key']), $a->offsetExists('key'));
}
class SpecialIter extends ArrayIterator {
    public function offsetExists(mixed $i): bool {echo "exists "; return true;}
    public function offsetGet(mixed $i): mixed {echo "get "; return 123;}
}
$s=new SpecialIter;
var_dump(isset($s[4]),$s[4]);
--EXPECT--
2 01 null
02 11 "leading"
2 01 null
key 11 4
absent 00 Undefined array key "absent" null
bool(true)
bool(true)
2 01 null
02 11 "leading"
2 01 null
key 11 4
absent 00 Undefined array key "absent" null
bool(true)
bool(true)
exists get bool(true)
int(123)
