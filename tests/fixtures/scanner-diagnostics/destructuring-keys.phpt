--TEST--
Destructuring targets do not mix entries with and without keys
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
    '[$a, "k" => $b]', '["k" => $a, $b]', 'list($a, "k" => $b)', '[$a, ["k" => $b, $c]]', '[[$a], "k" => [$b]]', '["k" => &$a, $b]',
    '[, "k" => $a]', '["k" => $a, ]', '["k" => $a, , ]', '["k" => $a, , "l" => $b]', '[$a, , "k" => $b]', '["k" => 1, $a]',
    '[...$a]', '[$a, ...$b]', '["k" => $a, ...$b]', '[...[$a]]',
];
foreach ($targets as $target) {
    echo str_pad($target, 32), ' = ', compile("$target = [];"), "\n";
    echo str_pad('', 32), ' foreach ', compile("foreach ([] as \$key => $target) {}"), "\n";
}

echo "--- lines\n";
foreach ([
    "[\n'a' => \$a,\n'b' => \$b,\n\$c,\n] = 1;",
    "foreach ([] as [\n\$a,\n\$b,\n'k' => \$c,\n]) {}",
] as $code) {
    echo compile($code), "\n";
}
?>
--EXPECT--
[$a, "k" => $b]                  = Cannot mix keyed and unkeyed array entries in assignments @2
                                 foreach Cannot mix keyed and unkeyed array entries in assignments @2
["k" => $a, $b]                  = Cannot mix keyed and unkeyed array entries in assignments @2
                                 foreach Cannot mix keyed and unkeyed array entries in assignments @2
list($a, "k" => $b)              = Cannot mix keyed and unkeyed array entries in assignments @2
                                 foreach Cannot mix keyed and unkeyed array entries in assignments @2
[$a, ["k" => $b, $c]]            = Cannot mix keyed and unkeyed array entries in assignments @2
                                 foreach Cannot mix keyed and unkeyed array entries in assignments @2
[[$a], "k" => [$b]]              = Cannot mix keyed and unkeyed array entries in assignments @2
                                 foreach Cannot mix keyed and unkeyed array entries in assignments @2
["k" => &$a, $b]                 = Cannot assign reference to non referenceable value @2
                                 foreach Cannot mix keyed and unkeyed array entries in assignments @2
[, "k" => $a]                    = Cannot use empty array entries in keyed array assignment @2
                                 foreach Cannot use empty array entries in keyed array assignment @2
["k" => $a, ]                    = compiled
                                 foreach compiled
["k" => $a, , ]                  = Cannot use empty array entries in keyed array assignment @2
                                 foreach Cannot use empty array entries in keyed array assignment @2
["k" => $a, , "l" => $b]         = Cannot use empty array entries in keyed array assignment @2
                                 foreach Cannot use empty array entries in keyed array assignment @2
[$a, , "k" => $b]                = Cannot mix keyed and unkeyed array entries in assignments @2
                                 foreach Cannot mix keyed and unkeyed array entries in assignments @2
["k" => 1, $a]                   = Assignments can only happen to writable values @2
                                 foreach Assignments can only happen to writable values @2
[...$a]                          = Spread operator is not supported in assignments @2
                                 foreach Spread operator is not supported in assignments @2
[$a, ...$b]                      = Spread operator is not supported in assignments @2
                                 foreach Spread operator is not supported in assignments @2
["k" => $a, ...$b]               = Spread operator is not supported in assignments @2
                                 foreach Spread operator is not supported in assignments @2
[...[$a]]                        = Spread operator is not supported in assignments @2
                                 foreach Spread operator is not supported in assignments @2
--- lines
Cannot mix keyed and unkeyed array entries in assignments @4
Cannot mix keyed and unkeyed array entries in assignments @4
