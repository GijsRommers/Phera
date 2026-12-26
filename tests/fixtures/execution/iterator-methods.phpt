--TEST--
Iterators re-read declared properties and only commit next once across fallback
--FILE--
<?php
class Steps implements Iterator {
    public int $index = 0;
    private int $stop = 5;
    public function rewind(): void { $this->index = 0; }
    public function valid(): bool { return $this->index < $this->stop; }
    public function next(): void { $this->index++; }
    public function key(): int { return $this->index; }
    public function current(): int { return $this->index * 2; }
}
class More extends Steps {
    private int $stop = 1;
}
$rows = new More;
foreach ($rows as $k => $v) {
    echo "$k=$v\n";
    if ($k === 1) $rows->index++;
    if ($k === 3) $alias =& $rows->index;
}
echo "end=$alias\n";
class Keys extends Steps {
    public function key(): int {
        echo "key $this->index\n";
        if ($this->index === 2) throw new Exception('done');
        return $this->index;
    }
}
$rows = new Keys;
foreach ($rows as $v) { if ($v === 4) break; }
echo "break=$rows->index\n";
try { foreach ($rows as $k => $v) echo "$k:$v\n"; }
catch (Exception $e) { echo $e->getMessage(), " at $rows->index\n"; }
class Down implements Iterator {
    public int $n = 0;
    public function rewind(): void { $this->n = 3; }
    public function valid(): bool { return $this->n > 0; }
    public function key(): int { return $this->n - 1; }
    public function current(): int { return $this->n; }
    public function next(): void { --$this->n; }
}
$down = new Down;
foreach ($down as $k => $v) echo "$k=$v\n";
echo "end=$down->n\n";
?>
--EXPECT--
0=0
1=2
3=6
4=8
end=5
break=2
key 0
0:0
key 1
1:2
key 2
done at 2
2=3
1=2
0=1
end=0
