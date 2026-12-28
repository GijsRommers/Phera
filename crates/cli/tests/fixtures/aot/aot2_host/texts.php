<?php
setlocale(LC_CTYPE, 'C');

// Text that fits in a word, single bytes of a text, and arrays with keys.

set_error_handler(static function (int $level, string $message, string $file, int $line): bool {
    echo "[$level] $message on line $line\n";

    return true;
});

function bytes(string $text): array
{
    $length = strlen($text);
    $counts = ['digit' => 0, 'alpha' => 0, 'space' => 0, 'upper' => 0, 'lower' => 0, 'punct' => 0, 'alnum' => 0, 'xdigit' => 0];
    $sum = 0;
    $marks = '';
    for ($i = 0; $i < $length; $i++) {
        $char = $text[$i];
        $sum += ord($char);
        if (ctype_digit($char)) {
            $counts['digit']++;
        }
        if (ctype_alpha($char)) {
            $counts['alpha']++;
        }
        if (ctype_space($char)) {
            $counts['space']++;
        }
        if (ctype_upper($char)) {
            $counts['upper']++;
        }
        if (ctype_lower($char)) {
            $counts['lower']++;
        }
        if (ctype_punct($char)) {
            $counts['punct']++;
        }
        if (ctype_alnum($char)) {
            $counts['alnum']++;
        }
        if (ctype_xdigit($char)) {
            $counts['xdigit']++;
        }
        if ($char === 'a' || $char == '0' || $char === "\0" || $char === 'ab') {
            $marks .= $char;
        } elseif ($char !== 'b' && $char != '1') {
            $marks .= '.';
        }
    }

    return [$sum, $counts, bin2hex($marks), bin2hex($char ?? '')];
}

$all = '';
for ($i = 0; $i < 256; $i++) {
    $all .= chr($i);
}
echo json_encode(bytes($all)), "\n", json_encode(bytes('ab01 AZ')), "\n", json_encode(bytes('')), "\n";

function at(string $text, int $index): mixed
{
    return $text[$index];
}

function maybe(string $text, int $index): array
{
    return [$text[$index] ?? 'none', isset($text[$index]), empty($text[$index])];
}

foreach ([0, 2, 3, -1, -3, -4, 40, PHP_INT_MIN] as $index) {
    var_dump(at('a0c', $index));
    echo json_encode(maybe('a0c', $index)), "\n";
}

function grown(int $rounds): array
{
    $text = '';
    $lengths = [];
    for ($i = 0; $i < $rounds; $i++) {
        $before = $text;
        $text .= 'x' . $i;
        $lengths[] = strlen($text) . $before;
        if ($text === 'x0x1' || $text === 'x0x1x2' || $before === '') {
            $lengths[] = 'match';
        }
    }

    return $lengths;
}
echo implode(',', grown(6)), "\n";

function joined(string $a, string $b): array
{
    return [$a . $b, $a . $b === 'abcde', $a . $b === 'abcdef', $a . '' === $a, "$a-$b", $a . $b == '12', strlen($a . $b)];
}
foreach ([['ab', 'cde'], ['ab', 'cdef'], ['', ''], ['1', '2'], ['1', '2.0'], ["a\0", "\0b"], ['é', 'à']] as [$a, $b]) {
    var_dump(joined($a, $b));
}

function matches(string $text): string
{
    switch ($text) {
        case 'get':
            return 'read';
        case 'post':
            return 'write';
        case '10':
            return 'ten';
        case 'delete-all':
            return 'long';
        default:
            return match ($text) {
                '' => 'empty',
                'a', 'b' => 'letter',
                default => 'other',
            };
    }
}
foreach (['get', 'post', '10', '1e1', '10.0', 'delete-all', '', 'a', 'b', 'c', 'GET'] as $text) {
    echo matches($text), matches(substr($text . 'zz', 0, strlen($text))), ' ';
}
echo "\n";

// Arrays with keys: the same key twice, numeric text, and shared copies.
function maps(int $a, string $b, mixed $c): array
{
    $key = $b . 'k';

    return [
        ['id' => $a, 'name' => $b, 'more' => $c],
        ['id' => $a, 'id' => $b, 'x' => 1, 'id' => $c],
        ['1' => $a, 1 => $b, '01' => $c, 5 => 'five', 'next', -3 => 'minus', 'after'],
        [$b => $a, $key => $b, $a => $c],
        ['a' => ['b' => ['c' => $c]], 'list' => [$a, $b, $c]],
        [null => 1, 'e' => []],
    ];
}
echo json_encode(maps(1, 'text', null)), "\n", json_encode(maps(-7, '12', [1, 'k' => 2])), "\n";

function shared(array $row): array
{
    $copy = $row;
    $copy['id'] = 'changed';
    $copy['new'] = $row;
    $row['id'] .= '!';
    unset($copy['name']);

    return [$copy, $row, count($copy), count($row)];
}
$row = ['id' => 'one', 'name' => 'two'];
echo json_encode(shared($row)), json_encode($row), "\n";

function referenced(): array
{
    $value = 1;
    $map = ['ref' => &$value, 'plain' => $value];
    $copy = $map;
    $copy['ref'] = 2;
    $copy['plain'] = 3;
    $value++;

    return [$map, $copy, $value];
}
echo json_encode(referenced()), "\n";

function stored(array $rows): array
{
    $out = [];
    foreach ($rows as $key => $row) {
        $out[$key]['n'] = $row;
        $out[$key]['s'] = $key . 'z';
        $out['total'] = ($out['total'] ?? 0) + $row;
        $out['total2'] ??= $row;
    }

    return $out;
}
echo json_encode(stored(['a' => 1, 'b' => 2, '7' => 3])), "\n";

function odd(mixed $text, mixed $key): mixed
{
    return $text[$key];
}
foreach ([['abc', '1'], ['abc', 'x'], [5, 0], [null, 'a'], [[1, 2], '1'], [['' => 'e'], null]] as [$text, $key]) {
    try {
        var_dump(odd($text, $key));
    } catch (Throwable $e) {
        echo $e::class, ': ', $e->getMessage(), "\n";
    }
}

final class Told
{
    public function __construct(public string $name) {}

    public function __destruct()
    {
        echo "gone {$this->name}\n";
    }

    public function __toString(): string
    {
        echo "text of {$this->name}\n";

        return $this->name;
    }
}

function replaced(array $items): int
{
    $items['a'] = new Told('one');
    $items['a'] = new Told('two');
    echo "between\n";
    $items['a'] = ['a' => new Told('three')];
    $text = 'x' . $items['a']['a'];
    echo $text === 'xthree' ? 'same' : 'other', "\n";
    unset($items['a']);

    return count($items);
}
echo replaced(['z' => 1]), "\n";
