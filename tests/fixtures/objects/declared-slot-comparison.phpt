--TEST--
Object comparison uses declared order, scalar coercion and identity and falls back for live properties
--FILE--
<?php
#[AllowDynamicProperties]
class Record {
    public function __construct(private int $group, public mixed $key, public mixed $tail) {}
}
function compareRecords(Record $a, Record $b) {
    echo $a <=> $b, ' ', (int)($a == $b), (int)($a != $b), (int)($a < $b),
        (int)($a <= $b), (int)($a > $b), (int)($a >= $b), "\n";
}
$a = new Record(1, '02', false);
$b = new Record(1, '2', null);
compareRecords($a, $b);
compareRecords($a, new Record(1, '10', true));
compareRecords(new Record(2, '0', false), $a);
$a->tail = NAN;
compareRecords($a, $a);
$a->tail = null;
$b->extra = 1;
compareRecords($a, $b);
$a->label = 'row';
$a->extra = '01';
$b->label = 'row';
compareRecords($a, $b);
$b->extra = 2;
compareRecords($a, $b);
unset($a->extra, $a->label, $b->extra, $b->label);
$key = '4';
$b->key =& $key;
compareRecords($a, $b);
$key = '2';
compareRecords($a, $b);
$a->tail = $a;
$b->tail = $b;
try { var_dump($a == $b); } catch (Error $e) { echo $e->getMessage(), "\n"; }
try { var_dump($a <=> $b); } catch (Error $e) { echo $e->getMessage(), "\n"; }
--EXPECT--
0 100101
-1 011100
1 010011
0 100101
-1 011100
0 100101
-1 011100
-1 011100
0 100101
Nesting level too deep - recursive dependency?
Nesting level too deep - recursive dependency?
