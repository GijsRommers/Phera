<?php
declare(strict_types=1);

class Settings {
    protected array $values = ['key' => 'base', 'zero' => 0, 'nil' => null];

    private function read(string $key): mixed {
        return $this->values[$key] ?? null;
    }
    protected function lookup(string $key): mixed {
        return $this->read($key);
    }
    public function get(string $key = 'key'): mixed {
        return $this->lookup($key);
    }
    public function enabled(string $key): bool {
        return is_string($this->get($key));
    }
    public static function label(): string { return self::forward(); }
    protected static function forward(): string { return static::tag(); }
    protected static function tag(): string { return static::class; }
}
class Derived extends Settings {
    private function read(string $key): mixed { return 'shadow'; }
    protected function lookup(string $key): mixed { return parent::lookup($key) ?? 'fallback'; }
    protected static function tag(): string { return 'derived ' . parent::tag(); }
}
class Third extends Derived {}

function inspectSettings(Settings $s): void {
    echo $s::label(), ' ', $s->get(), ' ';
    foreach (['key', 'zero', 'nil', 'missing'] as $key) {
        echo (int) $s->enabled($key);
    }
    echo "\n";
}
foreach ([new Settings, new Derived, new Settings, new Derived, new Third] as $s) {
    inspectSettings($s);
}
eval('class Late extends Third { protected static function tag(): string { return "late"; } }');
inspectSettings(new Late);
inspectSettings(new Settings);

try {
    (new Derived)->get(2);
} catch (TypeError $e) {
    echo $e->getMessage(), "\n";
}
eval('function weakRead($s) { return $s->get(2); }');
echo weakRead(new Derived), "\n";

class Access {
    public int $uninitialized;
    public int $hook { get { echo "hook\n"; return 3; } }
    public function outer(string $key): int { return $this->inner($key); }
    private function inner(string $key): int {
        if ($key === 'magic') return $this->missing();
        if ($key === 'hook') return $this->hook;
        return $this->uninitialized;
    }
    public function __call($name, $args) { echo "call $name\n"; return $this->ghost ?? 0; }
    public function __isset($name) { echo "isset $name\n"; return true; }
    public function __get($name) { echo "get $name\n"; return 5; }
}
$access = new Access;
foreach (['hook', 'magic', 'uninitialized', 'hook'] as $key) {
    try {
        echo $access->outer($key), "\n";
    } catch (Error $e) {
        echo $e->getMessage(), "\n";
    }
}

class Marker {
    public function __construct(private string $id) {}
    public function __destruct() { echo "drop $this->id\n"; }
    public function start() { return $this->forward(new Marker('arg')); }
    private function forward($arg) {
        $local = new Marker('local');
        return $this->fail();
    }
    private function fail() {
        echo implode(',', array_column(debug_backtrace(DEBUG_BACKTRACE_IGNORE_ARGS), 'function')), "\n";
        throw new Exception('boom');
    }
}
try {
    (new Marker('root'))->start();
} catch (Exception $e) {
    echo $e->getMessage(), "\n";
}
