--TEST--
$this is restored after a free function and after rebinding a closure
--FILE--
<?php
function outside() {
    var_dump(isset($this), empty($this));
    try {
        echo $this->id;
    } catch (Error $e) {
        echo $e->getMessage(), "\n";
    }
}
class Receiver {
    public function __construct(public int $id) {}
    public function probe(): Closure {
        $copy = $this;
        outside();
        var_dump($copy === $this, isset($this), empty($this));
        return function () {
            return $this;
        };
    }
}
$one = new Receiver(1);
$two = new Receiver(2);
$read = $one->probe();
var_dump($read() === $one, $read->call($two) === $two, $read() === $one);
outside();
--EXPECT--
bool(false)
bool(true)
Using $this when not in object context
bool(true)
bool(true)
bool(false)
bool(true)
bool(true)
bool(true)
bool(false)
bool(true)
Using $this when not in object context
