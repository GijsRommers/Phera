--TEST--
Built-in functions in loops that run long: warnings, errors, references, destructors, output
--FILE--
<?php
// Each loop runs long enough to be taken over while it runs.
namespace {
set_error_handler(function (int $level, string $message, string $file, int $line) {
    static $seen = 0;
    if (++$seen > 6) { return true; }
    $trace = debug_backtrace();
    $call = $trace[1];
    echo "[$level] $message on line $line in ", $call['function'], '(', json_encode($call['args'] ?? null), ') from ', $trace[2]['function'] ?? '-', "\n";
    return true;
});

function warns(int $rounds): string {
    $last = '';
    for ($i = 0; $i < $rounds; ++$i) {
        $last = 'x' . $i;
        $bits = $i % 100 === 99 ? hexdec("f$last") : strlen($last);
    }
    return $last . $bits;
}
echo warns(300), "\n";

function throws(int $rounds): int {
    $sum = 0;
    for ($i = $rounds; ; --$i) {
        $sum += strlen(str_repeat('ab', $i));
    }
    return $sum;
}
try {
    throws(200);
} catch (ValueError $error) {
    $frame = $error->getTrace()[0];
    echo $error->getMessage(), ' at ', $error->getLine(), ' ', $frame['function'], json_encode($frame['args'] ?? null), ' ', count($error->getTrace()), "\n";
}

function mixed(array $values): array {
   
    $string = $upper = $long = $listed = $has = $other = 0;
    $count = count($values);
    for ($round = 0; $round < 50; ++$round) {
        for ($i = 0; $i < $count; ++$i) {
            $value = $values[$i];
            if (is_string($value)) { ++$string; }
            elseif (is_array($value)) { $has += array_key_exists('a', $value) ? count($value) : 0; continue; }
            else { ++$other; }
            if (in_array($value, ['Ab', 'cd', 7], true)) { ++$listed; }
            $text = trim((is_null($value) ? 'null' : 'v') . ' ');
            if (is_string($value) && strtoupper($value) === $value) { ++$upper; }
            $long += strlen(str_pad($text, 6, '-', STR_PAD_LEFT)) + max($i, 3, $round) + abs($i - 2);
        }
    }
    return [$string, $upper, $long, $listed, $has, $other];
}
echo json_encode(mixed(['Ab', 'CD', null, 7, 1.5, ['a' => 1, 'b' => 2], ['b' => 3], true, '12'])), "\n";

function referenced(int $rounds): array {
    $text = 'abc';
    $alias = &$text;
    $size = 0;
    $total = &$size;
    for ($i = 0; $i < $rounds; ++$i) {
        $total = strlen(ucfirst($text)) + $total % 1000;
        if ($i % 50 === 0) { $alias .= 'd'; }
    }
    return [$text, $size];
}
echo json_encode(referenced(200)), "\n";

function missing(int $rounds): int {
    $found = 0;
    for ($i = 0; $i < $rounds; ++$i) {
        if ($i === 150) { unset($word); } else { $word = 'w' . $i; }
        $found += strlen(trim((string) $i, '0')) + (is_null(@$word) ? 1 : 0);
        if ($i === 150) { $found += strcmp($word ?? 'a', 'b'); $found += strrev($word) === '' ? 1 : 0; }
    }
    return $found;
}
echo missing(200), "\n";

final class Loud {
    public function __construct(private int $number) {}
    public function __toString(): string { return "loud{$this->number}"; }
    public function __destruct() { if ($this->number % 60 === 0) { echo "gone{$this->number} "; } }
}
function objects(int $rounds): int {
    $length = 0;
    for ($i = 1; $i <= $rounds; ++$i) {
        $length += strlen(strtoupper(new Loud($i)));
        $kept = [new Loud(-$i)];
        $length += count($kept) + (is_object($kept[0]) ? 1 : 0) + count(array_values($kept));
    }
    return $length;
}
echo objects(130), "\n";

function output(int $rounds): void {
    ob_start();
    for ($i = 0; $i < $rounds; ++$i) {
        echo $i % 10;
        if ($i === 120) { $n = array_sum([1, 'x']); echo "<$n>"; }
        if (abs($i) === 125) { echo '|'; }
    }
    echo md5(ob_get_clean()), "\n";
}
output(200);
}

namespace App {
    function counted(int $rounds): array {
        $own = 0;
        $length = 0;
        for ($i = 0; $i < $rounds; ++$i) {
            $length += strlen('abc') + count([1, 2]);
            if ($i === 180) { eval('namespace App; function abs($n) { return 1000; }'); }
            if ($i >= 180) { $own += abs(-1); }
            $own += ctype_digit((string) $i) ? 1 : 0;
        }
        return [$own, $length];
    }
    echo json_encode(counted(200)), "\n";
}
--EXPECT--
[8192] Invalid characters passed for attempted conversion, these have been ignored on line 17 in hexdec(["fx99"]) from warns
[8192] Invalid characters passed for attempted conversion, these have been ignored on line 17 in hexdec(["fx199"]) from warns
[8192] Invalid characters passed for attempted conversion, these have been ignored on line 17 in hexdec(["fx299"]) from warns
x29962105
str_repeat(): Argument #2 ($times) must be greater than or equal to 0 at 26 str_repeat["ab",-1] 2
[150,100,11623,100,100,200]
["abcdddd",96]
[2] Undefined variable $word on line 74 in missing([200]) from -
[2] Undefined variable $word on line 75 in missing([200]) from -
[8192] strrev(): Passing null to parameter #1 ($string) of type string is deprecated on line 75 in strrev([null]) from missing
470
gone60 gone-60 gone120 gone-120 1192
3ecfe463867f73d99582ec7adbc81704
[20200,1000]
