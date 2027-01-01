<?php
// Strings that loops in native code pass on, compare, measure and convert.
// `crates/cli/tests/jit.rs` compares the output with PHP.
namespace App;

class Job {
    public string $state = 'new'; public $note = null; public ?string $owner = null; public int $ticks = 0;
    public function id($value) { return $value; }
    public function text(string $value): string { return $value; }
    public function mode(int $i, string $mode = 'plain'): string { return $i % 3 === 0 ? $mode : 'odd'; }
    public function move(string $state): static { $this->state = $state; $this->ticks++; return $this; }
    public function is(string $state): bool { return $this->state === $state; }
    public function size(string $value): int { return strlen($value); }
    public function strict(string $value, int $i): string { if ($i === 777) throw new \LogicException("$value at $i"); return $value; }
    public function whole(int $value): int { return $value; }
    public function named(): ?string { return $this->owner; }
}
class Token { public function __construct(public string $kind, public $value, public string $extra = 'none') {} public function is($kind) { return $this->kind === $kind; } }

// Made while the program runs, so that they are not the same as a constant.
function fresh(string $s): string { return strrev(strrev($s)); }

function lengths(int $n) { $job = new Job; $sum = 0; $own = fresh('a longer one'); for ($i = 0; $i < $n; $i++) { $sum += $job->size($i % 2 === 0 ? 'cache' : 'config') + strlen($own) + strlen(''); } return $sum; }
function same(int $n) { $job = new Job; $hits = [0, 0]; $a = 0; $b = 0; $own = fresh('GET'); $other = fresh('GEX'); for ($i = 0; $i < $n; $i++) { $m = $i % 3 === 0 ? 'GET' : ($i % 3 === 1 ? $own : $other); if ($job->id($m) === 'GET') $a++; if ($m !== $own) $b++; if ($m === null || $m === 1 || $m === false) $b += 1000; } return [$a, $b, $m]; }
function loose(int $n, string $x, string $y) { $job = new Job; $s = 0; for ($i = 0; $i < $n; $i++) { $z = $job->id($x); $s += ($z == $y ? 1 : 0) + ($z != $y ? 2 : 0) + ($z < $y ? 4 : 0) + ($z <= $y ? 8 : 0) + ($z > $y ? 16 : 0) + ($z >= $y ? 32 : 0); } return $s; }
function mixed_kinds(int $n, $x, $y) { $job = new Job; $s = 0; for ($i = 0; $i < $n; $i++) { $z = $job->id($x); $s += ($z == $y ? 1 : 0) + ($z < $y ? 2 : 0) + ($z === $y ? 4 : 0); } return $s; }
function truth(int $n, string $x) { $job = new Job; $s = 0; for ($i = 0; $i < $n; $i++) { $z = $job->id($x); if ($z) $s++; if (!$z) $s += 2; $s += (bool) $z ? 4 : 0; $s += $z == true ? 8 : 0; $s += false != $z ? 16 : 0; $s += $z && $i ? 32 : 0; } return $s; }
function casts(int $n, string $x) { $job = new Job; $s = 0; $t = ''; for ($i = 0; $i < $n; $i++) { $z = $job->id($x); $s ^= (int) $z; $s += 3; $t = (string) $z; } return [$s, $t]; }
function types(int $n) { $job = new Job; $s = 0; for ($i = 0; $i < $n; $i++) { $z = $job->id($i % 2 ? 'x' : 'y'); $s += is_string($z) ? 1 : 0; $s += is_int($z) ? 10 : 0; $s += is_null($z) ? 100 : 0; $s += is_scalar($z) ? 1000 : 0; } return $s; }
function states(int $n) { $job = new Job; $seen = 0; for ($i = 0; $i < $n; $i++) { if ($job->is('new')) $job->move('busy'); elseif ($job->is('busy')) $job->move('done'); else { $job->move('new'); $seen++; } } return [$job, $seen]; }
function swapped(int $n) { $job = new Job; $a = fresh('left'); $b = fresh('right'); for ($i = 0; $i < $n; $i++) { $t = $a; $a = $b; $b = $job->text($t); } $a .= '!'; $b .= '?'; return [$a, $b, $t]; }
// The only handle on a string goes, and the one that is left gets changed.
function last_one(int $n) { $job = new Job; $a = fresh('first'); $b = fresh('second'); for ($i = 0; $i < $n; $i++) { $a = $job->id($b); } $a .= '+'; $a[0] = 'S'; return [$a, $b]; }
function kept_by(int $n) { $job = new Job; $job->note = fresh('note'); $copy = null; for ($i = 0; $i < $n; $i++) { $copy = $job->note; $job->note = $job->text($copy); } $copy[0] = 'N'; return [$copy, $job]; }
function maybe(int $n) { $job = new Job; $s = 0; for ($i = 0; $i < $n; $i++) { $s += strlen($job->named() ?? 'fallback'); if ($i === 600) $job->owner = fresh('me'); } return [$s, $job]; }
function turns(int $n) { $job = new Job; $x = null; $s = 0; for ($i = 0; $i < $n; $i++) { if ($job->id($x) === null) $s++; $x = $i % 400 === 399 ? null : ($i % 400 === 200 ? $i : 'text'); } return [$s, $x]; }
function modes(int $n) { $job = new Job; $s = 0; for ($i = 0; $i < $n; $i++) { $m = $job->mode($i); $s += match ($m) { 'plain' => 1, 'odd' => 10, default => 100 }; switch ($job->mode($i, 'own')) { case 'plain': $s += 1000; break; case 'own': $s += 10000; break; default: $s += 3; } } return [$s, $m]; }
function thrown(int $n) { $job = new Job; $last = fresh('before'); $own = fresh('own'); try { for ($i = 0; $i < $n; $i++) { $last = $job->strict($i % 2 ? $own : 'constant', $i); } } catch (\LogicException $e) { return [$last, $i, $e->getMessage()]; } return $last; }
function tokens(int $n) { $s = 0; $token = null; $own = fresh('name'); for ($i = 0; $i < $n; $i++) { $token = new Token($i % 2 ? $own : 'number', $i); if ($token->is('name')) $s++; } return [$s, $token]; }
function carried(int $n) { $s = 0; $token = new Token(fresh('start'), 0, fresh('more')); for ($i = 0; $i < $n; $i++) { if ($token->is('start')) $s++; $next = new Token('next', $token->value + 1); $token = $next; } return [$s, $token]; }
function broken(int $n) { $job = new Job; $x = fresh('value'); for ($i = 0; $i < $n; $i++) { $y = $job->text($x); if ($i === $n - 3) { $x = 'cut'; break; } $z = $y; } return [$x, $y, $z, $i]; }
function coerced(int $n) { $job = new Job; $s = 0; for ($i = 0; $i < $n; $i++) { $s += strlen($job->text($i)); } return $s; }
function unset_one(int $n) { $job = new Job; $s = 0; for ($i = 0; $i < $n; $i++) { $x = 'set'; if (isset($x)) $s += strlen($job->text($x)); unset($x); if (isset($x)) $s += 1000; } return [$s, isset($x)]; }
// The way with a string comes first and cannot go on.
function ways(int $n) { $job = new Job; $s = 0; for ($i = 0; $i < $n; $i++) { $s += $job->whole($i % 300 === 299 ? '12' : $i); } return $s; }
function both_ways(int $n) { $job = new Job; $s = 0; for ($i = 0; $i < $n; $i++) { $x = $i % 300 === 299 ? '12' : $i; $s += $job->whole($x); $y = $i % 400 === 7 ? 'no' : 1.5; $s += $y === 'no' ? 1 : $y * 2; } return [$s, $x, $y]; }

