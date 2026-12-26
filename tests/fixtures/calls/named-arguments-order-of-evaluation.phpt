--TEST--
Named arguments are evaluated as written, whatever parameter they are for
--FILE--
<?php
ob_start(fn($text) => str_replace([__FILE__, __DIR__ . '/'], ['FILE', ''], $text));
function show(callable $f) { try { $r = $f(); echo json_encode($r, JSON_PARTIAL_OUTPUT_ON_ERROR), "\n"; } catch (\Throwable $e) { echo get_class($e), ': ', $e->getMessage(), ' @', $e->getLine(), "\n"; foreach ($e->getTrace() as $t) { echo '  ', $t['function'], '(', json_encode($t['args'] ?? null, JSON_PARTIAL_OUTPUT_ON_ERROR), ")\n"; } } }
function s($x){echo "[$x]"; return $x;} show(fn()=>str_replace(subject:s('banana'),search:s('a'),replace:s('o')));
show(fn()=>str_replace(replace:s('x'),subject:s('banana'),search:s('n')));
show(fn()=>in_array(strict:(bool)s(1),haystack:[s(2)],needle:s(2)));
show(fn()=>implode(array:[s(1),s(2)],separator:s('-')));
show(fn()=>str_pad(pad_type:s(0),string:s('q'),length:s(4)));
show(fn()=>substr(offset:s(1),string:s('hello'),length:s(2)));
--EXPECT--
[banana][a][o]"bonono"
[x][banana][n]"baxaxa"
[1][2][2]true
[1][2][-]"1-2"
[0][q][4]"   q"
[1][hello][2]"el"
