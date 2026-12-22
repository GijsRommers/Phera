<?php

// Variables that are PHP references: parameters and captures by reference,
// variables that others are bound to, and what traces and warnings say.

set_error_handler(static function (int $level, string $message, string $file, int $line): bool {
    echo "[$level] $message on line $line\n";

    return true;
});

function skip(string $text, int &$at): int
{
    $from = $at;
    while (isset($text[$at]) && $text[$at] === ' ') {
        $at++;
    }

    return $at - $from;
}

function word(string $text, int &$at, ?string &$found = null): bool
{
    skip($text, $at);
    $found = '';
    while (isset($text[$at]) && $text[$at] !== ' ') {
        $found .= $text[$at];
        ++$at;
    }

    return $found !== '';
}

function words(string $text): array
{
    $at = 0;
    $all = [];
    while (word($text, $at, $one)) {
        $all[] = $one;
    }
    $all[] = $at;

    return $all;
}
for ($i = 0; $i < 3; $i++) {
    echo json_encode(words("  some words   here $i ")), "\n";
}

function swap(&$a, &$b): void
{
    [$a, $b] = [$b, $a];
}

function rotate(array $list): array
{
    $x = $list[0];
    $y = $list[1];
    swap($x, $y);
    swap($x, $x);
    swap($list[0], $list[2]);

    return [$x, $y, $list];
}
echo json_encode([rotate([1, 'two', 3.5]), rotate([[1], null, 'x'])]), "\n";

function push(array &$list, mixed $item, string|int|null $key = null): int
{
    if ($key === null) {
        $list[] = $item;
    } else {
        $list[$key]['in'] = $item;
        unset($list['gone']);
    }

    return count($list);
}

function pushes(int $rounds): array
{
    $list = ['gone' => 1];
    $copy = $list;
    for ($i = 0; $i < $rounds; $i++) {
        push($list, $i);
        push($list, "v$i", "k$i");
    }
    $kept = $list;
    push($list, 'last');

    return [$list, $copy, count($kept)];
}
echo json_encode(pushes(3)), "\n";

function total(array $tree, int &$sum): void
{
    foreach ($tree as $leaf) {
        if (is_array($leaf)) {
            total($leaf, $sum);
        } else {
            $sum += $leaf;
        }
    }
}

function totals(array $tree): int|float
{
    $sum = 0;
    total($tree, $sum);

    return $sum;
}
echo totals([1, [2, [3, 4]], [[[5]]]]), "\n";
var_dump(totals([PHP_INT_MAX, [1]]));

function parameters_change(int $given, string $text): array
{
    skip($text, $given);
    $alias = &$text;
    $alias .= '!';
    $shown = func_get_args();

    return [$given, $text, $shown];
}
echo json_encode([parameters_change(0, '   x'), parameters_change(1, ' ')]), "\n";

function bound(int $rounds): array
{
    $a = 1;
    $b = &$a;
    $c = $b;
    for ($i = 0; $i < $rounds; $i++) {
        $b += 2;
        $c++;
        $a = $a * 2;
        $b--;
    }
    $list = [$a, &$a];
    unset($b);
    $b = 'free';
    $a = 'other';

    return [$a, $b, $c, $list, isset($b), $list[1] ?? null];
}
echo json_encode(bound(4)), "\n";

function counts(int $rounds): array
{
    $count = 0;
    $seen = [];
    $note = function (string $what) use (&$count, &$seen): int {
        $seen[$what] = ($seen[$what] ?? 0) + 1;

        return ++$count;
    };
    for ($i = 0; $i < $rounds; $i++) {
        $last = $note('k' . $i % 3);
        $count += 10;
    }

    return [$count, $seen, $last];
}
echo json_encode(counts(7)), "\n";

function recursive(int $n): int
{
    $fib = function (int $n) use (&$fib): int {
        return $n < 2 ? $n : $fib($n - 1) + $fib($n - 2);
    };

    return $fib($n);
}
echo recursive(12), "\n";

class Reader
{
    public int $limit = 5;
    public ?array $found = null;
    private static int $made = 0;

    public function __construct(private string $text, ?int &$number = null)
    {
        $number = ++self::$made;
    }

    public function next(int &$at, string &$out): bool
    {
        if ($at >= strlen($this->text)) {
            return false;
        }
        $out = $this->text[$at++];

        return true;
    }

    public function all(): string
    {
        $at = 0;
        $out = '';
        $all = '';
        while ($this->next($at, $out)) {
            $all .= $out . self::mark($at) . '-';
        }

        return $all . $at . $out;
    }

