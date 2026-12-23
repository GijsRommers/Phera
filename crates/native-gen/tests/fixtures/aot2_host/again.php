<?php
// Functions called once whose bodies leave in the middle of a loop.

spl_autoload_register(function (string $class): void {
    echo "[load $class]";
    eval("final class $class { public function __construct(public int \$at) {}
        public function __destruct() { echo '[', static::class, ' ', \$this->at, ' goes]'; } }");
});

final class Plain
{
    public function __construct(public string $name) {}
}
final class Noted
{
    public function __construct(public string $name) {}
    public function __destruct()
    {
        echo "[{$this->name} goes]";
    }
}

/** Leaves three times: each class is loaded once. */
function rarely(int $turns): int
{
    $held = new Plain('held');
    $sum = 0;
    for ($i = 0; $i < $turns; $i++) {
        $sum += $i % 7;
        if ($i % 1000 === 500) {
            $name = 'Loaded' . intdiv($i, 1000);
            $made = new $name($i);
            $sum += $made->at;
            unset($made);
        }
    }
    return $sum + strlen($held->name);
}

/** An object with a destructor is alive during the loop. */
function kept(int $turns): int
{
    $held = new Noted('kept');
    $sum = rarely($turns);
    for ($i = 0; $i < $turns; $i++) {
        $sum += strlen($held->name) + strlen(pick($i % 2 + 20000));
    }
    return $sum;
}

/** Leaves with an iterator, a reference and a call around it. */
function among(array $rows, int &$seen): string
{
    $text = '';
    foreach ($rows as $key => $row) {
        $seen++;
        $text = substr($text . $row, -20);
        if ($key === 700 || $key === 900) {
            $text .= pick($key);
        }
    }
    return $text;
}
function pick(int $key): string
{
    $class = "Picked$key";
    $made = new $class($key);
    return get_class($made);
}

/** Leaves in every turn, so it is left to the interpreter. */
function always(int $turns): int
{
    $sum = 0;
    for ($i = 0; $i < $turns; $i++) {
        $sum += eval('return $i;');
        $sum += loaded($i);
    }
    return $sum;
}
function loaded(int $i): int
{
    $class = "Every$i";
    return (new $class($i))->at;
}

/** An exception goes through the frames that were given back. */
function caught(int $turns): string
{
    $text = '';
    $i = 0;
    while ($i < $turns) {
        $i++;
        try {
            if ($i % 600 === 0) {
                throw new LogicException('at ' . pick($i + 10000));
            }
            $text = substr("$text$i", -9);
        } catch (LogicException $e) {
            $text .= $e->getMessage() . ' in line ' . $e->getLine() . ' of ' . $e->getTrace()[0]['function'];
            echo $text, "\n";
        }
    }
    return $text;
}

echo rarely(3000), "\n", kept(40), "\n";
$seen = 0;
echo among(range(1, 2000), $seen), " $seen\n";
echo always(60), "\n";
echo caught(2000), "\n";
