<?php
// Classes: inheritance, magic methods, interfaces PHP itself calls.

interface Shape
{
    const SIDES = 0;

    public function area(): float;
}

abstract class Named implements Shape
{
    protected static int $count = 0;

    public function __construct(protected string $name = 'shape')
    {
        static::$count++;
        self::log('new');
    }

    private static function log(string $message): void
    {
        echo static::class, ": $message\n";
    }

    public function describe(): string
    {
        return $this->name . '=' . number_format($this->area(), 2);
    }

    public static function count(): int
    {
        return static::$count;
    }

    public function __toString(): string
    {
        return "[{$this->describe()}]";
    }
}

final class Circle extends Named
{
    public function __construct(private float $radius)
    {
        parent::__construct('circle');
    }

    public function area(): float
    {
        return M_PI * $this->radius ** 2;
    }
}

class Square extends Named
{
    const SIDES = 4;

    public function __construct(public int|float $side)
    {
        parent::__construct();
    }

    public function area(): float
    {
        return $this->side * $this->side;
    }
}

class Magic
{
    private array $data = ['a' => 1];

    public function __get(string $name): mixed
    {
        echo "get $name\n";
        return $this->data[$name] ?? null;
    }

    public function __set(string $name, mixed $value): void
    {
        echo "set $name\n";
        $this->data[$name] = $value;
    }

    public function __isset(string $name): bool
    {
        return isset($this->data[$name]);
    }

    public function __unset(string $name): void
    {
        unset($this->data[$name]);
    }

    public function __call(string $name, array $arguments): string
    {
        return "$name(" . implode(',', $arguments) . ')';
    }

    public static function __callStatic(string $name, array $arguments): string
    {
        return "static $name";
    }

    public function __invoke(int $x): int
    {
        return $x + 1;
    }
}

/** `__get` of one property that reads another through `__get`. */
class Lazy
{
    public function __get(string $name): mixed
    {
        return $name === 'total' ? $this->price * 2 : 21;
    }
}

class Account
{
    public int $visits = 1;
    public readonly int $id;
    private int $balance = 2;
    public ?Account $parent = null;

    public function __construct()
    {
        $this->id = 5;
    }

    public function __clone()
    {
        $this->visits = 99;
    }
}

class Table implements ArrayAccess, Countable, IteratorAggregate
{
    private array $rows = [];

    public function offsetExists(mixed $key): bool
    {
        return isset($this->rows[$key]);
    }

    public function offsetGet(mixed $key): mixed
    {
        return $this->rows[$key] ?? 'none';
    }

    public function offsetSet(mixed $key, mixed $value): void
    {
        if ($key === null) {
            $this->rows[] = $value;
        } else {
            $this->rows[$key] = $value;
        }
    }

    public function offsetUnset(mixed $key): void
    {
        unset($this->rows[$key]);
    }

    public function count(): int
    {
        return count($this->rows);
    }

    public function getIterator(): Iterator
    {
        return new ArrayIterator($this->rows);
    }
}

class Countdown implements Iterator
{
    private int $left = 3;

    public function current(): mixed
    {
        return $this->left * 10;
    }

    public function key(): mixed
    {
        return "left{$this->left}";
    }

    public function next(): void
    {
        $this->left--;
    }

    public function rewind(): void
    {
        $this->left = 3;
    }

    public function valid(): bool
    {
        return $this->left > 0;
    }
}

class Secret
{
    private string $word = 'hidden';

    public function visible(): array
    {
        $seen = [];
        foreach ($this as $name => $value) {
            $seen[$name] = $value;
        }
        return $seen;
    }
}

class Open extends Secret
{
    public string $word = 'shown';
}

$shapes = [new Circle(1.5), new Square(3), new Square(2)];
foreach ($shapes as $shape) {
    echo $shape->describe(), ' ', $shape, ' ', $shape::SIDES, "\n";
}
echo Named::count(), "\n";
var_dump($shapes[1] instanceof Shape, $shapes[1]);
usort($shapes, fn(Shape $x, Shape $y): int => $x->area() <=> $y->area());
foreach ($shapes as $shape) {
    echo "$shape ";
}
echo "\n";

$magic = new Magic();
echo $magic->a, "\n";
$magic->b = 5;
$magic->b++;
echo $magic->b, isset($magic->zz) ? 1 : 0, isset($magic->b) ? 1 : 0, "\n";
unset($magic->b);
echo isset($magic->b) ? 1 : 0, $magic->foo(1, 2), Magic::bar(), $magic(4), "\n";
echo implode(',', array_map($magic, [1, 2])), "\n";
echo (new Lazy())->total, "\n";

$account = new Account();
$copy = clone $account;
echo $copy->visits, $account->visits, "\n";
foreach ([fn() => $account->id = 6, fn() => $account->balance, fn() => $account->visits = 'many'] as $write) {
    try {
        $write();
    } catch (Error $error) {
        echo $error->getMessage(), "\n";
    }
}
$account->parent = new Account();
$account->parent->visits = 7;
echo $account?->parent?->visits, $account->parent->parent?->visits ?? 'nobody', "\n";
print_r($account);
var_dump($account == $copy, $account);
$plain = new stdClass();
$plain->a = 1;
$plain->{'b c'} = [1];
var_dump($plain, (array) $plain, (object) ['q' => 1]);

$table = new Table();
$table[] = 1;
$table['x'] = 2;
echo $table['x'], $table['nope'], isset($table['x']) ? 'Y' : 'N', count($table), "\n";
foreach ($table as $key => $value) {
    echo "$key=$value ";
}
unset($table['x']);
echo count($table), "\n";
foreach (new Countdown() as $key => $value) {
    echo "$key=$value ";
}
echo "\n";
var_dump((new Open())->visible(), get_object_vars(new Open()));

$anonymous = new class(5) extends Account {
    public function __construct(public int $value)
    {
        parent::__construct();
    }

    public function twice(): int
    {
        return $this->value * 2;
    }
};
echo $anonymous->twice(), $anonymous->id, "\n";
$reader = function (): int {
    return $this->balance;
};
echo Closure::bind($reader, $account, Account::class)(), $reader->call($account), "\n";
$length = strlen(...);
echo $length('four'), "\n";

function next_number(): int
{
    static $number = 0;
    return ++$number;
}
next_number();
echo next_number(), next_number(), "\n";
function all(int $first, ...$rest): string
{
    return $first . count($rest) . implode('', $rest);
}
echo all(1, 2, 3), all(...[1, 2]), "\n";
function named(int $a, int $b = 2, int $c = 3): string
{
    return "$a$b$c";
}
echo named(1, c: 9), named(c: 1, a: 2), "\n";