// The guard of a call in a namespace keeps what it found the first time.
function bound(int $n) { $job = new Job; $s = 0; for ($i = 0; $i < $n; $i++) { $s += strlen($job->text('four')); } return $s; }
function not_yet(int $n, int $from) { $job = new Job; $s = 0; for ($i = 0; $i < $n; $i++) { $x = $job->text('four'); if ($i >= $from) { $s += strtolower($x) === 'four' ? 1 : 1000; $s += strlen($x); } } return $s; }
function later(int $n, int $from) { $job = new Job; $s = 0; for ($i = 0; $i < $n; $i++) { $x = $job->text('four'); if ($i >= $from) $s += strlen($x); } return $s; }

// Two files with the same constants in the same places, but for their text.
foreach (['First' => 'alpha', 'Second' => 'gamma'] as $file => $word) {
    eval("namespace App; final class $file { public int \$left = 0; public function word() { return '$word'; } public function pick(int \$i) { return \$i % 2 ? '$word' : 'other'; } }
        function across$file(int \$n, object \$from) { \$a = 0; \$b = ''; \$c = ''; for (\$i = 0; \$i < \$n; \$i++) { \$b = \$from->word(); if (\$b === '$word') \$a++; \$c = '$word'; if (\$from->pick(\$i) === \$c) \$a += 1000; } return [\$a, \$b, \$c]; }");
}

$numeric = ['1', '01', '1e0', ' 1', '1 ', '1x', '', '0', '0.0', 'abc', 'ABC', '10', '9', '-1', '1e1000', '2e1000', '9223372036854775808', '9223372036854775807'];
foreach ([300, 1000, 1500, 2000, 2501] as $n) {
    foreach (['lengths', 'same', 'types', 'states', 'swapped', 'last_one', 'kept_by', 'maybe', 'turns', 'modes', 'thrown', 'tokens', 'carried', 'broken', 'coerced', 'unset_one', 'ways', 'both_ways', 'bound'] as $name) {
        echo $name, ' ', $n, ' ', json_encode((__NAMESPACE__ . "\\$name")($n)), "\n";
    }
    echo json_encode([acrossFirst($n, new First), acrossSecond($n, new First), acrossFirst($n, new Second), later($n, 5000)]), "\n";
    foreach ($numeric as $x) echo json_encode([$x, truth($n, fresh($x)), casts($n, $x)]), "\n";
}
foreach ($numeric as $x) foreach ($numeric as $y) echo loose(200, $x, fresh($y)), ' ';
foreach ($numeric as $x) foreach ([null, true, false, 0, 1, 1.0, -1, 10.5] as $y) echo mixed_kinds(150, fresh($x), $y), mixed_kinds(150, $y, $x), ' ';
echo "\n", not_yet(1000, 5000), "\n";
eval('namespace App; function strlen($x) { return 1000000; }');
echo bound(1000), ' ', lengths(1000), ' ', not_yet(1000, 5000), ' ', not_yet(1000, 400), ' ', later(1000, 5000), ' ', later(1000, 400), "\n";
