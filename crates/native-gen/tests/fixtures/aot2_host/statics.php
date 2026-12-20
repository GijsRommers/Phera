<?php
// Static variables a function also writes: compiled code reads a copy and
// leaves at the first write. The interpreter then has the variable itself,
// also when the body left for another reason.

function counts() {
    static $calls = 0;
    echo 'before ', $calls, "\n";
    $calls++;
    echo 'after ', $calls, "\n";
}
counts(); counts(); counts();

function remembers($key) {
    static $cache = [];
    if (isset($cache[$key])) {
        return "hit $cache[$key]";
    }
    return $cache[$key] = strtoupper($key);
}
foreach (['a', 'b', 'a', 'b', 'c', 'c'] as $key) {
    echo remembers($key), "\n";
}

function table() {
    static $units = null;
    $units ??= ['y' => 'year', 'm' => 'month'];
    return $units;
}
echo count(table()), table()['y'], table()['m'], "\n";

// Another way out between the binding and the write.
function leaves(bool $write) {
    static $seen = 0;
    global $other;
    $other = $seen;
    if ($write) {
        $seen = $seen + 10;
    }
    return $seen;
}
echo leaves(false), leaves(true), leaves(false), leaves(true), ' ', $other, "\n";

// Only assigned, so nothing else needs the old value.
function assigns($value) {
    static $last = 'none';
    if ($value === null) {
        return $last;
    }
    $last = 'fixed';
    return 'set';
}
echo assigns(null), assigns(1), assigns(null), "\n";

// A call in between changes the variable.
function nested($depth) {
    static $sum = 0;
    if ($depth > 0) {
        nested($depth - 1);
        $now = $sum;
        $sum += $depth;
        return "$now $sum";
    }
    $sum = 100;
    return (string) $sum;
}
echo nested(3), ' ', nested(1), "\n";

// The local is an ordinary variable before, and in every round.
function both() {
    $a = 'own';
    echo $a;
    static $a = 10;
    echo $a;
    $a++;
    for ($i = 0; $i < 2; $i++) {
        static $round = 0;
        $round += 2;
        echo ' ', $round;
    }
    echo "\n";
}
both(); both();

function gone() {
    static $value = 1;
    $value++;
    unset($value);
    $set = isset($value) ? 'set' : 'unset';
    $value = 'local';
    return "$set $value";
}
echo gone(), gone(), "\n";

function &shared() {
    static $slot = [];
    return $slot;
}
$slot = &shared();
$slot[] = 'pushed';
echo count(shared()), "\n";

class Keeper {
    public static function next($step = 1) {
        static $at = 5;
        if ($step === 0) {
            return $at;
        }
        return $at += $step;
    }
}
echo Keeper::next(), Keeper::next(0), Keeper::next(3), Keeper::next(0), "\n";

// Joined constants are one string; what reads them cannot tell.
interface Pattern {
    const WORD = '[a-z]+';
    const DIGITS = '\d+';
}
class Matcher implements Pattern {
    const WORD = '[A-Z]+';
    public function words($text) {
        return preg_match('/^' . Pattern::WORD . '$/', $text) . preg_match('/^' . Pattern::WORD . '-' . Pattern::DIGITS . '$/', $text);
    }
    public function grow($tail) {
        $text = 'start ' . Pattern::WORD;
        $copy = $text;
        $text .= $tail;
        return "$text|$copy";
    }
    public function missing() {
        return 'a' . Pattern::ABSENT . 'b';
    }
}
$matcher = new Matcher;
foreach (['abc', 'abc-12', 'ABC'] as $text) {
    echo $matcher->words($text), ' ', $matcher->grow($text), "\n";
}
for ($i = 0; $i < 2; $i++) {
    try {
        $matcher->missing();
    } catch (Error $e) {
        echo $e->getMessage(), "\n";
    }
}