    private static function mark(int &$at): string
    {
        return $at % 2 ? 'o' : 'e';
    }

    public function bump(int &$by): int
    {
        $by = $by + 1;
        $this->limit += $by;

        return $this->limit;
    }

    public function own(): int
    {
        $this->bump($this->limit);

        return $this->limit;
    }
}

class Louder extends Reader
{
    public function next(int &$at, string &$out): bool
    {
        $more = parent::next($at, $out);
        $out = strtoupper($out);

        return $more;
    }
}

function read_all(int $rounds): void
{
    for ($i = 0; $i < $rounds; $i++) {
        $reader = $i % 2 ? new Louder("abc$i", $number) : new Reader("xyz$i", $number);
        echo $reader->all(), ' ', $number, ' ', $reader->own(), "\n";
    }
}
read_all(4);

function of_anyone(object $any, int $by): int
{
    $any->bump($by);

    return $by;
}
echo of_anyone(new Reader('x'), 4), ' ', of_anyone(new class {
    public function bump(int $by): void
    {
        $by++;
    }
}, 4), "\n";

function typed(int &$number, string $how): void
{
    $number = match ($how) {
        'text' => 'any text',
        'null' => null,
        default => $number + 1,
    };
}

function typed_property(): array
{
    $reader = new Reader('x');
    $limit = &$reader->limit;
    $limit = 7;
    $out = [];
    foreach (['more', 'text', 'null'] as $how) {
        try {
            typed($limit, $how);
        } catch (TypeError $e) {
            $out[] = $e->getMessage() . ' ' . $e->getLine();
        }
        $out[] = $reader->limit;
    }
    $limit = '12';
    $out[] = $reader->limit;

    return $out;
}
var_dump(typed_property());

function converts(int $n): array
{
    $text = '41';
    typed($text, 'more');
    $any = 5;
    typed($any, 'text');
    $empty = 1.0;
    typed($empty, 'null');

    return [$n, $text, $any, $empty];
}
var_dump(converts(1));

function refuses(array $what): string
{
    try {
        typed($what, 'more');
    } catch (TypeError $e) {
        return substr($e->getMessage(), 0, 60) . ' ' . $e->getLine();
    }

    return 'nothing';
}
echo refuses([1]), "\n";

function matching(string $pattern, string $text, ?array &$matches = null): bool
{
    return preg_match($pattern, $text, $matches) === 1;
}

function matches(string $text): array
{
    $out = [];
    for ($i = 0; $i < 3; $i++) {
        if (matching('/(\d)([a-z]+)/', $text . $i . 'ab', $m)) {
            $out[] = $m[2] . $m[1];
        }
    }
    matching('/none/', $text);
    $out[] = matching('/none/', $text, $m);
    $out[] = $m;

    return $out;
}
echo json_encode(matches('t')), "\n";

function sorts(array $list): array
{
    $alias = &$list;
    sort($list);
    $popped = array_pop($list);
    array_unshift($alias, 'first');

    return [$list, $popped, end($list), key($list)];
}
echo json_encode(sorts([3, 1, 2])), "\n";

function fails(int &$depth): void
{
    $depth++;
    if ($depth > 3) {
        $trace = '';
        foreach ((new Exception())->getTrace() as $call) {
            $trace .= $call['function'] . '(' . json_encode($call['args'] ?? []) . ') ';
        }
        throw new LogicException("too deep: $trace");
    }
    try {
        fails($depth);
    } finally {
        $depth += 10;
    }
}

function caught(): array
{
    $depth = 0;
    try {
        fails($depth);
    } catch (LogicException $e) {
        return [$depth, $e->getMessage()];
    }

    return [];
}
echo json_encode(caught()), "\n";

function catches(array &$log): int
{
    $e = 'before';
    $alias = &$e;
    try {
        throw new RuntimeException('into a reference');
    } catch (RuntimeException $e) {
        $log[] = $alias->getMessage();
    }

    return count($log);
}
$log = [];
echo catches($log), catches($log), json_encode($log), "\n";

function undefined(int $n): array
{
    if ($n > 1) {
        $maybe = $n;
    }
    $read = $maybe;
    $alias = &$maybe;
    $first = $maybe;
    $alias = 5;
    unset($alias);
    $sum = $maybe + $n;
    unset($maybe);
    $gone = $maybe;

    return [$read, $first, $sum, $gone];
}
echo json_encode([undefined(1), undefined(2)]), "\n";

