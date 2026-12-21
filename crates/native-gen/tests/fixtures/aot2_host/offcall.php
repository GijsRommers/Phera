<?php
// A body that leaves on every call is switched off after a few dozen
// leaves. Its compiled callers still call it directly: from then on it runs
// in the interpreter, called through the runtime, with the traces, argument
// counts, results and exceptions PHP shows.
function names(array $frames): string {
    $names = [];
    foreach ($frames as $frame) {
        $name = $frame['function'] ?? '?';
        $name = str_starts_with($name, '{closure') ? 'closure' : $name;
        $class = isset($frame['class']) ? $frame['class'] . $frame['type'] : '';
        $names[] = $class . $name . ':' . ($frame['line'] ?? '-') . '(' . count($frame['args'] ?? []) . ')';
    }
    return implode(" ", $names);
}

function shout(string $word): string {
    $f = 'strtoupper';
    return $f($word);
}

// Walking an object leaves the body, every time.
function walk($table, string $key, string $suffix = "!") {
    $loud = shout($key);
    $found = "-";
    foreach ($table as $name => $value) {
        if ($name === $key) {
            $found = $value;
        }
    }
    $where = $key === "z" ? "<" . names(debug_backtrace()) . ">" : "";
    return $loud . "=" . $found . $suffix . func_num_args() . $where;
}

function caller($table, int $rounds) {
    $length = 0;
    $last = "";
    for ($i = 0; $i < $rounds; $i++) {
        $last = walk($table, "a");
        $length += strlen($last);
    }
    return $length . " " . $last . " " . walk($table, "z", "?");
}
$object = (object) ["a" => 1, "b" => 2];
echo caller($object, 300), "\n";
echo caller(["a" => 3], 3), "\n";

// A static method, and an exception from the switched-off callee into a
// compiled catch.
class Box {
    public static function pick($table, string $key) {
        shout($key);
        foreach ($table as $name => $value) {
            if ($name === $key) {
                return $value;
            }
        }
        throw new RuntimeException("no $key");
    }

    public static function many($table, int $rounds) {
        $sum = 0;
        for ($i = 0; $i < $rounds; $i++) {
            $sum += static::pick($table, "b");
        }
        try {
            static::pick($table, "q");
        } catch (RuntimeException $e) {
            $sum .= ":" . $e->getMessage() . ":" . $e->getLine() . ":" . names($e->getTrace());
        }
        return $sum;
    }
}
class Crate extends Box {}
echo Box::many($object, 200), "\n";
echo Crate::many($object, 2), "\n";

// A destructor that becomes due in the switched-off callee runs before its
// caller goes on.
class Noisy {
    public function __construct(public string $name) {}
    public function __destruct() {
        echo "drop {$this->name}\n";
    }
}
function release($table, string $name) {
    $kept = new Noisy($name);
    foreach ($table as $value) {
        $kept = $value;
    }
    return $name;
}
function releases($table) {
    $out = [];
    for ($i = 0; $i < 70; $i++) {
        $out[] = release($table, "n$i");
    }
    echo "after\n";
    return count($out);
}
echo releases((object) ["x" => 1]), "\n";

// `call_user_func` from compiled code resolves its callable in the scope of
// the caller, and the callee sees the caller in its trace.
class Base {
    private function secret(int $x): string {
        return "secret$x:" . names(debug_backtrace());
    }

    protected static function shared(int $x): string {
        return static::class . " shared$x";
    }

    public function viaUser(int $x): string {
        return call_user_func([$this, 'secret'], $x) . " | "
            . call_user_func([static::class, 'shared'], $x) . " | "
            . call_user_func_array([$this, 'secret'], [$x + 1]) . " | "
            . call_user_func_array([static::class, 'shared'], ['x' => $x + 2]);
    }
}
class Leaf extends Base {}
$leaf = new Leaf();
for ($i = 0; $i < 3; $i++) {
    echo $leaf->viaUser($i), "\n";
}

function guarded(callable $callback) {
    try {
        return call_user_func($callback, 5);
    } catch (LogicException $e) {
        return "caught " . $e->getMessage() . " " . names($e->getTrace());
    }
}
echo guarded(fn ($n) => $n * 2), "\n";
echo guarded(function ($n) {
    throw new LogicException("inside $n");
}), "\n";
echo guarded('strval'), "\n";
echo guarded([new Leaf(), 'viaUser']), "\n";
