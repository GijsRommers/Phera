--TEST--
A condition `true ?: $value` in a hot loop
--FILE--
<?php
function first($o) { $n = $c = 0; while ($c++ < 5 && (true ?: $o)) { $n += 1; } return $n; }
function second($o) { $n = $c = 0; while ($c < 5 && (7 ?: $o)) { $n += 1; $c++; } return $n; }
function third($o) { $n = 0; for ($i = 0; $i < 5 && (true ?: $o); $i++) { $n += $i; } return $n; }
function fourth($o) { $n = $c = 0; while ($c++ < 5 && ($c === 3 ? true : $o)) { $n += 1; } return $n; }
function fifth($o) { $c = 0; do { $c++; } while ($c < 5 && (true ?: $o)); return $c; }
for ($i = 0; $i < 300; $i++) {
    $all = [first(0), second(0), third(0), fourth(0), fourth(1), fifth(0)];
}
echo json_encode($all), "\n";
--EXPECT--
[5,5,10,0,5,5]
