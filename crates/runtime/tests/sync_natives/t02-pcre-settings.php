<?php
// A literal pattern compiled under one `pcre.backtrack_limit` is not used
// under another: the cached pattern belongs to its settings.
function run() { return [preg_match('/(?:\D+|<\d+>)*[!?]/', 'foobar foo', $m), preg_last_error_msg()]; }
function rep() { return [preg_replace('/(?:\D+|<\d+>)*[!?]/', 'z', 'foobar foo', -1, $c), $c, preg_last_error_msg()]; }
ini_set('pcre.jit', '0');
echo json_encode([run(), rep()]), "\n";
ini_set('pcre.backtrack_limit', '50');
echo json_encode([run(), rep()]), "\n";
ini_set('pcre.backtrack_limit', '1000000');
echo json_encode([run(), rep()]), "\n";
ini_set('pcre.jit', '1');
ini_set('pcre.backtrack_limit', '50');
echo json_encode([run(), rep()]), "\n";