function names(int $a): array
{
    $b = &$a;
    $b = 9;
    $made = compact('a', 'b');
    $made['a'] = 0;
    extract(['a' => 11]);

    return [$made, $a, $b, array_keys(get_defined_vars())];
}
echo json_encode(names(1)), "\n";

function not_a_variable(): int
{
    $list = [3, 4];
    $sum = 0;
    total($list, $sum);
    total(array_reverse($list), $sum);
    $at = skip('  x', $sum);

    return $sum + $at;
}
echo not_a_variable(), "\n";

function to_objects(?Reader &$reader, int $n): string
{
    $reader ??= new Reader("made$n");
    $reader->limit = $n;
    $old = $reader;
    $reader = null;

    return $old->all();
}

function objects(): array
{
    $reader = null;
    $out = [];
    for ($i = 0; $i < 3; $i++) {
        $out[] = to_objects($reader, $i);
        $out[] = $reader;
        $reader = $i ? new Louder('given') : null;
    }

    return $out;
}
echo json_encode(objects()), "\n";

function loops(array $rows): array
{
    $last = null;
    $seen = &$last;
    $key = null;
    $at = &$key;
    $out = [];
    foreach ($rows as $key => $last) {
        $out[] = "$at=$seen";
    }

    return [$out, $seen, $at];
}
echo json_encode(loops(['a' => 1, 'b' => 'two'])), "\n";

function spread(int &$a, int ...$rest): int
{
    $a += count($rest);

    return $a;
}

function spreads(): array
{
    $a = 1;
    spread($a, 1, 2, 3);
    $list = [10, 20];
    spread(...$list);
    $f = 'spread';
    $f($a, 5);
    $g = spread(...);
    $g($a);
    call_user_func_array('spread', [&$a, 1]);

    return [$a, $list];
}
echo json_encode(spreads()), "\n";

// A reference nothing else holds any more is a value again, for writes too.
class Kept
{
    public $value = 'a';
    public int $number = 1;
    protected $hidden = [];
    public function __construct(public array $rows = []) {}
    public function hide($what): mixed { $this->hidden = $what; return $this->hidden; }
    public function bind(): void { $to = &$this->hidden; $to = 'bound'; }
}
function keep(Kept $kept, $new): mixed { $kept->value = $new; return $kept->value; }
function keepAny($kept, $new): mixed { $kept->value = $new; return $kept->value; }
function count_to(Kept $kept, $to): int { $kept->number = $to; return $kept->number; }
function touch_all(array $rows): array
{
    foreach ($rows as &$row) {
        $row['n']++;
    }
    unset($row);
    $before = $rows;
    $rows[0]['n'] = 5;
    $rows[1] = 7;
    unset($rows[2]['n']);
    $rows[3]['deep']['er'] = true;
    return [$before, $rows];
}
function touch_shared(array $rows): array
{
    foreach ($rows as &$row) {
        $row['n']++;
    }
    $copy = $rows;
    $last = count($rows) - 1;
    $rows[$last]['n'] = 50;
    $rows[0]['n'] = 60;
    return [$copy, $rows];
}
function in_property(Kept $kept): array
{
    foreach ($kept->rows as &$row) {
        $row['n'] *= 2;
    }
    unset($row);
    $before = clone $kept;
    $kept->rows[0]['n'] = 'new';
    $kept->rows[1] = 'whole';
    unset($kept->rows[2]['n']);
    return [$before->rows, $kept->rows];
}
$rows = [['n' => 1], ['n' => 2], ['n' => 3], ['n' => 4]];
for ($i = 0; $i < 3; $i++) {
    echo json_encode(touch_all($rows)), json_encode(touch_shared($rows)), "\n";
    echo json_encode(in_property(new Kept($rows))), "\n";
    $kept = new Kept();
    $alias = &$kept->value;
    $alias = 'aliased';
    echo keep($kept, [$i]) === $alias ? 'same ' : 'other ', keepAny($kept, "x$i"), $alias, "\n";
    unset($alias);
    echo keep($kept, 'y'), keepAny($kept, 1.5), json_encode($kept), "\n";
    $kept->bind();
    echo json_encode($kept->hide([$i])), json_encode($kept->hide(null)), "\n";
    $number = &$kept->number;
    echo count_to($kept, 7), $number, count_to($kept, '8'), $number, "\n";
    unset($number);
    echo count_to($kept, 9), count_to($kept, '10'), "\n";
    try {
        count_to($kept, 'many');
    } catch (TypeError $e) {
        echo $e->getMessage(), "\n";
    }
    var_dump($kept);
}

