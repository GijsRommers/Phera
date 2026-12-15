<?php
// Strings, arrays, regular expressions and native calls, in a namespace as
// framework code is.
namespace App;

final class Router {
    private array $routes = [];
    private array $hits = ['total' => 0];
    public function add(string $pattern, string $name): void { $this->routes[] = [$pattern, $name]; }
    public function match(string $path): string {
        $this->hits['total'] += 1;
        foreach ($this->routes as [$pattern, $name]) {
            if (preg_match($pattern, $path, $m)) {
                $this->hits[$name] = ($this->hits[$name] ?? 0) + 1;
                return $name . '(' . ($m[1] ?? '') . ')';
            }
        }
        return 'none';
    }
    public function hits(): array { return $this->hits; }
}

function last_digits(array $texts): string {
    $out = '';
    foreach ($texts as $text) {
        if (preg_match('/([0-9]+)$/', $text, $found) === 1) { $out .= $found[1] . ';'; }
    }
    return $out;
}
function table(int $rows, int $columns): array {
    $table = [];
    for ($r = 0; $r < $rows; $r++) {
        for ($c = 0; $c < $columns; $c++) { $table[$r][$c] = $r * $c; }
        $table[$r]['name'] = 'row' . $r;
    }
    return $table;
}
function flatten(array $table): string {
    $parts = [];
    foreach ($table as $index => $row) {
        foreach ($row as $key => $value) { $parts[] = "$index.$key=$value"; }
    }
    return implode(' ', $parts);
}
function shout(string $text, int $times): string { return str_repeat(strtoupper($text), $times) . strlen($text); }
function words(string $a, ?string $b, $c): string { return $a . ($b ?? 'null') . ($c ?: 'falsy'); }
function kind($x): string {
    if (is_int($x)) { return 'int'; }
    if (is_string($x)) { return $x === '' ? 'empty' : 'string'; }
    if (is_array($x)) { return 'array' . count($x); }
    if ($x === null) { return 'null'; }
    return $x instanceof Router ? 'router' : 'other';
}
function shared(array $list): array { $copy = $list; $copy[] = 4; unset($copy[0]); return [$list, $copy]; }
function starts(string $text, string ...$prefixes): bool {
    foreach ($prefixes as $prefix) { if (str_starts_with($text, $prefix)) { return true; } }
    return false;
}
function compare($a, $b): string {
    return ($a == $b ? 'eq ' : 'ne ') . ($a < $b ? 'lt ' : 'ge ') . ($a === $b ? 'same' : 'differ');
}

function show($value): string {
    if (is_array($value)) {
        $parts = [];
        foreach ($value as $key => $element) { $parts[] = $key . ':' . show($element); }
        return '[' . implode(' ', $parts) . ']';
    }
    if ($value === null) { return 'null'; }
    if (is_bool($value)) { return $value ? 'true' : 'false'; }
    if (is_float($value)) { return 'float ' . $value; }
    return is_string($value) ? "'" . $value . "'" : (string) $value;
}

$router = new Router;
$router->add('#^/users/([0-9]+)$#', 'user');
$router->add('#^/about#', 'about');
echo $router->match('/users/42'), $router->match('/about'), $router->match('/x'), $router->match('/users/7'), "\n";
echo show($router->hits()), "\n";
echo last_digits(['a12', 'b', 'c7']), "\n";
echo flatten(table(2, 3)), "\n";
echo shout('abc', 2), ' ', words('a', null, 0), ' ', words('a', 'b', 'c'), "\n";
echo kind(1), kind(''), kind('x'), kind([1, 2]), kind(null), kind($router), kind(1.5), "\n";
echo show(shared([1, 2, 3])), "\n";
echo show(starts('hello', 'x', 'he')), show(starts('hello')), "\n";
echo compare(1, '1'), ', ', compare('abc', 'abd'), ', ', compare(2.5, 2), "\n";
