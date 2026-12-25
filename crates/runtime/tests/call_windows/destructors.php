<?php
// Calls while an object with a destructor is alive. Each destructor says
// where it ran, so a call that needs no frame, or one that is entered with
// its arguments in place, may not move it.

final class Loud
{
    public static array $seen = [];
    public static int $made = 0;
    public int $n;

    public function __construct(public string $name, public mixed $held = null)
    {
        $this->n = ++self::$made;
    }

    public function __destruct()
    {
        $frame = debug_backtrace()[0];
        $in = debug_backtrace()[1]['function'] ?? 'main';
        echo "  ~{$this->name} in $in, line ", $frame['line'] ?? '-', ', seen ', count(self::$seen), "\n";
        self::$seen[] = $this->name;
    }

    public function name() { return $this->name; }
    public function typedName(): string { return $this->name; }
    public function held() { return $this->held; }
    public function seven() { return 7; }
    public function text() { return 'text'; }
    public function nothing() {}
    public function same($value) { return $value; }
    public function plus(int $by): int { return $this->n * 0 + $by; }
    public function both($a, $b) { return count(self::$seen) . ':' . $a . $b; }
    public function me(): static { return $this; }
    public function has(string $key): bool { return isset($this->held[$key]); }
    public static function make(string $name, mixed $held = null): self { return new self($name, $held); }
    public static function zero() { return 0; }
    public static function pass($value) { return $value; }
    public static function seenBy($a, $b = 'b', ...$rest) { return count(self::$seen) . '/' . func_num_args(); }
}

final class Quiet
{
    public function __construct(public mixed $held = null) {}
    public function held() { return $this->held; }
    public function name(): string { return 'quiet'; }
    public function text() { return 'q'; }
}

function count_seen($a = null, $b = null) { return count(Loud::$seen); }
function same($value) { return $value; }
function second($a, $b) { return $b; }
function sum(int $a, int $b) { return $a + $b; }
function loud(string $name) { return new Loud($name); }
function shown(...$values): string
{
    return implode(' ', array_map(fn($v) => is_object($v) ? $v::class : var_export($v, true), $values));
}

$keep = new Loud('keep', ['key' => 1]);
$id = 3;

for ($round = 0; $round < 3; $round++) {
    echo "round $round\n";

    echo " temporary receivers\n";
    echo shown((new Loud('getter'))->name(), count(Loud::$seen)), "\n";
    echo shown((new Loud('typed'))->typedName(), count(Loud::$seen)), "\n";
    echo shown((new Loud('int'))->seven(), count(Loud::$seen)), "\n";
    echo shown((new Loud('literal'))->text(), count(Loud::$seen)), "\n";
    echo shown((new Loud('null'))->nothing(), count(Loud::$seen)), "\n";
    echo shown((new Loud('param'))->same($id), count(Loud::$seen)), "\n";
    echo shown((new Loud('plus'))->plus($id), count(Loud::$seen)), "\n";
    echo shown((new Loud('me'))->me()->me()->name(), count(Loud::$seen)), "\n";
    echo shown((new Loud('isset', ['a' => 1]))->has('a'), count(Loud::$seen)), "\n";
    echo shown((new Quiet(new Loud('inside')))->name(), count(Loud::$seen)), "\n";
    echo shown((new Quiet(new Loud('moved')))->held()->name(), count(Loud::$seen)), "\n";

    echo " results over an old value\n";
    $x = new Loud('old');
    $x = $keep->name();
    echo $x, "\n";
    $x = new Loud('old2');
    $x = (new Loud('receiver'))->seven();
    echo $x, "\n";
    $x = [new Loud('listed')];
    $x = Loud::zero();
    echo $x, "\n";
    $x = new Loud('old3');
    $x = same($id);
    echo $x, "\n";

    echo " unused results\n";
    (new Loud('unused'))->name();
    (new Loud('unused holder', new Loud('unused held')))->held();
    same(new Loud('unused same'));
    second(new Loud('first'), new Loud('second'));
    second(new Loud('first'), new Loud('second'))->name();
    Loud::pass(new Loud('passed'));
    $made = Loud::make('made');
    unset($made);

    echo " a result as a condition, an argument and a return value\n";
    if ((new Loud('condition'))->seven()) {
        echo '  yes ', count(Loud::$seen), "\n";
    }
    if (!(new Loud('no condition'))->nothing()) {
        echo '  no ', count(Loud::$seen), "\n";
    }
    echo shown(count_seen((new Loud('sent'))->name(), $id)), "\n";
    echo shown($keep->both((new Loud('left'))->name(), (new Loud('right'))->seven())), "\n";
    echo (function () { return (new Loud('returned from'))->text(); })(), ' ', count(Loud::$seen), "\n";
    echo (function () { $local = new Loud('local'); return $local->text(); })(), ' ', count(Loud::$seen), "\n";

    echo " values released between arguments\n";
    echo count_seen([new Loud('element')][0]->n * 0, $id), "\n";
    echo count_seen(loud('read')->n * 0, loud('read again')->n * 0), "\n";
    echo Loud::seenBy([new Loud('static element'), 5][1], $id), "\n";
    echo $keep->both([new Loud('method element'), 5][1], $id), "\n";
    echo (new Quiet([new Loud('new element'), 5][1]))->held(), ' ', count(Loud::$seen), "\n";
    echo sum((new Loud('sum left'))->seven(), (new Loud('sum right'))->seven()), "\n";
    $list = ['a' => new Loud('in a list'), 'b' => 2];
    echo same((function () use (&$list) { $list = null; return 4; })()), ' ', count(Loud::$seen), "\n";

    echo " closures and callables\n";
    $add = fn($by) => $by + 1;
    echo $add((new Loud('to an arrow function'))->seven()), ' ', count(Loud::$seen), "\n";
    $held = new Loud('captured');
    echo (function ($a, $b) use ($held) { return $held->name() . $a . $b; })($id, 'x'), ' ', count(Loud::$seen), "\n";
    unset($held);
    echo (function ($a, $b) { return $a . $b; })((new Loud('to a closure'))->name(), [new Loud('to it too'), 6][1]), ' ', count(Loud::$seen), "\n";
    $name = 'same';
    echo $name((new Loud('by name'))->text()), ' ', count(Loud::$seen), "\n";
    echo [$keep, 'same']((new Loud('by array'))->text()), ' ', count(Loud::$seen), "\n";

    echo " exceptions\n";
    try {
        echo $keep->plus((new Loud('wrong type'))->text());
    } catch (TypeError $e) {
        echo get_class($e), ' ', count(Loud::$seen), "\n";
    }
    try { second(new Loud('abandoned'), (function () { throw new Exception('thrown'); })()); } catch (Exception $e) {
        echo $keep->seven(), $keep->name(), $e->getMessage(), ' ', count(Loud::$seen), "\n";
    }
    unset($e);
}
echo "end\n";
