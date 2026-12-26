--TEST--
Nested adapters keep live positions, cached keys, inner mutations and overrides
--FILE--
<?php
$base = new ArrayIterator(['a'=>1, 'b'=>2, 'c'=>3, 'd'=>4, 'e'=>5]);
$inner = new IteratorIterator($base);
$limit = new LimitIterator($inner, 1, 2);
foreach ($limit as $v) {
    echo $limit->getPosition(), ':', $limit->key(), '=', $v, '/', $inner->key(), '/', $base->key(), "\n";
    $base['c'] = 30;
}
echo $limit->getPosition(), '/', $inner->key(), '/', $base->key(), "\n";
foreach ($limit as $key => $value) {
    echo "$key=$value\n";
    if ($value === 30) break;
}
echo $limit->current(), '/', $inner->current(), '/', $base->current(), "\n";
class Custom extends IteratorIterator {
    public function next(): void { echo "next\n"; parent::next(); }
    public function current(): mixed { return parent::current() * 2; }
}
foreach (new LimitIterator(new Custom(new ArrayIterator([1, 2, 3])), 0, 2) as $x) echo "$x\n";
$filter = new CallbackFilterIterator(new ArrayIterator([1, 2, 3, 4]), fn($n) => $n % 2);
foreach ($filter as $v) echo "$v\n";
?>
--EXPECT--
1:b=2/b/b
2:c=30/c/c
3/d/d
b=2
c=30
30/30/30
2
next
4
next
1
3
