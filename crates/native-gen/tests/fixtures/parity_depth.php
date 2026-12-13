<?php
function descend($n) {
    if ($n === 0) return 1;
    return 1 + descend($n - 1);
}
for ($n = 4; $n <= 8; ++$n) {
    try { echo descend($n); }
    catch (Error $e) { echo 'limit'; }
    echo "\n";
}
