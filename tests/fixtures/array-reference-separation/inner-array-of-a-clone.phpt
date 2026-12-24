--TEST--
By-reference changes of an inner array stay out of earlier copies
--FILE--
<?php
// A by-reference change of an inner array stays out of an earlier copy.
class Lists {
    public private(set) array $guarded = ['k' => [2]];
    public array $open = ['k' => [2]];
    function show(string $title, Lists $copy) { echo $title, ' ', json_encode([$this, $copy]), "\n"; }
    function walk() {
        $add = function (&$value) { $value++; };
        for ($i = 0; $i < 2; $i++) {
            $copy = clone $this;
            array_walk($this->guarded['k'], $add); array_walk($this->open['k'], $add);
            $this->show('array_walk', $copy);
        }
    }
    function loop() {
        for ($i = 0; $i < 2; $i++) {
            $copy = clone $this;
            foreach ($this->guarded['k'] as &$value) $value++;
            unset($value);
            foreach ($this->open['k'] as &$value) $value++;
            unset($value);
            $this->show('foreach', $copy);
        }
    }
    function reference() {
        $element = &$this->guarded['k'][0]; unset($element);
        $copy = clone $this;
        $element = &$this->guarded['k'][0]; $element = 7;
        $this->show('reference', $copy);
    }
}
(new Lists)->walk(); (new Lists)->loop(); (new Lists)->reference();
--EXPECT--
array_walk [{"guarded":{"k":[3]},"open":{"k":[3]}},{"guarded":{"k":[2]},"open":{"k":[2]}}]
array_walk [{"guarded":{"k":[4]},"open":{"k":[4]}},{"guarded":{"k":[3]},"open":{"k":[3]}}]
foreach [{"guarded":{"k":[3]},"open":{"k":[3]}},{"guarded":{"k":[2]},"open":{"k":[2]}}]
foreach [{"guarded":{"k":[4]},"open":{"k":[4]}},{"guarded":{"k":[3]},"open":{"k":[3]}}]
reference [{"guarded":{"k":[7]},"open":{"k":[2]}},{"guarded":{"k":[2]},"open":{"k":[2]}}]
