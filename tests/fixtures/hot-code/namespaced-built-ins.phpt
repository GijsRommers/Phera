--TEST--
Built-ins in hot loops of a namespace: late shadowing, destructors and type errors
--FILE--
<?php
namespace App;
function words(array $words, int $rounds): string {
    $n = 0; $text = '';
    for ($i = 0; $i < $rounds; $i++) {
        $word = $words[$i % count($words)];
        if (str_starts_with($word, 'ro')) { $n++; }
        if (is_string($word) && !is_null($word)) { $n += 10; }
        if (in_array($word, ['route', 'x', '10'], true)) { $n += 100; }
        $n += strlen($word) + strpos($word . 'z', 'z') + strlen(substr($word, 1)) + strlen(strtoupper(trim($word)));
        $text = implode('/', explode('o', $word));
    }
    return "$n $text";
}
echo words(['route', 'Rolf', '10', 'q'], 9000), "\n";
function late(int $rounds): int {
    $n = 0;
    for ($i = 0; $i < $rounds; $i++) {
        if ($i === $rounds - 5) { eval('namespace App; function strlen($x) { return 1000; } function ord($x) { return 5000; }'); }
        $n += strlen('abc');
        if ($i >= $rounds - 3) { $n += ord('a'); }
    }
    return $n;
}
echo late(9000), "\n";
function after(int $rounds): int { $n = 0; for ($i = 0; $i < $rounds; $i++) { $n += strlen('abc'); } return $n; }
echo after(9000), "\n";
class Gone { public function __construct(public $n) {} public function __destruct() { echo "gone $this->n\n"; } }
function drops(int $rounds): int {
    $n = 0;
    for ($i = 0; $i < $rounds; $i++) { $n += count(array_values([$i, $i % 4000 === 5 ? new Gone($i) : 1])); if ($i % 4000 === 5) { echo "after $i\n"; } }
    return $n;
}
echo drops(9000), "\n";
function wrong(int $rounds): void {
    $x = 'a';
    for ($i = 0; $i < $rounds; $i++) { if ($i === $rounds - 1) { $x = []; } $n = strpos($x, 'a'); }
}
try { wrong(9000); } catch (\TypeError $e) { echo $e->getMessage(), ' ', $e->getLine(), "\n", count($e->getTrace()), "\n"; }
--EXPECT--
641250 q
42000
9000000
gone 5
after 5
gone 4005
after 4005
gone 8005
after 8005
18000
strpos(): Argument #1 ($haystack) must be of type string, array given 37
2
