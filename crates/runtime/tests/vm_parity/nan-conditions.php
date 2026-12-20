<?php
// PHP 8.5 warns wherever NAN decides a condition.
function decide(float $number): void
{
    echo $number ? 'true' : 'false', "\n";
    if ($number) {
        echo "taken\n";
    }
    var_dump(!$number, (bool) $number, $number && true);
}

decide(NAN);
decide(0.5);
