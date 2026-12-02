<?php
// Strings of every length around the 38-byte inline buffer, grown with `.=`
// and changed in place, shared and copied on write; one-byte and empty
// strings from the functions that return the static ones; array keys made
// of all of them. Every line must be what PHP 8.5 prints.

function show(string $label, string $s): void {
    echo $label, ' ', strlen($s), ' ', bin2hex($s), ' ', mb_strlen($s), ' ',
        bin2hex(mb_substr($s, 1, 2)), ' ', mb_check_encoding($s) ? 'utf8' : 'bad', "\n";
}

foreach ([0, 1, 16, 24, 31, 32, 33, 37, 38, 39, 64, 1024] as $length) {
    $s = str_repeat('a', $length);
    $copy = $s;
    $s .= 'b';
    show("grow$length", $s);
    show("kept$length", $copy);
    if ($length > 0) {
        $t = $copy;
        $t[0] = 'x';
        show("set$length", $t);
        show("orig$length", $copy);
        $u = $copy;
        $u[0] = "\xFF";
        show("bad$length", $u);
        $u[0] = 'a';
        show("good$length", $u);
    }
}

// ASCII text grown with ASCII, then UTF-8, then an invalid byte.
$text = 'abc';
echo mb_strlen($text), ' ', mb_substr($text, 1, 1), "\n";
$text .= 'def';
echo mb_strlen($text), ' ', mb_substr($text, -2), "\n";
$text .= 'é';
echo mb_strlen($text), ' ', mb_substr($text, -2), ' ', mb_strtoupper($text), "\n";
$text .= "\xFF";
echo mb_strlen($text), ' ', bin2hex(mb_substr($text, -2)), "\n";
$text[strlen($text) - 1] = 'z';
echo mb_strlen($text), ' ', mb_substr($text, -2), "\n";

// One-byte and empty results as array keys and in comparisons.
$keys = [];
foreach (str_split('a1b20') as $char) {
    $keys[$char] = ($keys[$char] ?? 0) + 1;
}
foreach (['a', '1', chr(97), mb_substr('xa', 1, 1), substr('1x', 0, 1), mb_substr('', 0), 'b'] as $key) {
    $keys[$key] = ($keys[$key] ?? 0) + 1;
}
var_dump($keys);
var_dump(chr(97) === 'a', mb_substr('abc', 1, 1) === 'b', '' === mb_substr('abc', 9), substr('abc', 3) === '');

// Concatenation of short and long pieces.
$date = '2026-12-01' . 'T' . '23:59:59' . '.000000Z';
echo $date, ' ', strlen($date), "\n";
$parts = '';
for ($i = 0; $i < 50; $i++) {
    $parts = $parts . chr(65 + $i % 26);
}
echo $parts, "\n";
echo 'id' . 42, ' ', 42 . 'id', ' ', '' . 7, ' ', 7 . '', "\n";

// mb_* fast paths.
foreach (['Hello World', 'Ünïcödé', "bin\xFFary"] as $s) {
    var_dump(mb_strtolower($s), mb_strtoupper($s), mb_str_split($s, 4), mb_strpos($s, 'o'),
        mb_stripos($s, 'W'), mb_strrpos($s, 'l', -2), mb_strstr($s, 'o', true));
}
