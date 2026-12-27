--TEST--
A foreach with only local targets needs no extra register for iterator method results
--FILE--
<?php
class Logged implements Iterator {
    private int $i = 0;
    public function rewind(): void { echo "rewind\n"; $this->i = 0; }
    public function valid(): bool { return $this->i < 2; }
    public function current(): int { echo "read $this->i\n"; return $this->i; }
    public function key(): int { echo "key $this->i\n"; return $this->i; }
    public function next(): void { echo "next\n"; ++$this->i; }
}
function lastValue(Iterator $it) {
    foreach ($it as $value) {}
    return $value;
}
function lastKey(Iterator $it) {
    foreach ($it as $key => $value) {}
    return $key;
}
$it = new Logged;
var_dump(lastValue($it), lastKey($it));
--EXPECT--
rewind
read 0
next
read 1
next
rewind
read 0
key 0
next
read 1
key 1
next
int(1)
int(1)
