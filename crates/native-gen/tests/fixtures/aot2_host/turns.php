<?php

// Loops that begin in the interpreter and go on in compiled code: the ones
// of the script itself, and those of functions whose body left before.

final class Point
{
    public function __construct(public int $x, public ?Point $next = null) {}

    public function moved(int $by): Point
    {
        return new Point($this->x + $by, $this->next);
    }
}

class Shape
{
    public const SIDES = 4;
    protected int $seen = 0;

    public function area(int $scale): int
    {
        $this->seen++;
        return $scale * self::SIDES;
    }

    public function seen(): int
    {
        return $this->seen;
    }
}

class Round extends Shape
{
    public function area(int $scale): int
    {
        $this->seen += 2;
        return $scale * 3;
    }
}

final class Loud
{
    public function __construct(private string $name) {}

    public function __destruct()
    {
        echo "gone: {$this->name}\n";
    }
}

function fail_at(int $turn, int $last): int
{
    if ($turn === $last) {
        throw new DomainException("turn $turn");
    }
    return $turn & 7;
}

// `{main}`: numbers.
$total = 0;
for ($i = 0; $i < 200000; $i++) {
    $total += $i % 7;
}
echo "numbers $i $total\n";

// Objects of two classes, and an array both sides read.
$shapes = [new Shape(), new Round(), new Shape()];
$area = 0;
for ($i = 0; $i < 150000; $i++) {
    $area += $shapes[$i % 3]->area($i & 15);
}
echo "shapes $area {$shapes[0]->seen()} {$shapes[1]->seen()}\n";

// A copy made before the loop does not see what the loop writes.
$list = [1, 2, 3];
$copy = $list;
for ($i = 0; $i < 100000; $i++) {
    $list[$i % 3] += 1;
}
echo 'copy ', implode(',', $copy), ' list ', implode(',', $list), "\n";

// A `foreach` that is under way, with its key.
$big = range(1, 120000);
$big['last'] = 7;
$sum = 0;
$keys = 0;
foreach ($big as $key => $value) {
    $sum += $value;
    $keys += is_int($key) ? $key : 1;
}
echo "foreach $sum $keys $key $value\n";

// An object chain that grows and is dropped again.
$head = null;
for ($i = 0; $i < 90000; $i++) {
    $head = new Point($i, $i % 100 === 0 ? null : $head);
    $head = $head->moved(1);
}
$length = 0;
for ($at = $head; $at !== null; $at = $at->next) {
    $length++;
}
echo "chain $length {$head->x}\n";

// The type changes long after the loop was entered.
$grows = PHP_INT_MAX - 100000;
for ($i = 0; $i < 100010; $i++) {
    $grows += 1;
}
var_dump($grows);

// An undefined variable warns on every turn it is read.
$missing = 0;
for ($i = 0; $i < 100000; $i++) {
    if ($i === 99998) {
        $missing = $missing + $nowhere;
    }
    $missing++;
}
echo "missing $missing\n";

// An exception out of a call, caught around the loop, and its trace.
try {
    $low = 0;
    for ($i = 0; ; $i++) {
        $low += fail_at($i, 99999);
    }
} catch (DomainException $error) {
    echo get_class($error), ' ', $error->getMessage(), " $i $low line ", $error->getLine(), "\n";
    echo preg_replace('~#(\d+) .*/~', '#$1 ', $error->getTraceAsString()), "\n";
}

// Caught inside the loop.
$caught = 0;
for ($i = 0; $i < 100000; $i++) {
    try {
        $caught += fail_at($i, 3 * intdiv($i, 3)) >= 0 ? 0 : 1;
    } catch (DomainException) {
        $caught++;
    }
}
echo "caught $caught\n";

// A reference made before the loop, and one made in it.
$target = 0;
$alias = &$target;
for ($i = 0; $i < 100000; $i++) {
    $alias += 2;
}
unset($alias);
echo "alias $target\n";

$values = [1, 2, 3];
for ($i = 0; $i < 90000; $i++) {
    foreach ($values as &$slot) {
        $slot = ($slot + 1) % 1000;
    }
    unset($slot);
}
echo 'slots ', implode(',', $values), "\n";

// Destructors run where PHP runs them.
$loud = new Loud('before');
for ($i = 0; $i < 100000; $i++) {
    if ($i === 80000) {
        $loud = new Loud('middle');
    }
}
$loud = null;
echo "after\n";

// A function whose first statement no body can finish, then a loop.
function late(int $turns): string
{
    static $ready = null;
    $names = ['a', 'bb', 'ccc'];
    $text = '';
    for ($i = 0; $i < $turns; $i++) {
        $text .= $names[$i % 3];
        if (strlen($text) > 100) {
            $text = substr($text, 50);
        }
    }
    return $text;
}

function nested(int $rows, int $columns): int
{
    $sum = 0;
    $row = 0;
    while ($row < $rows) {
        for ($column = 0; $column < $columns; $column++) {
            if ($column === $row) {
                continue;
            }
            $sum += $row ^ $column;
        }
        $row++;
    }
    return $sum;
}

final class Runner
{
    private int $turns = 0;
    public function run(int $turns): int
    {
        $self = $this->turns === 0 ? $this : clone $this;
        $sum = 0;
        for ($i = 0; $i < $turns; $i++) {
            $sum += $self->step($i);
        }
        return $sum + $this->turns;
    }

    private function step(int $i): int
    {
        $this->turns++;
        return $i & 3;
    }
}

echo late(150000), "\n", nested(400, 400), "\n", (new Runner())->run(200000), "\n";
echo (new Runner())->run(200000), "\n";

// What a loop leaves behind is there for the rest of the script.
echo count($big), ' ', $i, ' ', isset($nowhere) ? 'set' : 'unset', ' ', $value, "\n";
