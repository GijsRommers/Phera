<?php
// Exceptions through compiled frames: caught here, caught further out,
// rethrown, and with `finally`.

class NotFound extends RuntimeException {}
final class Conflict extends LogicException {
    public function __construct(string $message, public readonly int $at) { parent::__construct($message, 409); }
}

final class Store {
    private array $rows = ['a' => 1, 'b' => 2];
    public int $misses = 0;
    public function get(string $key): int {
        if (!isset($this->rows[$key])) { throw new NotFound("no $key"); }
        return $this->rows[$key];
    }
    public function getOr(string $key, int $default): int {
        try {
            return $this->get($key);
        } catch (NotFound $e) {
            $this->misses++;
            return $default;
        }
    }
    public function add(string $key, int $value): void {
        if (isset($this->rows[$key])) { throw new Conflict('twice ' . $key, $value); }
        $this->rows[$key] = $value;
    }
}

final class Guard {
    public function __construct(private string $name) { if ($name === 'bad') { throw new LogicException('bad guard'); } }
    public function __destruct() { echo '~', $this->name, ' '; }
}

function sum_of(Store $store, array $keys): int {
    $sum = 0;
    foreach ($keys as $key) {
        try { $sum += $store->get($key); }
        catch (NotFound) { $sum += 100; continue; }
        $sum += 1000;
    }
    return $sum;
}
function classify(Store $store, string $key, int $value): string {
    try {
        $store->add($key, $value);
        return 'added';
    } catch (NotFound $e) {
        return 'impossible';
    } catch (Conflict | TypeError $e) {
        return get_class($e) . ':' . $e->getMessage() . ':' . $e->getCode() . ':' . $e->at;
    }
}
function rethrow(Store $store): int {
    try { return $store->get('zzz'); }
    catch (NotFound $e) { throw new Conflict('wrapped ' . $e->getMessage(), 1); }
}
function cleanup(Store $store, string $key): string {
    $out = 'start ';
    try { $out .= $store->get($key); }
    finally { echo "[finally $key] "; }
    return $out;
}
function tidy(Store $store, string $key): int {
    try { return $store->get($key . ''); }
    finally { echo '[tidy ', $key, '] '; }
}
function both(Store $store, array $keys): string {
    $out = '';
    foreach ($keys as $key) {
        try { $out .= $store->get($key) . ','; }
        catch (NotFound $e) { $out .= $e->getMessage() . ','; if ($key === 'stop') { break; } }
        finally { $out .= 'f '; }
    }
    return $out;
}
function late_argument(Store $store, string $key): string {
    return implode('-', [strlen($key . '!'), $store->get($key), new_guard($key . '?')]);
}
function new_guard(string $name): string { new Guard($name); return $name; }
function unwinding(Store $store): int {
    $guard = new Guard('g1');
    $list = [new Guard('g2'), 'text'];
    return $store->get('nope') + count($list);
}
function construct_fails(string $name): string {
    try { $guard = new Guard($name); return 'made'; }
    catch (LogicException $e) { return $e->getMessage(); }
}
function nested(Store $store, int $depth): int {
    if ($depth === 0) { return $store->get('deep'); }
    return 1 + nested($store, $depth - 1);
}
function throws_value(bool $really): int {
    $text = 'kept';
    if ($really) { throw new NotFound($text . '!'); }
    return strlen($text);
}

function where(Throwable $e): string {
    $text = 'line ' . $e->getLine();
    foreach ($e->getTrace() as $call) { $text .= ' < ' . $call['function'] . ' ' . $call['line']; }
    return $text;
}

$store = new Store;
echo $store->getOr('a', 9), $store->getOr('q', 9), $store->misses, "\n";
echo sum_of($store, ['a', 'x', 'b', 'y']), "\n";
echo classify($store, 'c', 3), ' ', classify($store, 'c', 4), "\n";
try { rethrow($store); } catch (Conflict $e) { echo $e->getMessage(), $e->at, "\n"; }
echo cleanup($store, 'a'), "\n";
try { cleanup($store, 'q'); } catch (NotFound $e) { echo $e->getMessage(), "\n"; }
try { unwinding($store); } catch (NotFound $e) { echo $e->getMessage(), "\n"; }
echo tidy($store, 'b'), ' ', both($store, ['a', 'p', 'b', 'stop', 'a']), "\n";
try { tidy($store, 'w'); } catch (NotFound $e) { echo $e->getMessage(), "\n"; }
echo late_argument($store, 'a'), "\n";
try { late_argument($store, 'l'); } catch (NotFound $e) { echo $e->getMessage(), "\n"; }
echo construct_fails('bad'), ' ', construct_fails('good'), "\n";
try { nested($store, 5); } catch (NotFound $e) { echo $e->getMessage(), ' ', where($e), "\n"; }
try { rethrow($store); } catch (Conflict $e) { echo where($e), "\n"; }
echo throws_value(false);
try { throws_value(true); } catch (RuntimeException $e) { echo $e->getMessage(), "\n"; }
