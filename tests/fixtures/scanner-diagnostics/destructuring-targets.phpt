--TEST--
What a destructuring target may contain
--FILE--
<?php
// Every case is a compile error or none, so each one gets its own process.
function compile(string $code): string
{
    $file = tempnam(sys_get_temp_dir(), 'target');
    file_put_contents($file, "<?php echo 'compiled'; exit;\n$code\n");
    $process = proc_open([PHP_BINARY, $file], [1 => ['pipe', 'w'], 2 => ['pipe', 'w']], $pipes);
    $output = stream_get_contents($pipes[1]);
    proc_close($process);
    unlink($file);
    return preg_match('/error: +(.*) in .* on line (\d+)/', $output, $match) ? "$match[1] @$match[2]" : $output;
}

$targets = [
    '[$a, [$b]]', 'list($a, list($b))', '[$a, list($b)]', 'list($a, [$b])', '["a" => $a, "b" => list($b)]', '[$a, array($b)]', '[($a), ([$b])]', '[$a, (Array($b))]',
    '[]', 'list()', '[, ,]', '[$a, []]', '["k" => []]', '[$a, list()]', '[, $a]', '[$a, , $b]',
    '[1]', '[$a + 1]', '[$a?->b]', '[$a?->b->c]', '[A::B]', '[A::$b]', '[$a->b, $a[1]]',
];
foreach ($targets as $target) {
    echo str_pad($target, 32), ' = ', compile("$target = [];"), "\n";
    echo str_pad('', 32), ' foreach ', compile("foreach ([] as \$key => $target) {}"), "\n";
}

echo "--- lines\n";
foreach ([
    "[\n\$a,\n\$b,\nlist()] = 1;",
    "\$z =\n[\n\$a,\n1] =\n1;",
    "foreach ([] as\n[\$a,\n\$b[1],\n1]) {}",
    "foreach ([] as\n['a' => \$a,\n'b' =>\nlist()]) {}",
    "foreach ([] as\n[&\$a,\n\$b,\n1]) {}",
] as $code) {
    echo compile($code), "\n";
}

echo "--- other places\n";
foreach ([
    '$z = [1, , 2];', '$z = [,];', '$z = array(1, , 2);', "\$z = [\n1,\n,\n];", '[$a, , $b][0];', 'const X = [1, , 2];', 'class A { public $x = [, 1]; }', 'function f($a = [,]) {}',
    '$z = [1, list($a)];', "\$z = [\n1,\nlist(\$a)\n];", 'class A { const Y = [1, list($a)]; }', '$z = list($a);', 'strlen(list($a));', 'list($a) .= 1;', '[$a] += [1];', '[$a] =& $b;', 'array($a) = 1;', '1 = 2;',
    'foreach ([] as [$a] => $b) {}', 'foreach ([] as list($a) => $b) {}', 'foreach ([] as array($a)) {}', '[&$a] = [1];', '[[&$a]] = 1 + 1;', '[&$a] = $b;', 'foreach ([] as [&$a]) {}',
] as $code) {
    echo str_replace("\n", ' ', $code), '  ', compile($code), "\n";
}
?>
--EXPECT--
[$a, [$b]]                       = compiled
                                 foreach compiled
list($a, list($b))               = compiled
                                 foreach compiled
[$a, list($b)]                   = Cannot mix [] and list() @2
                                 foreach Cannot mix [] and list() @2
list($a, [$b])                   = Cannot mix [] and list() @2
                                 foreach Cannot mix [] and list() @2
["a" => $a, "b" => list($b)]     = Cannot mix [] and list() @2
                                 foreach Cannot mix [] and list() @2
[$a, array($b)]                  = Cannot assign to array(), use [] instead @2
                                 foreach Cannot assign to array(), use [] instead @2
[($a), ([$b])]                   = compiled
                                 foreach compiled
[$a, (Array($b))]                = Cannot assign to array(), use [] instead @2
                                 foreach Cannot assign to array(), use [] instead @2
[]                               = Cannot use empty list @2
                                 foreach Cannot use empty list @2
list()                           = Cannot use empty list @2
                                 foreach Cannot use empty list @2
[, ,]                            = Cannot use empty list @2
                                 foreach Cannot use empty list @2
[$a, []]                         = Cannot use empty list @2
                                 foreach Cannot use empty list @2
["k" => []]                      = Cannot use empty list @2
                                 foreach Cannot use empty list @2
[$a, list()]                     = Cannot mix [] and list() @2
                                 foreach Cannot mix [] and list() @2
[, $a]                           = compiled
                                 foreach compiled
[$a, , $b]                       = compiled
                                 foreach compiled
[1]                              = Assignments can only happen to writable values @2
                                 foreach Assignments can only happen to writable values @2
[$a + 1]                         = Assignments can only happen to writable values @2
                                 foreach Assignments can only happen to writable values @2
[$a?->b]                         = Assignments can only happen to writable values @2
                                 foreach Assignments can only happen to writable values @2
[$a?->b->c]                      = Assignments can only happen to writable values @2
                                 foreach Assignments can only happen to writable values @2
[A::B]                           = Assignments can only happen to writable values @2
                                 foreach Assignments can only happen to writable values @2
[A::$b]                          = compiled
                                 foreach compiled
[$a->b, $a[1]]                   = compiled
                                 foreach compiled
--- lines
Cannot mix [] and list() @4
Assignments can only happen to writable values @4
Assignments can only happen to writable values @3
Cannot mix [] and list() @4
Assignments can only happen to writable values @4
--- other places
$z = [1, , 2];  Cannot use empty array elements in arrays @2
$z = [,];  Cannot use empty array elements in arrays @2
$z = array(1, , 2);  Cannot use empty array elements in arrays @2
$z = [ 1, , ];  Cannot use empty array elements in arrays @3
[$a, , $b][0];  Cannot use empty array elements in arrays @2
const X = [1, , 2];  Cannot use empty array elements in arrays @2
class A { public $x = [, 1]; }  Cannot use empty array elements in arrays @2
function f($a = [,]) {}  Cannot use empty array elements in arrays @2
$z = [1, list($a)];  Cannot use list() as standalone expression @2
$z = [ 1, list($a) ];  Cannot use list() as standalone expression @3
class A { const Y = [1, list($a)]; }  Cannot use list() as standalone expression @2
$z = list($a);  syntax error, unexpected token ";", expecting "=" @2
strlen(list($a));  syntax error, unexpected token ")", expecting "=" @2
list($a) .= 1;  syntax error, unexpected token ".=", expecting "=" @2
[$a] += [1];  syntax error, unexpected token "+=" @2
[$a] =& $b;  syntax error, unexpected token "&" @2
array($a) = 1;  syntax error, unexpected token "=" @2
1 = 2;  syntax error, unexpected token "=" @2
foreach ([] as [$a] => $b) {}  Cannot use list as key element @2
foreach ([] as list($a) => $b) {}  Cannot use list as key element @2
foreach ([] as array($a)) {}  syntax error, unexpected token ")", expecting "->" or "?->" or "[" @2
[&$a] = [1];  Cannot assign reference to non referenceable value @2
[[&$a]] = 1 + 1;  Cannot assign reference to non referenceable value @2
[&$a] = $b;  compiled
foreach ([] as [&$a]) {}  compiled
