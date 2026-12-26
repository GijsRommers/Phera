--TEST--
Iterator methods distinguish falling through from returning null
--FILE--
<?php
class MissingKey implements Iterator {
    public int $i = 0;
    public function rewind(): void { $this->i = 0; }
    public function valid(): bool { return $this->i < 2; }
    public function current(): mixed { return null; }
    public function key(): ?int { if ($this->i === 0) return null; }
    public function next(): void { ++$this->i; }
}
class MissingValue extends MissingKey {
    public function current(): mixed {}
}
class MissingAfterWrite extends MissingKey {
    public function current(): mixed { ++$this->i; }
}
foreach ([new MissingKey, new MissingValue, new MissingAfterWrite] as $it) {
    try {
        foreach ($it as $key => $value) var_dump($key, $value);
    } catch (TypeError $e) {
        echo $e->getMessage(), " at ", $it->i, "\n";
    }
}
--EXPECT--
NULL
NULL
MissingKey::key(): Return value must be of type ?int, none returned at 1
MissingValue::current(): Return value must be of type mixed, none returned at 0
MissingAfterWrite::current(): Return value must be of type mixed, none returned at 1
