<?php
// What runs when: `finally`, destructors and handlers.

class Noisy
{
    public ?Noisy $next = null;

    public function __construct(public string $name) {}

    public function __destruct()
    {
        echo "~{$this->name}\n";
    }
}

class CustomError extends InvalidArgumentException
{
    public int $extra = 5;

    public function __construct(string $message, private int $code2 = 3)
    {
        parent::__construct($message, 42);
    }

    public function second(): int
    {
        return $this->code2;
    }
}

function guarded(int $n): string
{
    $noisy = new Noisy("guarded$n");
    try {
        if ($n > 1) {
            throw new RuntimeException("failed$n", $n);
        }
        return "returned$n";
    } catch (LogicException $error) {
        echo "not this one\n";
    } finally {
        echo "finally$n\n";
    }
    return 'never';
}

function overridden(): string
{
    try {
        return 'try';
    } finally {
        return 'finally';
    }
}

function skipping(): void
{
    foreach ([1, 2, 3] as $i) {
        try {
            if ($i === 2) {
                continue;
            }
            echo $i, "\n";
        } finally {
            echo "after $i\n";
        }
    }
}

function deep(int $n): int
{
    $noisy = new Noisy("deep$n");
    if ($n === 0) {
        throw new LogicException('at the bottom');
    }
    return deep($n - 1);
}

function typed(int $n): int
{
    return $n;
}

function trace(): array
{
    return debug_backtrace();
}

function outer(mixed ...$arguments): array
{
    return trace();
}

echo guarded(1), "\n";
try {
    guarded(2);
} catch (Exception $error) {
    echo get_class($error), ' ', $error->getMessage(), ' ', $error->getCode(), ' ', $error->getLine(), "\n";
    echo $error->getTraceAsString(), "\n";
}
echo overridden(), "\n";
skipping();
try {
    deep(3);
} catch (LogicException $error) {
    echo $error->getMessage(), ' ', count($error->getTrace()), "\n";
}
try {
    try {
        throw new Exception('first');
    } finally {
        throw new Exception('second');
    }
} catch (Exception $error) {
    echo $error->getMessage(), ' after ', $error->getPrevious()->getMessage(), "\n";
}
try {
    throw new CustomError('custom');
} catch (RuntimeException | InvalidArgumentException $error) {
    echo $error->getMessage(), $error->getCode(), $error->extra, $error->second(), "\n";
}

// Exceptions out of an argument list that is half done.
$calls = [
    fn() => typed('abc'),
    fn() => typed(),
    fn() => implode(',', [typed(1), new Noisy('argument'), typed([])]),
    fn() => undefined_function(new Noisy('unused')),
    fn() => (new Noisy('receiver'))->missing(1),
    fn() => null_value()->method(),
    fn() => match (typed(5)) { 1 => 2 },
    fn() => new DateTimeImmutable('not a date'),
    fn() => array_map(fn($x) => throw new DomainException("at $x"), [1, 2]),
];
function null_value(): mixed
{
    return null;
}
foreach ($calls as $call) {
    try {
        $call();
        echo "no error\n";
    } catch (Throwable $error) {
        echo get_class($error), ': ', preg_replace('~/\S+/~', '', $error->getMessage()), "\n";
    }
}
var_dump(typed('5'));

// Destructors: on assignment, in order of the elements, then properties.
$a = new Noisy('a');
$b = new Noisy('b');
$a = null;
echo "after a\n";
$pair = [new Noisy('one'), new Noisy('two')];
$pair = 'gone';
$chain = new Noisy('outer');
$chain->next = new Noisy('middle');
$chain->next->next = new Noisy('inner');
unset($chain);
new Noisy('unused');
(function (): void {
    $local = new Noisy('local');
    $other = new Noisy('other');
    echo "leaving\n";
})();
$cycle = new Noisy('cycle');
$cycle->next = $cycle;
unset($cycle);

$trace = outer([1], 'two');
echo count($trace), $trace[0]['function'], $trace[1]['function'], $trace[1]['line'], count($trace[1]['args']), "\n";

set_error_handler(function (int $level, string $message): bool {
    echo "handled $level: $message\n";
    return true;
});
echo $undefined;
echo [1][5];
restore_error_handler();
echo [1][6];
$last = new Noisy('last');
throw new Exception('uncaught');
