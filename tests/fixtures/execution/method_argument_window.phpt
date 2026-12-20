--TEST--
Direct method entry preserves earlier arguments when a later argument requires normal binding
--FILE--
<?php
class Token {
    function __construct(public int $id) {}
    function __destruct() { echo "drop $this->id\n"; }
}
class Reader {
    function read(Token $t, int $n, float $scale = 2): string {
        $n++;
        return "$t->id/" . func_num_args() . "/$n/$scale";
    }
}
class OtherReader extends Reader {
    function read(Token $t, int $n, float $scale = 3): string {
        return "other/$t->id/$n/$scale";
    }
}
function send(Reader $r, $i, $value) {
    $t = new Token($i);
    if ($i === 4) $alias =& $value;
    try {
        echo $r->read($t, $value), "\n";
        echo $r->read($t, $value, 4), "\n";
    } catch (TypeError $e) {
        echo explode(', called in ', $e->getMessage())[0], "\n";
    }
    if (isset($alias)) echo "caller $alias\n";
}
$r = new Reader;
foreach ([1, 2, '3', [], 4, 5, 6, 7] as $i => $value) {
    send($i === 6 ? new OtherReader : $r, $i, $value);
}
--EXPECT--
0/2/2/2
0/3/2/4
drop 0
1/2/3/2
1/3/3/4
drop 1
2/2/4/2
2/3/4/4
drop 2
Reader::read(): Argument #2 ($n) must be of type int, array given
drop 3
4/2/5/2
4/3/5/4
caller 4
drop 4
5/2/6/2
5/3/6/4
drop 5
other/6/6/3
other/6/6/4
drop 6
7/2/8/2
7/3/8/4
drop 7
