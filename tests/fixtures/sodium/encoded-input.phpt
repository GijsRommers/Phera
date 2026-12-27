--TEST--
Sodium decoding accepts explicit filters and rejects malformed input
--FILE--
<?php
foreach ([1, 3, 5, 7] as $variant) {
    foreach (['', "\xff", "\xff\x00", "\xff\x00\xfe", "\xff\x00\xfe\xfb"] as $raw) {
        $text = sodium_bin2base64($raw, $variant);
        echo (int)(sodium_base642bin($text, $variant) === $raw);
        echo (int)(sodium_base642bin(" ".$text."\n", $variant, " \n") === $raw);
    }
    echo "\n";
}
echo bin2hex(sodium_hex2bin("aA00Ff")), "\n";
echo bin2hex(sodium_hex2bin("aA:00:Ff", ":")), "\n";
echo bin2hex(sodium_hex2bin("aA\000Ff", "")), "\n";
foreach (["a", "0:0", "!0", "00\0ff"] as $text) {
    try {
        echo bin2hex(sodium_hex2bin($text)), "\n";
    } catch (SodiumException $e) {
        echo $e->getMessage(), "\n";
    }
}
foreach (['A', 'aA=', 'aA===', 'aB==', 'aA==0', "aA==\0"] as $text) {
    try {
        echo bin2hex(sodium_base642bin($text, 1)), "\n";
    } catch (SodiumException $e) {
        echo $e->getMessage(), "\n";
    }
}
--EXPECT--
1111111111
1111111111
1111111111
1111111111
aa00ff
aa00ff
aaff
sodium_hex2bin(): Argument #1 ($string) must be a valid hexadecimal string
sodium_hex2bin(): Argument #1 ($string) must be a valid hexadecimal string
sodium_hex2bin(): Argument #1 ($string) must be a valid hexadecimal string
sodium_hex2bin(): Argument #1 ($string) must be a valid hexadecimal string
sodium_base642bin(): Argument #1 ($string) must be a valid base64 string
sodium_base642bin(): Argument #1 ($string) must be a valid base64 string
sodium_base642bin(): Argument #1 ($string) must be a valid base64 string
sodium_base642bin(): Argument #1 ($string) must be a valid base64 string
sodium_base642bin(): Argument #1 ($string) must be a valid base64 string
sodium_base642bin(): Argument #1 ($string) must be a valid base64 string
