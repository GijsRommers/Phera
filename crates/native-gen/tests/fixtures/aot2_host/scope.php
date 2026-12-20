<?php

// Functions that look at the variables or the arguments of their caller,
// and state that outlives a call.

function packed(int $a, string $b = 'b'): array
{
    $c = [$a];
    $unused = null;
    if ($a > 1) {
        $late = $b . $a;
    }

    return compact('a', 'b', ['c', ['unused']], 'late');
}

function defined_here(int $a, ...$rest): array
{
    $total = $a;
    foreach ($rest as $key => $value) {
        $total += $value;
    }
    unset($a);

    return get_defined_vars();
}

function passed(int $first, int $second = 10): array
{
    $first *= 2;

    return [func_num_args(), func_get_args(), $first, $second];
}

class Scope
{
    private int $number = 4;

    public function view(string $name): array
    {
        $data = ['name' => $name];
        $number = $this->number;

        return array_merge($data, compact('number', 'name'));
    }

    public static function vars(array $input): array
    {
        $kept = count($input);

        return array_keys(get_defined_vars());
    }

    public function callback(string $method, mixed ...$arguments): mixed
    {
        return call_user_func([$this, $method], ...$arguments);
    }

    public function callbacks(array $arguments): mixed
    {
        return call_user_func_array([$this, 'view'], $arguments);
    }

    public function closure(): array
    {
        return array_map(function (int $value): int {
            return $value + $this->number;
        }, [1, 2]);
    }
}

function counter(): int
{
    static $count = 0;

    return ++$count;
}

function table(string $key): ?string
{
    static $table = ['a' => 'first', 'b' => ['deep' => 'second']];

    if (! isset($table[$key])) {
        return null;
    }

    return is_array($table[$key]) ? $table[$key]['deep'] ?? 'none' : $table[$key];
}

function cached(string $key): string
{
    static $cache = [];
    if (isset($cache[$key])) {
        return 'hit ' . $cache[$key];
    }

    return $cache[$key] = strtoupper($key);
}

function raised(array $items): array
{
    foreach ($items as &$item) {
        $item++;
    }
    unset($item);
    $apply = function () use (&$items): void {
        $items[] = count($items);
    };
    $apply();
    $apply();

    return $items;
}

function shown(string $text): string
{
    ob_start();
    echo $text;
    print_r([$text]);

    return trim(ob_get_clean());
}

set_error_handler(function (int $level, string $message): bool {
    echo "[$level $message]\n";

    return true;
});

for ($i = 0; $i < 3; $i++) {
    echo json_encode([packed($i), packed(2, 'x')]), "\n";
    echo json_encode([defined_here(1), defined_here(1, 2, 3), defined_here(1, x: 5)]), "\n";
    echo json_encode([passed(1), passed(1, 2), passed(1, 2, 3)]), "\n";
    $scope = new Scope();
    echo json_encode([$scope->view('n'), Scope::vars([1]), $scope->callback('view', 'x'), $scope->callbacks(['name' => 'y'])]), "\n";
    echo json_encode($scope->closure()), "\n";
    echo counter(), counter(), table('a'), table('b'), json_encode(table('c')), cached('k'), cached("k$i"), "\n";
    echo json_encode(raised([1, 2])), shown("text $i"), "\n";
}

// A missing variable is reported at its own line, once.
function missing(): array
{
    $here = 1;

    return compact('here', 'gone');
}
echo json_encode(missing()), "\n";
