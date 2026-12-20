<?php
// Wave 2C coverage: leaf getters with branches, static property element
// writes, and CheckReturn before a finally. Each form also has a way the
// compiled code must decline, and the interpreter then does it exactly.

namespace Wave2C;

class Repository {
    protected array $items = ['a' => 1, 'b' => null];
    protected $untyped;

    protected function has(string $key): bool {
        return isset($this->items[$key]);
    }

    public function get(string $key, $default = null) {
        return $this->items[$key] ?? $default;
    }

    public function untyped() {
        return $this->untyped;
    }

    public function describe(string $key): string {
        if ($this->has($key)) {
            return "has $key";
        }
        return "lacks $key";
    }
}

class Grammar {
    public function getDateFormat() {
        return 'Y-m-d H:i:s';
    }
}

class Connection {
    protected $queryGrammar;

    public function __construct() {
        $this->queryGrammar = new Grammar();
    }

    public function getQueryGrammar() {
        return $this->queryGrammar;
    }

    public function grammarClass(): string {
        return get_class($this->getQueryGrammar());
    }
}

class Factory {
    protected static $currentClock = null;
    protected static $cache = [];

    public static function getCurrentClock() {
        return self::$currentClock;
    }

    public static function remember(string $key, $value) {
        if (isset(self::$cache[$key])) {
            return self::$cache[$key];
        }
        return self::$cache[$key] = $value;
    }

    public static function bump(string $key): int {
        return self::$cache[$key] = (self::$cache[$key] ?? 0) + 1;
    }
}

function withFinally(int $x): int {
    try {
        return $x + 1;
    } finally {
        echo "[finally $x] ";
    }
}

function widenToFloat(int $x): float {
    try {
        return $x;
    } finally {
        echo "[widen $x] ";
    }
}

function coercive(string $x): int {
    try {
        return $x;
    } finally {
        echo "[coerce $x] ";
    }
}

function uncoercible($x): int {
    try {
        return $x;
    } finally {
        echo '[uncoercible] ';
    }
}

$repo = new Repository();
echo $repo->describe('a'), "\n";
echo $repo->describe('zz'), "\n";
var_dump($repo->get('a'), $repo->get('b', 'def'), $repo->get('zz', 'def'));
var_dump($repo->untyped());

$conn = new Connection();
echo $conn->grammarClass(), "\n";
$grammar = $conn->getQueryGrammar();
echo $grammar->getDateFormat(), "\n";

var_dump(Factory::getCurrentClock());
echo Factory::remember('k', 'first'), "\n";
echo Factory::remember('k', 'second'), "\n";
echo Factory::bump('n'), Factory::bump('n'), Factory::bump('m'), "\n";

echo withFinally(41), "\n";
var_dump(widenToFloat(3));
var_dump(coercive('42'));
try {
    uncoercible([1]);
} catch (TypeError $e) {
    echo 'TypeError: ', $e->getMessage(), "\n";
}
