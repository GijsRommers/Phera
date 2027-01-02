<?php
// Arrays, array writes, isset, CoW, references, destructors and array-element
// property reads in native loops. `crates/cli/tests/jit.rs` compares output
// with PHP 8.5 with PHERA_JIT=0 and PHERA_JIT=1.

class Item {
    public int $key = 0;
    public float $weight = 0.0;
    public string $tag = 'a';
    public bool $active = true;
    public ?int $opt = null;
}

class OtherItem {
    public string $pad = 'x';
    public int $key = 999;
}

class MagicItem {
    public function __get(string $name): int { return 777; }
}

class TypedItem {
    public int $key;
}

class Loud {
    public function __construct(public int $id) {}
    public function __destruct() { echo "dtor:{$this->id}\n"; }
}

class Repo {
    public array $items = [
        'app' => ['name' => 'demo', 'debug' => false, 'port' => 8080],
        'cache' => ['store' => 'array'],
        'empty' => [],
    ];
    public array $bindings = ['cache' => 'ArrayStore', 'config' => 'Repository', '0' => 'Zero', '05' => 'LeadZero'];
    public array $instances = ['cache' => 'ArrayStore@C', 'nullkey' => null];

    public function has(string $id): bool {
        return isset($this->instances[$id]) || isset($this->bindings[$id]);
    }

    public function get(string $group, string $key, $default = null) {
        return $this->items[$group][$key] ?? $default;
    }

    public function enabled(string $group): bool {
        return isset($this->items[$group]) && !empty($this->items[$group]);
    }
}

function fresh(string $s): string { return strrev(strrev($s)); }

// 1. Packed int reads, writes, compound assign, inc/dec, PHP_INT_MIN, overflow.
function packed_ops(int $n): array {
    $a = [];
    $b = [];
    for ($i = 0; $i < $n; $i++) {
        $a[$i] = ($i === 10) ? PHP_INT_MIN : ($i * 3 - 5);
        $b[$i] = $i % 11;
    }
    $sum = 0;
    for ($i = 0; $i < $n; $i++) {
        $sum += ($a[$i] === PHP_INT_MIN) ? 1 : ($a[$i] & 255);
    }
    for ($i = 0; $i < $n; $i++) {
        if ($i !== 10) {
            $a[$i] += $b[$i];
        }
    }
    $incSum = 0;
    for ($i = 0; $i < $n; $i++) {
        if ($i !== 10) {
            $incSum += $b[$i]++;
        }
    }
    // Overflow on += and ++ must deopt cleanly and promote to float.
    $ov = array_fill(0, 120, 1);
    $ov[90] = PHP_INT_MAX;
    for ($i = 0; $i < 120; $i++) {
        $ov[$i] += 2;
    }
    $ov2 = array_fill(0, 120, 1);
    $ov2[95] = PHP_INT_MAX;
    for ($i = 0; $i < 120; $i++) {
        $ov2[$i]++;
    }
    return [$sum, $incSum, $a[0], $a[10] === PHP_INT_MIN, $a[$n - 1], $b[$n - 1], is_float($ov[90]), is_float($ov2[95])];
}

// 2. Read-after-write DP and sieve-style overwrites.
function dp_and_sieve(int $n): array {
    $dp = [1, 1];
    for ($i = 2; $i < $n; $i++) {
        $dp[$i] = ($dp[$i - 1] + $dp[$i - 2]) % 1000003;
    }
    $flags = range(0, $n);
    for ($k = 4; $k <= $n; $k += 2) {
        $flags[$k] = 0;
    }
    $zeros = 0;
    for ($i = 0; $i <= $n; $i++) {
        if ($flags[$i] === 0) $zeros++;
    }
    return [$dp[$n - 1], $zeros, count($dp)];
}

// 3. Copy-on-write aliasing: shared arrays, reading alias while writing, empty array.
function cow_aliasing(int $n): array {
    $orig = [];
    for ($i = 0; $i < $n; $i++) $orig[$i] = $i + 10;
    $snap = $orig;
    for ($i = 0; $i < $n; $i++) {
        $orig[$i] = $snap[$i] * 2;
    }
    // Shared array where write is never taken must remain untouched.
    $untouched = $snap;
    $copy = $untouched;
    for ($i = 0; $i < $n; $i++) {
        if ($i > $n) $untouched[$i] = -1;
    }
    // Appending to shared EMPTY_ARRAY and shared non-empty array.
    $e1 = [];
    $e2 = $e1;
    for ($i = 0; $i < $n; $i++) {
        $e1[] = $i;
    }
    $ne1 = [1, 2, 3];
    $ne2 = $ne1;
    for ($i = 0; $i < $n; $i++) {
        $ne1[] = $i + 100;
    }
    // Copying mutated array inside the loop must preserve per-iteration snapshots.
    $m = [0, 0, 0];
    $snaps = [];
    for ($i = 0; $i < 80; $i++) {
        $prev = $m;
        $m[0] = $i + 1;
        if ($i === 75) $snaps = $prev;
    }
    return [$orig[0], $orig[$n - 1], $snap[0], $snap[$n - 1], $copy[0], count($e1), count($e2), count($ne1), count($ne2), $snaps[0], $m[0]];
}

