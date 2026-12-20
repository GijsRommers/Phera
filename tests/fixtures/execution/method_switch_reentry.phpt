--TEST--
Nested method returns preserve finally, exception frames and destructor reentry
--FILE--
<?php
class SwitchLeaf {
    function apply(int $value): int {
        if ($value < 0) throw new Exception("negative");
        return $value + 1;
    }
}
class SwitchCaller {
    function forward($leaf, $value): int {
        return $leaf->apply($value);
    }
    function run($leaf, &$value): int {
        try {
            return $this->forward($leaf, $value);
        } finally {
            $value++;
        }
    }
}
class SwitchDrop {
    function __construct(private $caller, private $leaf) {}
    function __destruct() {
        echo "drop ", $this->caller->forward($this->leaf, 8), "\n";
    }
}
$caller = new SwitchCaller;
$leaf = new SwitchLeaf;
foreach ([1, "2", -1, 4] as $n) {
    $drop = new SwitchDrop($caller, $leaf);
    $alias =& $n;
    try {
        $drop = $caller->run($leaf, $alias);
        echo "result $drop\n";
    } catch (Exception $e) {
        echo $e->getMessage(), " ";
        foreach ($e->getTrace() as $frame) echo $frame['function'], " ";
        echo "\n";
    }
    echo "after $n\n";
    unset($drop, $alias);
}
--EXPECT--
drop 9
result 2
after 2
drop 9
result 3
after 3
negative apply forward run 
after 0
drop 9
drop 9
result 5
after 5
