<?php
// `json_encode(f())` in a namespace: a guard for the name `json_encode` comes
// before `f()`. The step that makes the call covers both, and what waits for
// the result is the call. A callee that leaves or throws runs once.
namespace App;

final class Due
{
    public function __construct(private string $name) {}
    public function __destruct() { echo '~', $this->name, ' '; }
}

function act(int $how): array
{
    echo 'act', $how, '@', debug_backtrace()[0]['line'], ' ';
    if ($how === 1) {
        // Compiled code does not go on while this object is there.
        $due = new Due('act');
    } elseif ($how === 2) {
        throw new \LogicException('act');
    }
    return [$how];
}

function looping(int $how): array
{
    $sum = 0;
    for ($i = 0; $i < 300; $i++) {
        if ($i === 150 && $how === 1) {
            $due = new Due('loop');
        } elseif ($i === 151 && $how === 2) {
            throw new \LogicException('loop');
        }
        $sum += $i;
    }
    echo 'looped ';
    return [$sum];
}

class Made
{
    public array $list = [3, 1, 2];
    public int $copies = 0;
    public function __construct(public int $how = 0, bool $acts = true) { if ($acts) { act($how); } }
    public function method(int $how): array { return act($how); }
    public static function fixed(int $how): array { return act($how); }
    public function __get(string $name): array { echo $name, ' '; return act($this->how); }
    public function __isset(string $name): bool { echo $name, '? '; return act($this->how) !== []; }
    public function __call(string $name, array $arguments): array { echo $name, ' '; return act($arguments[0]); }
    public static function __callStatic(string $name, array $arguments): array { echo $name, ' '; return act($arguments[0]); }
    public function __clone() { $this->copies++; act($this->how); }
    public function __toString(): string { return 'made' . act($this->how)[0]; }
    public function __invoke(int $how): array { return act($how); }

    public function own(int $how): string { return json_encode($this->method($how)); }
    public function parts(int $how): string { return json_encode(self::fixed($how)) . strlen(serialize(static::fixed($how))); }
    public function read(): string { return json_encode($this->nothing); }
    public function copy(): string { return json_encode(clone $this); }
    public function text(): string { return strrev($this) . strtoupper((string) $this) . strlen("$this!"); }
    public function push(int $how): string { return array_push($this->list, ...$this->method($how)) . json_encode($this->list); }
    public function sorted(int $how): string
    {
        return json_encode(usort($this->list, fn ($a, $b) => act($how) === [] ? 0 : $a <=> $b)) . implode($this->list);
    }
}

function direct(int $how): string { return json_encode(act($how)); }
function lines(int $how): string
{
    return json_encode(
        array_values(
            act($how)
        )
    );
}
function two(int $how): string { return json_encode(array_merge(act($how), act(0), act($how))); }
function inner(int $how): string { return json_encode(count(array_keys(act($how)))); }
function loops(int $how): string { return json_encode(looping($how)); }
function method(Made $made, int $how): string { return json_encode($made->method($how)); }
function named(Made $made, string $name, int $how): string { return json_encode($made->$name($how)); }
function missing(Made $made, int $how): string { return json_encode($made->nowhere($how)); }
function fixed(int $how): string { return json_encode(Made::fixed($how)) . json_encode(Made::nowhere($how)); }
function called($callee, int $how): string { return json_encode($callee($how)); }
function made(int $how): string { return json_encode(new Made($how)); }
function copied(Made $made): string { return json_encode(clone $made); }
function read(Made $made): string { return json_encode($made->nothing); }
function asked(Made $made): string { return json_encode($made->nothing ?? act(0)) . json_encode(isset($made->nothing)); }
function text(Made $made): string { return strrev((string) $made) . strtoupper('a' . $made) . strlen("$made!" . $made); }
function mapped(int $how): string { return json_encode(array_map(fn ($how) => act($how), [$how, 0])); }
function passed(int $how): string { return json_encode(\call_user_func('App\looping', $how)); }
function matched(int $how): string { return preg_match('/\d/', json_encode(act($how)), $found) . json_encode($found); }
function pushed(int $how): string { $list = [1]; return array_push($list, act($how)) . json_encode($list); }
function caught(int $how): string
{
    try {
        return json_encode(act($how)) . json_encode(looping($how));
    } catch (\LogicException $e) {
        return $e->getMessage() . json_encode(act(0));
    }
}
function around(int $how): string
{
    $text = '';
    for ($i = 0; $i < 3; $i++) {
        $text .= json_encode(act($i === 1 ? $how : 0)) . json_encode(looping($i === 2 ? $how : 0));
    }
    return $text;
}

function show(\Closure $run): void
{
    try {
        echo $run();
    } catch (\LogicException $e) {
        echo $e->getMessage();
        foreach ($e->getTrace() as $frame) {
            echo ' ', $frame['class'] ?? '', $frame['function'], ':', $frame['line'] ?? '-';
        }
    }
    echo "\n";
}

function all(int $how): void
{
    $made = fn (): Made => new Made($how, false);
    foreach (['direct', 'lines', 'two', 'inner', 'loops', 'fixed', 'made', 'mapped', 'passed', 'matched', 'pushed', 'caught', 'around'] as $name) {
        echo $name, ' ';
        show(fn () => ('App\\' . $name)($how));
    }
    foreach (['own', 'parts', 'read', 'copy', 'text', 'push', 'sorted'] as $name) {
        echo $name, ' ';
        show(fn () => $made()->$name($how));
    }
    foreach (['copied', 'read', 'asked', 'text'] as $name) {
        echo $name, ' ';
        show(fn () => ('App\\' . $name)($made()));
    }
    foreach (['method', 'missing'] as $name) {
        echo $name, ' ';
        show(fn () => ('App\\' . $name)($made(), $how));
    }
    show(fn () => named($made(), 'method', $how));
    show(fn () => named($made(), 'nowhere', $how));
    foreach (['App\act', 'App\Made::fixed', $made(), fn (int $how) => act($how), $made()->method(...)] as $callee) {
        show(fn () => called($callee, $how));
    }
}

foreach ([0, 1, 0, 2, 1, 2, 0] as $how) {
    all($how);
}

// Both names are looked up before `$make()` runs, and PHP keeps what it found.
function kept(\Closure $make): string { return ucfirst(strrev($make())); }
for ($i = 0; $i < 3; $i++) {
    echo kept(function () use ($i): string {
        if ($i === 1) {
            eval('namespace App; function strrev($s) { return "mine"; } function ucfirst($s) { return "own"; }');
        }
        return 'abc';
    }), ' ';
}
echo "\n";
