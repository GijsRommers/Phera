--TEST--
Unary built-ins release temporary arguments in order and leave referenced locals intact
--FILE--
<?php
declare(strict_types=1);

class Items implements Countable {
    function __construct(private string $label) {}
    function count(): int {
        echo "count $this->label\n";
        if ($this->label === 'bad') throw new Exception('bad');
        return 2;
    }
    function __destruct() { echo "drop $this->label\n"; }
}

function &borrow(&$x) { return $x; }
function makeItems($label) { return new Items($label); }
function probe(&$s) {
    var_dump(strlen(strtolower(borrow($s))), $s);
    $name = 's';
    var_dump(is_string($$name), get_defined_vars()['s']);
    var_dump(count(makeItems('ok')));
    try {
        count(makeItems('bad'));
    } catch (Exception $e) {
        echo "caught ", $e->getMessage(), "\n";
    } finally {
        echo "finally\n";
    }
}
$s = 'ABC';
probe($s);
var_dump($s);
function gen() { yield strlen((yield 'ready')); }
$g = gen();
var_dump($g->current(), $g->send('hello'));
?>
--EXPECT--
int(3)
string(3) "ABC"
bool(true)
string(3) "ABC"
count ok
drop ok
int(2)
count bad
drop bad
caught bad
finally
string(3) "ABC"
string(5) "ready"
int(5)