// 4. String keys, numeric string coercion, bool keys, isset, ??, empty, 2D arrays & property arrays.
function string_and_prop_arrays(int $n): array {
    $repo = new Repo();
    $map = ['0' => 10, '-1' => 20, '05' => 30, '9223372036854775808' => 40, 'a' => 50, 'nullv' => null];
    $k0 = fresh('0');
    $km1 = fresh('-1');
    $k05 = fresh('05');
    $kbig = fresh('9223372036854775808');
    $hits = 0;
    $len = 0;
    for ($i = 0; $i < $n; $i++) {
        $hits += $repo->has('cache') ? 1 : 0;
        $hits += $repo->has('missing') ? 10 : 0;
        $hits += $repo->has('nullkey') ? 100 : 0;
        $hits += $repo->enabled('cache') ? 1 : 0;
        $hits += $repo->enabled('empty') ? 10 : 0;
        $hits += $repo->enabled('nope') ? 100 : 0;
        $len += strlen($repo->get('app', 'name', 'none'));
        $len += strlen((string) ($repo->get('app', 'missing') ?? 'fallback'));
        $hits += !$repo->get('app', 'debug') ? 1 : 0;
        $hits += $map[$k0] + $map[0] + $map[$km1] + $map[-1] + $map[$k05] + $map[$kbig];
        $hits += isset($map[false]) ? 1 : 0;
        $hits += isset($map[5]) ? 1000 : 0;
        $hits += isset($map['nullv']) ? 1000 : 0;
        $hits += $map['missing'] ?? 3;
    }
    // 2D integer matrix multiply (like Zend/bench.php mmult).
    $s = 12;
    $m1 = [];
    $m2 = [];
    for ($i = 0; $i < $s; $i++) {
        for ($j = 0; $j < $s; $j++) {
            $m1[$i][$j] = $i * $s + $j + 1;
            $m2[$i][$j] = ($i + $j) % 5;
        }
    }
    $matSum = 0;
    for ($r = 0; $r < 5; $r++) {
        for ($i = 0; $i < $s; $i++) {
            for ($j = 0; $j < $s; $j++) {
                $x = 0;
                for ($k = 0; $k < $s; $k++) {
                    $x += $m1[$i][$k] * $m2[$k][$j];
                }
                $matSum += $x;
            }
        }
    }
    return [$hits, $len, $matSum];
}

// 5. Object-array merge sort & element property reads (all scalar/string types + edge bails).
function object_sort_and_props(int $n): array {
    $items = [];
    for ($i = 0; $i < $n; $i++) {
        $it = new Item();
        $it->key = ($n - $i) % 97;
        $it->weight = $i * 0.5;
        $it->tag = ($i % 2 === 0) ? 'even' : 'odd';
        $it->active = ($i % 3 === 0);
        $it->opt = null;
        $items[] = $it;
    }
    $sorted = [];
    $left = 0;
    $mid = intdiv($n, 2);
    $right = $mid;
    $end = $n;
    while ($left < $mid || $right < $end) {
        if ($right >= $end || ($left < $mid && $items[$left]->key <= $items[$right]->key)) {
            $sorted[] = $items[$left++];
        } else {
            $sorted[] = $items[$right++];
        }
    }
    $wsum = 0.0;
    $tlen = 0;
    $act = 0;
    $nulls = 0;
    for ($i = 0; $i < $n; $i++) {
        $wsum += $sorted[$i]->weight;
        $tlen += strlen($sorted[$i]->tag);
        if ($sorted[$i]->active) $act++;
        if ($sorted[$i]->opt === null) $nulls++;
    }
    // Heterogeneous class, magic __get, and uninitialized typed property must bail cleanly.
    $mix = [];
    for ($i = 0; $i < 120; $i++) {
        $it = new Item();
        $it->key = $i;
        $mix[] = $it;
    }
    $mix[80] = new OtherItem();
    $mix[90] = new MagicItem();
    $mixSum = 0;
    for ($i = 0; $i < 120; $i++) {
        $mixSum += $mix[$i]->key;
    }
    $typed = [];
    for ($i = 0; $i < 120; $i++) {
        $t = new TypedItem();
        if ($i !== 85) $t->key = $i;
        $typed[] = $t;
    }
    $caught = 'none';
    $typedSum = 0;
    try {
        for ($i = 0; $i < 120; $i++) {
            $typedSum += $typed[$i]->key;
        }
    } catch (Error $e) {
        $caught = get_class($e) . ':' . $i;
    }
    return [count($sorted), $sorted[0]->key, $sorted[$n - 1]->key, $wsum, $tlen, $act, $nulls, $mixSum, $typedSum, $caught];
}

