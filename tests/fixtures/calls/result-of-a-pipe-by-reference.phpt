--TEST--
A by-reference parameter takes the result of a pipe into a call with a notice
--FILE--
<?php
function show(&$x) { echo json_encode($x), "\n"; }
$k = ['a' => [1, 2]];
$f = 'array_values';
show($k |> array_values(...));
show($k |> $f);
show($k |> (fn($x) => $x['a']));
foreach (['$k |> count(...)', '"q" |> strval(...)', 'count(...)', '$k |> array_keys(...) |> count(...)'] as $code) {
    try {
        eval("show($code);");
    } catch (Error $e) {
        echo $code, ': ', $e->getMessage(), "\n";
    }
}
--EXPECTF--

Notice: Only variables should be passed by reference in %s on line 5
[[1,2]]

Notice: Only variables should be passed by reference in %s on line 6
[[1,2]]

Notice: Only variables should be passed by reference in %s on line 7
[1,2]
$k |> count(...): show(): Argument #1 ($x) could not be passed by reference
"q" |> strval(...): show(): Argument #1 ($x) could not be passed by reference
count(...): show(): Argument #1 ($x) could not be passed by reference
$k |> array_keys(...) |> count(...): show(): Argument #1 ($x) could not be passed by reference
