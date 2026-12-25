<?php
// Built-ins that call back, called from compiled code: the callbacks follow
// each other in their compiled body, and whatever stops that leaves the
// compiled caller as it was.

function counted(array $list): array
{
    // A frame with a static variable returns by way of the VM.
    $add = function ($x) { static $sum = 0; $sum += $x; return $sum; };
    $first = array_map($add, $list);
    echo "between ";
    $second = array_map($add, $list);
    return [$first, $second, $list];
}

function total(int $x): int
{
    static $sum = 0;
    $sum += $x;
    return $sum;
}

function named(array $list): array
{
    $kept = "kept";
    $sums = array_map('total', $list);
    return [$sums, array_filter($list, 'total'), $kept];
}

function checked(int $x): int
{
    return $x === 3 ? throw new RuntimeException("three") : $x;
}

function trace(Throwable $error): string
{
    $calls = array_map(fn ($call) => $call['function'], $error->getTrace());
    return $error->getMessage() . " in " . implode(" < ", array_slice($calls, 0, 3));
}

function thrown(array $list): array
{
    $answers = [];
    foreach ([1, 3] as $factor) {
        try {
            $answers[] = array_map(function ($x) use ($factor) {
                $y = checked($x * $factor);
                return $y + 1;
            }, $list);
        } catch (RuntimeException $error) {
            $answers[] = trace($error);
        }
    }
    return $answers;
}

function nested(array $rows): array
{
    return array_map(function ($row) {
        $twice = array_map(function ($x) { $y = $x * 2; return $y; }, $row);
        $sum = array_sum($twice);
        return $sum;
    }, $rows);
}

function mixed(array $list): array
{
    return array_map(function (int|string $x) { $y = $x . "!"; return $y; }, $list);
}

function captured(array $list): array
{
    $calls = 0;
    $base = [0];
    $made = array_map(function ($x) use ($base, &$calls) {
        $base[] = $x;
        $calls++;
        return $base;
    }, $list);
    return [$made, $calls, $base];
}

function reduced(array $list): string
{
    return array_reduce($list, function ($text, $x) { $next = $text . $x; return $next; }, "=");
}

function sorted(array $rows): array
{
    usort($rows, function ($a, $b) {
        $order = $a['k'] <=> $b['k'];
        return $order ?: strcmp($a['n'], $b['n']);
    });
    return array_column($rows, 'n');
}

final class Loud
{
    public function __construct(public int $id) {}
    public function __destruct() { echo "~{$this->id} "; }
}

function destroyed(array $list): array
{
    return array_map(function ($x) {
        $loud = $x > 1 ? new Loud($x) : null;
        return $loud?->id;
    }, $list);
}

final class Scale
{
    private int $factor = 3;
    public function all(array $list): array
    {
        return array_map(function ($x) { $this->factor++; $y = $x * $this->factor; return $y; }, $list);
    }
    public function pairs(array $list): array
    {
        return array_map(static function ($x, $y) { $z = [static::class, $x + $y]; return $z; }, $list, $list);
    }
}

for ($round = 0; $round < 3; $round++) {
    echo json_encode(counted([3, 1, 2])), "\n";
    echo json_encode(named([3, 1, 2])), "\n";
    echo json_encode(thrown([1, 2, 1])), "\n";
    echo json_encode(nested([[1, 2], [3], []])), "\n";
    echo json_encode(mixed([1, "a", 2.0, true])), "\n";
    echo json_encode(captured([1, 2])), "\n";
    echo reduced([1, "b", 2.5]), "\n";
    echo json_encode(sorted([['k' => 2, 'n' => 'a'], ['k' => 1, 'n' => 'c'], ['k' => 1, 'n' => 'b']])), "\n";
    echo json_encode(destroyed([1, 2, 3])), "\n";
    $scale = new Scale();
    echo json_encode([$scale->all([1, 2]), $scale->pairs([1, 2])]), "\n";
}