// 6. References inside arrays & destructor ordering on overwrite.
function refs_and_dtors(): array {
    $ref = 500;
    $arr = array_fill(0, 120, 1);
    $arr[80] = &$ref;
    $sum = 0;
    for ($i = 0; $i < 120; $i++) {
        $sum += $arr[$i];
    }
    for ($i = 0; $i < 120; $i++) {
        $arr[$i] = $i * 10;
    }
    // Overwriting unique vs shared destructor objects in exact order.
    $keep = new Loud(200);
    $objs = array_fill(0, 120, 0);
    $objs[70] = new Loud(100);
    $objs[80] = $keep;
    $objs[90] = new Loud(300);
    for ($i = 0; $i < 120; $i++) {
        if ($i === 70 || $i === 80 || $i === 90) echo "at:$i\n";
        $objs[$i] = $i;
    }
    echo "after-loop\n";
    unset($keep);
    echo "after-unset\n";
    return [$sum, $ref, $arr[80]];
}

// 7. Saturated PHP_INT_MAX append key must throw exact Error.
function saturated_append(): string {
    $a = [PHP_INT_MAX - 80 => 1];
    try {
        for ($i = 0; $i < 100; $i++) {
            $a[] = $i;
        }
        return 'ok';
    } catch (Error $e) {
        return get_class($e) . ':' . count($a) . ':' . $i;
    }
}

echo json_encode(packed_ops(200)), "\n";
echo json_encode(dp_and_sieve(200)), "\n";
echo json_encode(cow_aliasing(200)), "\n";
echo json_encode(string_and_prop_arrays(200)), "\n";
echo json_encode(object_sort_and_props(200)), "\n";
echo json_encode(refs_and_dtors()), "\n";
echo saturated_append(), "\n";

// Long enough to cross several VM budgets, even without an early offer.
// The alias must still see the initial array.
function array_transfer(array $source, int $n): array {
    $out = $source;
    $snapshot = $out;
    for ($i = 0; $i < $n; ++$i) {
        $key = $i & 255;
        $out[$key] = $source[$key] + $i;
    }
    return [$out[0], $out[17], $out[255], $snapshot[17]];
}

function array_presence(array $a, int $n): int {
    $hits = 0;
    for ($i = 0; $i < $n; ++$i) {
        if (isset($a[$i & 7])) $hits++;
    }
    return $hits;
}

function array_properties(array $items, int $n): int {
    $sum = 0;
    for ($i = 0; $i < $n; ++$i) {
        $sum += $items[$i & 1]->key;
    }
    return $sum;
}

function array_string_keys(string $key, int $n): array {
    $map = ['05' => 17, 5 => 31];
    $sum = 0;
    for ($i = 0; $i < $n; ++$i) {
        $map[$key] = $i;
        $sum += $map[$key];
    }
    return [$sum, $map[5], $map['05']];
}

// Both paths name the same object. The next read must see the write.
function array_property_alias(Item $item, int $n): int {
    $items = [$item];
    $sum = 0;
    for ($i = 0; $i < $n; ++$i) {
        $item->key = $i;
        $sum += $items[0]->key;
    }
    return $sum;
}

// A read failure between two writes must neither lose nor repeat the first.
function array_resume(array $source, int $n): array {
    $out = [0, 0];
    for ($i = 0; $i < $n; ++$i) {
        $out[0] += 1;
        $out[1] += $source[$i];
    }
    return $out;
}

class HookItem {
    public int $key { get { echo "hook\n"; return 41; } }
}

$n = 150000;
echo json_encode(array_transfer(range(0, 255), $n)), "\n";
echo array_presence([null, false, 0, '', null, 'a'], $n), "\n";
$first = new Item();
$first->key = 13;
$second = new Item();
$second->key = 29;
echo array_properties([$first, $second], $n), "\n";
echo array_properties([new OtherItem(), new OtherItem()], $n), "\n";
echo array_properties([$first, new HookItem()], 2), "\n";
echo array_property_alias($first, $n), "\n";
echo json_encode(array_string_keys(fresh('05'), $n)), "\n";
echo json_encode(array_string_keys(fresh('5'), $n)), "\n";

$source = array_fill(0, $n, 1);
unset($source[140000]);
$source[143000] = 2.5;
set_error_handler(function ($severity, $message) {
    echo $message, ' in ', debug_backtrace(DEBUG_BACKTRACE_IGNORE_ARGS)[1]['function'], "\n";
    echo array_presence([1, 2], 12), "\n";
    return true;
});
echo json_encode(array_resume($source, $n)), "\n";
restore_error_handler();
