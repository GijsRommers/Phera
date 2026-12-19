<?php
// Only the innermost forwarding call can finish without a PHP frame.
class Wrap
{
    function outer($n) { return $this->middle($n); }
    function middle($n) { return $this->inner($n); }
    function inner($n) { return $this->add($n); }
    function add($n) { return $n + 3; }
}

function run($wrap)
{
    $sum = 0;
    for ($i = 0; $i < 500000; ++$i) {
        $sum += $wrap->outer($i);
    }
    echo $sum, "\n";
}

run(new Wrap);
