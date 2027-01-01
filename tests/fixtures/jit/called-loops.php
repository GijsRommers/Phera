<?php
// Loops with calls in functions that other functions call. Native code goes on
// with such a loop after a while, with every caller still waiting.

final class Step
{
    public int $taken = 0;
    public function __construct(public int $size = 1) {}
    public function of(int $value): int { $this->taken++; return $value + $this->size; }
    public function until(int $value, int $limit): int
    {
        if ($value >= $limit) {
            throw new RuntimeException("limit at $value");
        }
        return $value + $this->size;
    }
}

final class Loud
{
    public function __construct(private string $name) {}
    public function __destruct() { echo "-", $this->name; }
    public function add(int $a, int $b): int { return $a + $b; }
}

function add(int $a, int $b): int { return ($a ^ $b) & 0xffff; }

function counted(Step $step, int $rounds): int
{
    $sum = 0;
    for ($i = 0; $i < $rounds; $i++) {
        $sum = $step->of($sum);
    }
    return $sum;
}

function down(Step $step, int $rounds): int
{
    $sum = 0;
    for ($i = $rounds; $i > 0; $i--) {
        $sum = $step->of($sum) ^ $i;
    }
    return $sum;
}

function unknown(Step $step, int $limit): int
{
    $at = 0;
    while ($step->of($at) < $limit) {
        $at = $step->of($at);
    }
    return $at;
}

function last(Step $step, int $rounds): int
{
    $i = 0;
    do {
        $i = $step->of($i);
    } while ($i < $rounds);
    return $i;
}

// Three functions deep, and something left to do in each of them.
function outer(Step $step, int $rounds): array
{
    $before = $step->taken;
    $middle = middle($step, $rounds, $before);
    return [$middle, $step->taken - $before, $rounds];
}

function middle(Step $step, int $rounds, int $seed): string
{
    $sum = counted($step, $rounds);
    $more = down($step, $rounds);
    return "$sum:$more:" . ($seed & 1);
}

// Each level has its own loop, and calls the next in the middle of its work.
function nested(Step $step, int $depth, int $rounds): int
{
    $sum = 0;
    for ($i = 0; $i < $rounds; $i++) {
        $sum = $step->of($sum);
    }
    if ($depth > 0) {
        $sum += nested($step, $depth - 1, $rounds);
    }
    for ($i = 0; $i < $rounds; $i++) {
        $sum = add($sum, $i);
    }
    return $sum;
}

// A loop whose callee has one.
function around(Step $step, int $rounds): int
{
    $sum = 0;
    for ($i = 0; $i < 90; $i++) {
        $sum += counted($step, $rounds) & 7;
    }
    return $sum;
}

// The loop ends by an exception in native code, and the frames are all there.
function thrown(Step $step, int $limit): int
{
    $at = 0;
    while (true) {
        $at = $step->until($at, $limit);
    }
}

function catches(Step $step, int $limit): string
{
    try {
        return (string) thrown($step, $limit);
    } catch (RuntimeException $error) {
        $names = array_map(fn($frame) => $frame['function'] . '/' . $frame['line'], $error->getTrace());
        return $error->getMessage() . ' ' . implode(' ', $names);
    }
}

// An object that only the function with the loop holds, and one of its caller.
function holds(int $rounds): int
{
    $own = new Loud('own');
    $sum = 0;
    for ($i = 0; $i < $rounds; $i++) {
        $sum = $own->add($sum, $i);
    }
    return $sum;
}

function holder(int $rounds): int
{
    $mine = new Loud('mine');
    $sum = holds($rounds);
    echo ' after ';
    return $mine->add($sum, 1);
}

// The number of rounds says nothing when the loop ends early.
function early(Step $step, int $rounds, int $stop): int
{
    for ($i = 0; $i < $rounds; $i++) {
        if ($step->of($i) > $stop) {
            return $i;
        }
    }
    return -1;
}

// It becomes a float on the way.
function grows(Step $step, int $rounds): string
{
    $value = PHP_INT_MAX - 200;
    $sum = 0;
    for ($i = 0; $i < $rounds; $i++) {
        $value += $step->size;
        $sum = $step->of($sum);
    }
    return var_export($value, true) . ' ' . $sum;
}

// An argument left out, a closure, a constructor and a static method.
function defaults(Step $step, int $rounds, int $add = 3): int
{
    $sum = $add;
    for ($i = 0; $i < $rounds; $i++) {
        $sum = add($sum, $step->of($i));
    }
    return $sum;
}

final class Filled
{
    public int $sum = 0;
    public function __construct(Step $step, int $rounds)
    {
        for ($i = 0; $i < $rounds; $i++) {
            $this->sum = $step->of($this->sum);
        }
    }
    public static function make(Step $step, int $rounds): int
    {
        $sum = 0;
        for ($i = 0; $i < $rounds; $i++) {
            $sum = $step->of($sum);
        }
        return $sum + (new self($step, $rounds))->sum;
    }
}

function kinds(Step $step, int $rounds): string
{
    $closure = function (int $rounds) use ($step): int {
        $sum = 0;
        for ($i = 0; $i < $rounds; $i++) {
            $sum = $step->of($sum);
        }
        return $sum;
    };
    return defaults($step, $rounds) . ' ' . defaults($step, $rounds, 4) . ' '
        . $closure($rounds) . ' ' . Filled::make($step, $rounds);
}

// A property that is a reference, and a counter that is one.
function shared(Step $step, int $rounds): int
{
    $sum = 0;
    $alias = &$step->taken;
    $alias = 0;
    for ($i = 0; $i < $rounds; $i++) {
        $sum = $step->of($sum);
    }
    return $sum + $alias;
}

// Strings that the caller and the function that is called made.
function kind(int $value, string $odd): string { return $value % 2 === 0 ? 'even' : $odd; }

function labels(Step $step, int $rounds): string
{
    $odd = strrev('ddo');
    $last = '';
    $sum = 0;
    for ($i = 0; $i < $rounds; $i++) {
        $last = kind($i, $odd);
        if ($last === 'odd') {
            $sum = $step->of($sum) + strlen($last);
        }
    }
    return $last . $sum . $odd;
}

function drive(string $name, int $times): string
{
    $step = new Step(1);
    $seen = [];
    foreach ([300, 3, 1500, 40, 70, 0, 129, 1, 65, 64, 2500] as $rounds) {
        for ($time = 0; $time < $times; $time++) {
            $last = match ($name) {
                'counted' => counted($step, $rounds),
                'down' => down($step, $rounds),
                'unknown' => unknown($step, $rounds),
                'last' => last($step, $rounds),
                'outer' => implode(',', outer($step, $rounds)),
                'nested' => nested($step, 6, $rounds),
                'around' => $time > 3 ? 0 : around($step, $rounds),
                'catches' => catches($step, $rounds),
                'early' => early($step, 5000, $rounds),
                'grows' => grows($step, $rounds),
                'kinds' => kinds($step, $rounds),
                'labels' => labels($step, $rounds),
                'shared' => shared(new Step(2), $rounds),
            };
        }
        $seen[] = $last;
    }
    return implode(' ', $seen) . " taken {$step->taken}";
}

foreach (['counted', 'down', 'unknown', 'last', 'outer', 'nested', 'around', 'catches', 'early', 'grows', 'kinds', 'labels', 'shared'] as $name) {
    echo $name, ': ', drive($name, 12), "\n";
}
foreach ([5, 200, 1000] as $rounds) {
    for ($time = 0; $time < 4; $time++) {
        echo holder($rounds), "\n";
    }
}
