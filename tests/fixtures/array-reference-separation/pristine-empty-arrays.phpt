--TEST--
Shared empty arrays preserve PHP copy-on-write, reference, union and dump behavior
--FILE--
<?php
function empty_array_result(array $items = []): array {
    return $items;
}

$first = empty_array_result();
$second = empty_array_result();
$byReference =& $first;
$byReference[] = 'first';
echo serialize([$first, $second, [], []]), "\n";
var_dump($second === [], empty_array_result() === []);
function dump_empty_results(array $array): void {
    debug_zval_dump($array, array_values($array), array_keys($array), array_filter($array));
    debug_zval_dump(array_filter($array, fn($item) => throw new Exception('no items')));
}
dump_empty_results($second);

$history = [9 => 1];
unset($history[9]);
$left = $history + $second;
$right = $second + $history;
$left[] = 'history';
$right[] = 'fresh';
echo json_encode([$left, $right]), "\n";

$source = [10, 20, 30];
next($source);
$union = $second + $source;
var_dump(key($source), key($union));
$union[] = 40;
echo json_encode([$source, $union]), "\n";

$source = ['value' => 1];
$alias =& $source['value'];
unset($alias);
$copy = $source + $second;
$alias =& $source['value'];
$alias = 2;
var_dump($copy['value'], $source['value']);
$withAlias = $second + $source;
$alias = 3;
var_dump($withAlias['value']);

$left = ['left' => 1, 'same' => 2];
$before = $left;
$left += ['same' => 3, 'right' => 4];
$left += $left;
echo json_encode([$before, $left]), "\n";

class EmptyArrayChild {
    public array $empty = [];
    public ?self $cycle = null;
    public function __destruct() { echo "destroyed\n"; }
}
$object = new EmptyArrayChild();
$weak = WeakReference::create($object);
$object->cycle = $object;
unset($object);
gc_collect_cycles();
var_dump($weak->get(), $second);

$empty = '';
$text = implode('', ['he', "l\0o"]);
$copy = $empty . $text;
$text .= $empty;
$emptyAlias =& $empty;
$emptyAlias .= $text;
var_dump($empty === $text, bin2hex($copy), bin2hex("{$empty}{$copy}"));
$digit = 4;
debug_zval_dump((string) $digit, '' . $digit, $digit . '');
--EXPECT--
a:4:{i:0;a:1:{i:0;s:5:"first";}i:1;a:0:{}i:2;a:0:{}i:3;a:0:{}}
bool(true)
bool(true)
array(0) interned {
}
array(0) interned {
}
array(0) interned {
}
array(0) interned {
}
array(0) interned {
}
[{"10":"history"},["fresh"]]
int(1)
int(0)
[[10,20,30],[10,20,30,40]]
int(1)
int(2)
int(3)
[{"left":1,"same":2},{"left":1,"same":2,"right":4}]
destroyed
NULL
array(0) {
}
bool(true)
string(10) "68656c006f"
string(20) "68656c006f68656c006f"
string(1) "4" interned
string(1) "4" interned
string(1) "4" interned
