--TEST--
str_replace, explode and array_map with a built-in's name, on short and long texts
--FILE--
<?php
// Each part runs often enough to reach the quick ways of the interpreter.
function replaced(string $text, string $search, string $with): string {
    $result = '';
    for ($i = 0; $i < 60; $i++) {
        $result = str_replace($search, $with, $text);
    }
    return $result;
}
function pieces(string $separator, string $text, int $limit = PHP_INT_MAX): array {
    $result = [];
    for ($i = 0; $i < 60; $i++) {
        $result = explode($separator, $text, $limit);
    }
    return $result;
}
foreach ([0, 1, 3, 22, 23, 24, 47, 255, 256, 257, 300, 1000] as $length) {
    $text = substr(str_repeat("ab,aab;\0", 200), 0, $length);
    $line = [$length];
    foreach (['a', 'aa', 'ab,', "\0", 'none', '', $text] as $search) {
        foreach (['', 'X', 'aab', "\0--"] as $with) {
            $line[] = md5(replaced($text, $search, $with));
        }
        if ($search !== '') {
            foreach ([PHP_INT_MAX, 3, 1, 0, -2] as $limit) {
                $parts = pieces($search, $text, $limit);
                $line[] = count($parts) . md5(serialize($parts));
            }
        }
    }
    echo $length, ' ', md5(serialize($line)), "\n";
}
var_dump(str_replace('ping', 'status', 'get/ping'), str_replace('get/ping', '', 'get/ping'));
try {
    explode('', str_repeat('a', 300));
} catch (ValueError $error) {
    echo $error->getMessage(), "\n";
}

// The result does not share anything with the text that a write could reach.
$text = str_repeat('ab', 200);
$copy = str_replace('none', 'x', $text);
$copy[0] = 'Z';
echo substr($text, 0, 2), substr($copy, 0, 2), "\n";

// array_map() with the name of a built-in.
function mapped(string|array $callback, array $values): array {
    $result = [];
    for ($i = 0; $i < 60; $i++) {
        $result = array_map($callback, $values);
    }
    return $result;
}
echo json_encode([
    mapped('strtoupper', ['get', 'Api', '']),
    mapped('STRTOUPPER', ['k' => 'get']),
    mapped('\strrev', ['abc', 5 => 'de']),
    mapped('strlen', ['abc', '']),
    mapped('abs', [-1, 2, -2.5]),
    mapped('trim', [' a ', 12]),
    mapped('is_string', ['a', 1]),
]), "\n";
try {
    mapped('no_such_function', ['a']);
} catch (TypeError $error) {
    echo $error->getMessage(), "\n";
}
--EXPECT--
0 b5e1898b5dcb6b719ea053f02ed5e89e
1 3308e5999acae12c048f12dd1b2cd355
3 664d0c579d2276a9e320bcb349bb2839
22 e97f68c2637fbe3ebdaf952421aa9f56
23 97202c2041c9434bde9019d714026517
24 c426d021bc443a169b71a74938809957
47 d3d5667b5b47c222bfb9c3c1ee9a80bf
255 9e48c92c23d00831f9c70f0062b403c5
256 a207215a46ce8affbc4b82e6d62d35ae
257 f9667b1dd32bf38f550342108b8c68b9
300 3001a791854fc5f6ace4208b68556391
1000 5c3d42b931820d77af9bc97f0578d47b
string(10) "get/status"
string(0) ""
explode(): Argument #1 ($separator) must not be empty
abZb
[["GET","API",""],{"k":"GET"},{"0":"cba","5":"ed"},[3,0],[1,2,2.5],["a","12"],[true,false]]
array_map(): Argument #1 ($callback) must be a valid callback or null, function "no_such_function" not found or invalid function name
