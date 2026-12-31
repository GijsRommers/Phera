<?php
declare(strict_types=1);

class Registry {
    public array $values = [7 => [1], '07' => 'padded', 'null' => null, 'false' => false];
    public array $other = ['07' => 'different'];
    public array $aliases = ['a' => 'b', 'b' => 'end', 'null' => null];
    public array $loaded = [];
    public function pick($key, $default = null) {
        return \array_key_exists($key, $this->values) ? $this->values[$key] : $default;
    }
    public function differentProperty($key, $default = null) {
        return \array_key_exists($key, $this->values) ? $this->other[$key] : $default;
    }
    public function differentKey($key, $default = null) {
        return \array_key_exists($key, $this->values) ? $this->values[$default] : $default;
    }
    public function canonical($key) {
        $seen = [];
        while (isset($this->aliases[$key])) {
            if (isset($seen[$key])) throw new LogicException("cycle $key");
            $seen[$key] = true;
            $key = $this->aliases[$key];
        }
        return $key;
    }
    public function has(string $key): bool { return isset($this->values[$key]); }
    public function ensure($key) {
        if ($this->has($key) && !isset($this->loaded[$key])) {
            $this->load($key);
        }
    }
    public function load($key) {
        echo "load $key\n";
        $this->loaded[$key] = true;
    }
}
class DerivedRegistry extends Registry {
    public function has(string $key): bool {
        echo "override ", $this->pick('07'), "\n";
        throw new RuntimeException($key);
    }
}
class Marker {
    public function __construct(public string $name) {}
    public function __destruct() { echo "drop $this->name\n"; }
}
$r = new Registry();
for ($i = 0; $i < 160; ++$i) {
    $k = ['7', '07', 'null', 'false', 'missing'][$i % 5];
    $r->ensure($k);
    $row = [$r->pick($k, ['default']), $r->pick($k), $r->canonical($k),
        $r->differentProperty('07'), $r->differentKey('07', 'false')];
    if ($i >= 155) echo json_encode($row), "\n";
}
$x = $r->pick(7);
$x[] = 2;
var_dump($r->pick('7'), $x, $r->pick(default: 'no', key: 'null'));
$r->values['obj'] = new Marker('value');
$obj = $r->pick('obj', new Marker('default'));
var_dump($obj === $r->values['obj']);
unset($r->values['obj'], $obj);
echo "released\n";
$ref = 'first';
$r->values['ref'] =& $ref;
echo $r->pick('ref'), "\n";
$ref = null;
var_dump($r->pick('ref', true));
$r->ensure('ref');
$ref = false;
$r->ensure('ref');
echo $r->canonical('a'), "\n";
$r->aliases['end'] = 'a';
try { $r->canonical('a'); } catch (LogicException $e) { echo $e->getMessage(), "\n"; }
try { (new DerivedRegistry())->ensure('missing'); } catch (RuntimeException $e) {
    echo $e->getMessage(), " ", $e->getTrace()[0]['function'], " ", $e->getTrace()[1]['function'], "\n";
}
try { $r->ensure(42); } catch (TypeError $e) { echo "key type\n"; }
try { $r->pick([]); } catch (TypeError $e) { echo "invalid index\n"; }
set_error_handler(function ($level, $message) use ($r) {
    echo "$level $message ", $r->canonical('nested'), "\n";
    return true;
});
var_dump($r->differentProperty('false'));
restore_error_handler();
class MagicRegistry {
    public function __get($name) { echo "get $name\n"; return ['x' => 42]; }
    public function pick($key, $default = null) {
        return \array_key_exists($key, $this->values) ? $this->values[$key] : $default;
    }
}
$magic = new MagicRegistry();
for ($i = 0; $i < 20; ++$i) $magic->pick('x');
class HookRegistry {
    public int $reads = 0;
    public array $values { get { return ['x' => ++$this->reads]; } }
    public function pick($key, $default = null) {
        return \array_key_exists($key, $this->values) ? $this->values[$key] : $default;
    }
}
$hook = new HookRegistry();
for ($i = 0; $i < 40; ++$i) $answer = $hook->pick('x');
var_dump($answer, $hook->reads);
$lazy = (new ReflectionClass(Registry::class))->newLazyGhost(function ($registry) {
    echo "initialize\n";
    $registry->values = ['07' => 'after'];
});
var_dump($lazy->pick('07'), $lazy->pick('07'));
