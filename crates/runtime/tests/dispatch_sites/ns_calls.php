<?php
namespace App;

function helper_global_caller($x) { return \strtoupper(helper($x)); }
function run($x) { return strlen($x); }
function other($x) { return strlen($x); }
function third($x) { return strlen($x); }
function natives($v) {
    return [is_string($v), is_array($v), count((array) $v), sprintf('%s-%d', 'n', 5), in_array(1, [1, 2], true)];
}
for ($i = 0; $i < 3; $i++) {
    echo run('abc'), ' ', run('abcd'), "\n";
    echo json_encode(natives('x')), json_encode(natives([1, 2])), "\n";
}
echo other('abc'), "\n";
eval('namespace App; function strlen($x) { return "ns:" . \strlen($x); }');
for ($i = 0; $i < 3; $i++) {
    // run and other bound \strlen before App\strlen existed: they keep it.
    echo run('abc'), ' ', other('ab'), ' ', third('abcd'), "\n";
}
// A global user function reached through the fallback.
eval('function helper($x) { return "h:" . $x; }');
echo helper_global_caller('q'), "\n";
for ($i = 0; $i < 3; $i++) { echo helper('z'), "\n"; }
eval('namespace App; function helper($x) { return "nsh:" . $x; }');
for ($i = 0; $i < 3; $i++) { echo helper_global_caller('r'), ' ', helper('w'), "\n"; }
// Calls in a loop in top-level namespaced code.
$total = 0;
for ($i = 0; $i < 5; $i++) { $total += count([1, 2, 3]) + abs(-$i); }
echo $total, "\n";
