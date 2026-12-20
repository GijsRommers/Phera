--TEST--
Generators skip discarded sends without losing used results, keys, COW or cleanup
--FILE--
<?php
function answers() {
    try {
        yield 'ignored' => 1;
        $first = yield 'kept' => 2;
        $first[] = 'new';
        yield 'copy' => $first;
        for ($i = 0; $i < 30000; ++$i) {}
        yield 'after' => $i;
        return $first[0];
    } finally { echo "done\n"; }
}
function relay() { return yield from answers(); }
class Last {
    public function __destruct() { echo "drop\n"; }
}
foreach ([answers(), relay()] as $g) {
    $value = ['old'];
    $ref =& $value;
    var_dump($g->current(), $g->send($ref), $g->key(), $g->send($ref), $value);
    var_dump($g->send(new Last), $g->key());
    $g->next();
    var_dump($g->getReturn());
}
function pair() {
    yield 1;
    yield 2;
    throw new Exception('end');
}
$p = pair();
$p->rewind();
var_dump($p->send([new stdClass]));
try { $p->send(3); } catch (Exception $e) { echo $e->getMessage(), "\n"; }
--EXPECT--
int(1)
int(2)
string(4) "kept"
array(2) {
  [0]=>
  string(3) "old"
  [1]=>
  string(3) "new"
}
array(1) {
  [0]=>
  string(3) "old"
}
drop
int(30000)
string(5) "after"
done
string(3) "old"
int(1)
int(2)
string(4) "kept"
array(2) {
  [0]=>
  string(3) "old"
  [1]=>
  string(3) "new"
}
array(1) {
  [0]=>
  string(3) "old"
}
drop
int(30000)
string(5) "after"
done
string(3) "old"
int(2)
end
