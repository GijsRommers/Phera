<?php
// A variable that can be a reference, next to values of which only a part
// of the type is known ("not null"). Those are values, not references.

class Changer
{
    public function __construct(public mixed &$kept)
    {
        $kept = 'changed';
    }
}

class Keeper
{
    public function __construct(public mixed $kept)
    {
    }
}

function tapped($value, $callback = null)
{
    if (is_null($callback)) {
        return new Changer($value);
    }
    $callback($value);

    return $value;
}

function kept($value, $callback = null)
{
    if (is_null($callback)) {
        return new Keeper($value);
    }
    $callback($value);

    return $value;
}

function place(array $trace, $value)
{
    if (str_contains($trace[0]['file'] ?? '', 'eval')) {
        return new Changer($value);
    }
    $file = $trace[0]['file'] ?? 'none';

    return $file . ':' . strlen($file) . ':' . $value;
}

function rounds(int $rounds): int
{
    $seen = 0;
    $callbacks = [
        function ($v) use (&$seen) { $seen += $v; },
        'intdiv_by_two',
        'change',
        [new Keeper(1), 'kept'],
    ];
    array_pop($callbacks);
    for ($i = 0; $i < $rounds; $i++) {
        foreach ($callbacks as $callback) {
            $seen += tapped($i, $callback) + kept($i, $callback);
        }
        $seen += strlen(place([['file' => "f$i"]], $i)) + strlen(place([[]], $i));
    }

    return $seen;
}

function intdiv_by_two($v)
{
    return $v / 2;
}

function change(&$v)
{
    $v += 10;
}

echo rounds(50), "\n";
$changed = tapped('x');
var_dump($changed);
$copy = &$changed->kept;
$copy = 'through';
echo $changed->kept, "\n";
var_dump(kept('x'), place([['file' => "eval()'d code"]], 5));
var_dump(tapped([1, 2], function (array &$v) { $v[] = 3; }));
