<?php
// Declarations the build could not see. Compiled code relies on the names and
// the property slots of the program, so it has to stop when one changes.
namespace App;

class Point
{
    public function __construct(public int $x = 1, public int $y = 2) {}
    public function sum(): int { return $this->x + $this->y; }
    public static function of(int $x): static { return new static($x); }
}
if (getenv('NEVER_SET')) {
    class Late { public string $from = 'build'; }
    function later(): string { return 'build'; }
}
function loud(string $s): string { return strtoupper($s) . strlen($s); }
function late(): string { return (new Late())->from . later(); }
function total(array $points): int
{
    $total = 0;
    foreach ($points as $point) {
        $total += $point->x + $point->sum();
    }
    return $total;
}
function round_trip(int $n): string
{
    $points = [];
    for ($i = 0; $i < $n; $i++) {
        $points[] = Point::of($i);
    }
    return total($points) . loud('abc');
}

echo round_trip(5), "\n";
eval('namespace App; class Late { public int $pad = 0; public string $from = "eval"; } function later() { return "!"; }');
echo late(), ' ', round_trip(5), "\n";
eval('namespace App; class Odd extends Point { public int $x { get => 100; } }');
echo total([new Odd(1, 2), new Point(1, 2)]), ' ', round_trip(5), "\n";
eval('namespace App; function strlen($s) { return "<" . \strlen($s) . ">"; }');
echo round_trip(5), ' ', loud('abcd'), "\n";
