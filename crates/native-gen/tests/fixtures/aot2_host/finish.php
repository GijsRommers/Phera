<?php
// A compiled body that leaves ends in the interpreter where it left. Its
// compiled caller goes on with the result: traces, argument counts,
// exceptions and destructors all see what PHP shows.
function names(array $frames): string {
    $names = [];
    foreach ($frames as $frame) {
        $name = $frame['function'] ?? '?';
        $name = str_starts_with($name, '{closure') ? 'closure' : $name;
        $names[] = $name . ':' . ($frame['line'] ?? '-') . '(' . count($frame['args'] ?? []) . ')';
    }
    return implode(" ", $names);
}

function shout(string $word): string {
    $f = 'strtoupper';
    return $f($word);
}

// The slow call makes every caller announce itself. Walking an object
// leaves the body; walking an array does not.
function lookup($table, string $key, string $suffix = "!") {
    $loud = shout($key);
    $found = "-";
    foreach ($table as $name => $value) {
        if ($name === $key) {
            $found = $value;
        }
    }
    $where = is_object($table) ? "<" . names(debug_backtrace()) . ">" : "";
    return $loud . "=" . $found . $suffix . func_num_args() . $where;
}

function caller($table, array $keys) {
    $out = [];
    foreach ($keys as $key) {
        $out[] = lookup($table, $key);
        $out[] = lookup($table, $key, "?");
    }
    return implode(",", $out);
}
echo caller(["a" => 1, "b" => 2], ["a", "b"]), "\n";
echo caller((object) ["a" => 1, "b" => 2], ["a", "b"]), "\n";

// An exception from the interpreted rest of a body reaches a compiled catch.
// (Building one runs its constructor, which only the outer interpreter
// starts: it comes from the caller.)
function check($row, string $key, LogicException $error) {
    shout($key);
    $value = "";
    foreach ($row as $name => $item) {
        if ($name === $key) {
            $value = $item;
        }
    }
    if ($value === "") {
        throw $error;
    }
    return $value;
}
function guarded($row, string $key, LogicException $error) {
    try {
        return check($row, $key, $error);
    } catch (LogicException $e) {
        $trace = array_map(fn ($frame) => $frame['function'] . ':' . $frame['line'], $e->getTrace());
        return $e->getMessage() . " @" . $e->getLine() . " " . implode(" ", $trace);
    } finally {
        echo "guarded ", $key, "\n";
    }
}
$error = new LogicException("empty");
var_dump(guarded((object) ["k" => "v"], "k", $error), guarded((object) ["q" => ""], "q", $error));

// Locals of the body that left are released when it returns, before the
// caller's.
class Noisy {
    function __construct(public string $name) {}
    function __destruct() { echo "drop ", $this->name, "\n"; }
}
function holder($row, string $key) {
    shout($key);
    $mine = new Noisy("inner-$key");
    $value = null;
    foreach ($row as $name => $item) {
        if ($name === $key) {
            $value = $item;
        }
    }
    echo "after ", $key, "\n";
    return $value;
}
function outer($row) {
    $keep = new Noisy("outer");
    $a = holder($row, "k");
    $b = holder($row, "l");
    echo "outer done\n";
    return [$a, $b];
}
var_dump(outer((object) ["k" => 1, "l" => 2]));
echo "dropped all\n";

// Static and instance frames keep their class and `$this`.
class Base {
    static function make($row, string $key) {
        shout($key);
        $value = 0;
        foreach ($row as $name => $item) {
            $value += $name === $key ? $item : 0;
        }
        return static::class . ":" . $value . ":" . names(debug_backtrace());
    }
}
class Child extends Base {
    static function run($row, string $key) { return static::make($row, $key); }
}
$row = (object) ["a" => 1, "q" => 2];
echo Child::run($row, "a"), " ", Child::run($row, "q"), "\n";

class Shelf {
    function __construct(private $items) {}
    function get(string $key) {
        shout($key);
        $value = 0;
        foreach ($this->items as $name => $item) {
            $value += $name === $key ? $item : 0;
        }
        return $value . "/" . get_class($this) . "/" . count(debug_backtrace());
    }
    function both() { return $this->get("a") . " " . $this->get("b"); }
}
echo (new Shelf((object) ["a" => 3, "b" => 4]))->both(), "\n";

// A body that leaves this often is judged; the results stay the same.
$total = 0;
for ($i = 0; $i < 300; $i++) {
    $table = $i % 3 ? ["a" => 1, "zz" => 2] : (object) ["a" => 1, "zz" => 2];
    $total += strlen(caller($table, ["a", "zz"]));
}
echo $total, "\n";

// Casting a `Label` runs PHP code, which only the outer interpreter starts:
// the callers hand over their frames as before.
class Label {
    function __construct(public string $text) {}
    function __toString(): string {
        return $this->text . "<" . names(debug_backtrace()) . ">";
    }
}
function spell(array $row, string $key) {
    shout($key);
    return (string) $row[$key];
}
function speller(array $row) {
    return spell($row, "a") . spell($row, "b");
}
for ($i = 0; $i < 100; $i++) {
    $last = speller(["a" => $i, "b" => new Label("b")]);
}
echo $last, "\n";

// So does a warning, whose handler runs first.
$warnings = 0;
set_error_handler(function ($severity, $message, $file, $line) use (&$warnings) {
    if (++$warnings <= 3) {
        echo "warning: ", $message, " at ", $line, " via ", names(debug_backtrace()), "\n";
    }
    return true;
});
function missing(array $row, string $key) {
    shout($key);
    $value = $row[$key];
    return var_export($value, true);
}
function asker(array $row) {
    return missing($row, "a") . missing($row, "b");
}
for ($i = 0; $i < 100; $i++) {
    $last = asker(["a" => $i]);
}
echo $last, " ", $warnings, "\n";
restore_error_handler();
