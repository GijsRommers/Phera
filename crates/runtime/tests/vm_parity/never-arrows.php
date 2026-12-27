<?php
// An arrow function that never returns has nothing to return: its body runs as
// a statement, and PHP complains only if that statement ends.

namespace Arrows;

function fails(string $why): never
{
    throw new \LogicException($why);
}

#[\NoDiscard]
function kept(): int
{
    return 1;
}

set_error_handler(function (int $level, string $message): bool {
    echo "warning: $message\n";
    return true;
});

$cases = [
    'throws' => fn(): never => throw new \LogicException('thrown'),
    'static' => static fn(): NEVER => throw new \LogicException('static'),
    'calls' => fn($why): never => fails("called $why"),
    'value' => fn(): never => 1 + 1,
    'prints' => fn(): never => print("printed\n"),
    'missing' => fn(): never => $missing,
    'reference' => fn &(): never => $missing,
    'discards' => fn(): never => kept(),
    'nested' => fn(): \Closure => fn(): never => throw new \LogicException('inner'),
    'called' => fn(): mixed => (fn(): never => null)(),
    'finally' => function () {
        try {
            (fn(): never => fails('in try'))();
        } finally {
            echo "finally\n";
        }
    },
];
foreach ($cases as $name => $case) {
    try {
        $result = $case('here');
        if ($result instanceof \Closure) {
            $result = $result();
        }
        echo "$name returned\n";
    } catch (\Throwable $error) {
        $message = preg_replace('/\{closure.*\}/', '{closure}', $error->getMessage());
        echo "$name: ", $error::class, ": $message, line {$error->getLine()}, ", count($error->getTrace()), " frames\n";
    }
}

class Door
{
    public \Closure $close;

    public function __construct()
    {
        $this->close = fn(): never => $this->shut();
    }

    private function shut(): never
    {
        throw new \RuntimeException('shut');
    }
}

try {
    (new Door)->close->__invoke();
} catch (\RuntimeException $error) {
    echo $error->getMessage(), ', ', count($error->getTrace()), " frames\n";
}
echo new \ReflectionFunction($cases['throws'])->getReturnType(), "\n";

// PHP reports the end of the function: the line of the token after its body.
set_error_handler(function (int $level, string $message, string $file, int $line): bool {
    echo "warning on line $line\n";
    return true;
});
$ends = [
    'next line' => fn(): never =>
        123,
    'call' => fn(): never =>
        kept(
        ),
    'comma' => fn(): never => 1
        +
        2
        // Not yet.
        ,
    'array' => fn(): never => [
        1,
    ],
    'called' => fn() => (fn(): never =>
        5
    )(),
];
foreach ($ends as $name => $end) {
    try {
        $end();
    } catch (\TypeError $error) {
        echo "$name: line {$error->getLine()}\n";
    }
}