// A property that a call bound is one with a value of its own again.
final class Bound
{
    public $any = 0;
    public int $number = 0;
    public string $text = '';
    public array $list = [];
}
function bump(&$value): void { $value++; }
function rewrite(Bound $it, int $by): string
{
    bump($it->any);
    bump($it->number);
    $alias = &$it->text;
    $it->text = 'through';
    $seen = $alias;
    unset($alias);
    for ($i = 0; $i < 3; $i++) {
        $it->any = [$by, $i];
        $it->number = $by + $i;
        $it->text = "text $i";
        $it->text .= '!';
        $it->list[] = $i;
    }
    return $seen . json_encode($it);
}
for ($i = 0; $i < 3; $i++) {
    $bound = new Bound();
    $list = &$bound->list;
    echo rewrite($bound, $i), json_encode($list);
    $copy = clone $bound;
    $bound->list[] = 'shared';
    unset($list);
    $bound->list[] = 'own';
    echo json_encode([$copy, $bound]), "\n";
    try {
        $bound->number = "n$i";
    } catch (TypeError $e) {
        echo $e->getMessage(), "\n";
    }
    var_dump($bound);
}

// Built-in functions that take an array by reference, on properties.
final class Dropped
{
    public function __construct(public string $name) {}
    public function __destruct()
    {
        echo '~', $this->name;
    }
}
class Stack
{
    public array $items = [];
    public array|string $either = [];
    protected ?array $maybe = null;
    public $untyped = ['x' => 1, 'y' => 2];
    public readonly array $fixed;
    private ?Stack $inner = null;

    public function push(mixed $value): int
    {
        return array_push($this->items, $value);
    }
    public function pushes(mixed $a, int $b): int
    {
        array_unshift($this->items, $a, $b);
        return array_push($this->items, $a, $b, 'end');
    }
    public function pop(): mixed
    {
        return array_pop($this->items);
    }
    public function drop(): void
    {
        array_pop($this->items);
        echo '.';
        array_shift($this->items);
        echo '.';
    }
    public function last(): mixed
    {
        return end($this->items);
    }
    public function walk(): string
    {
        $text = '';
        for ($value = reset($this->untyped); $value !== false; $value = next($this->untyped)) {
            $text .= key($this->untyped) . '=' . $value . ',';
        }
        return $text . var_export(prev($this->untyped), true);
    }
    public function sorted(): string
    {
        $this->either = ['b' => 1, 'a' => 2, 'c' => 3];
        ksort($this->either);
        $text = implode(',', array_keys($this->either));
        krsort($this->either);
        return $text . implode(',', array_keys($this->either));
    }
    public function nested(int $depth): mixed
    {
        $this->inner ??= new Stack();
        array_push($this->inner->items, $depth);
        return array_shift($this->inner->items);
    }
    public function wrong(int $which): mixed
    {
        return match ($which) {
            0 => array_pop($this->maybe),
            1 => array_push($this->fixed, 1),
            2 => end($this->nowhere),
        };
    }
    public function fix(): void
    {
        $this->fixed = [1];
    }
    public function &shared(): array
    {
        return $this->items;
    }
}
function stacks(int $i): void
{
    $stack = new Stack();
    echo $stack->push($i), $stack->push("text $i"), $stack->push([$i]), $stack->pushes($i, 2);
    echo json_encode([$stack->last(), $stack->pop(), $stack->pop(), $stack->items]), "\n";
    $copy = $stack->items;
    $reference = &$stack->shared();
    $stack->push('both');
    $stack->pop();
    $stack->push('kept');
    echo json_encode([$copy, $reference, $stack->items]), "\n";
    unset($reference);
    $stack->items = [new Dropped("a$i"), 1, new Dropped("b$i")];
    $stack->drop();
    $stack->items = [new Dropped("c$i")];
    $held = $stack->pop();
    echo json_encode([$stack->pop(), $stack->last(), count($stack->items)]), $held->name;
    $held = null;
    echo $stack->walk(), $stack->sorted(), $stack->nested($i), "\n";
    $stack->items = [PHP_INT_MAX => 1];
    try {
        $stack->push(1);
    } catch (Error $e) {
        echo $e->getMessage(), count($stack->items), "\n";
    }
    $stack->fix();
    foreach ([0, 1, 2] as $which) {
        try {
            var_dump(@$stack->wrong($which));
        } catch (Error $e) {
            echo get_class($e), $e->getMessage(), "\n";
        }
    }
}
for ($i = 0; $i < 6; $i++) {
    stacks($i);
}
