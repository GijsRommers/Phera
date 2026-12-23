--TEST--
The trace of code that a built-in runs for an element names the built-in
--FILE--
<?php
class Text {
    function __construct(public string $text) {}
    function __toString(): string {
        echo preg_replace('/^.*\): /m', '', new Exception()->getTraceAsString()), "\n";
        return $this->text;
    }
}
$b = new Text('b');
implode(', ', [$b]);
in_array('b', [$b]);
array_search('b', [$b]);
str_replace([$b], 'x', 'abc');
strtr('abc', ['b' => $b]);
array_combine([$b], [1]);
array_fill_keys([$b], 1);
array_diff([$b], []);
array_diff([$b], ['c']);
array_unique([$b, 'c']);
class Values implements IteratorAggregate, Countable {
    function getIterator(): Iterator { echo new Exception()->getTraceAsString(), "\n"; yield 1; }
    function count(): int { echo new Exception()->getTraceAsString(), "\n"; return 1; }
}
iterator_to_array(new Values);
iterator_count(new Values);
count(new Values);
--EXPECTF--
#0 [internal function]: Text->__toString()
implode(', ', Array)
#2 {main}
#0 [internal function]: Text->__toString()
in_array('b', Array)
#2 {main}
#0 [internal function]: Text->__toString()
array_search('b', Array)
#2 {main}
#0 [internal function]: Text->__toString()
str_replace(Array, 'x', 'abc')
#2 {main}
#0 [internal function]: Text->__toString()
strtr('abc', Array)
#2 {main}
#0 [internal function]: Text->__toString()
array_combine(Array, Array)
#2 {main}
#0 [internal function]: Text->__toString()
array_fill_keys(Array, 1)
#2 {main}
#0 [internal function]: Text->__toString()
array_diff(Array, Array)
#2 {main}
#0 [internal function]: Text->__toString()
array_diff(Array, Array)
#2 {main}
#0 [internal function]: Text->__toString()
array_unique(Array)
#2 {main}
#0 [internal function]: Values->getIterator()
#1 %s(24): iterator_to_array(Object(Values))
#2 {main}
#0 [internal function]: Values->getIterator()
#1 %s(25): iterator_count(Object(Values))
#2 {main}
#0 %s(26): Values->count()
#1 {main}
