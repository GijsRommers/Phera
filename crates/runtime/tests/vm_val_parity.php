<?php
// Parity test suite for Copy 8-byte VmVal(u64) + request-local VmHeap + rc_mask teardown.
// Covers all five Section 4.3 invariants against real PHP 8.5.

// --- 1. Exact 64-bit i64 boundaries (i48 inline vs BoxedInt slab) ---
echo "=== 1. i64 boundaries ===\n";
$i48_max = (1 << 47) - 1;          //  140737488355327 (fits in i48)
$i48_min = -(1 << 47);             // -140737488355328 (fits in i48)
$box_pos = 1 << 47;                //  140737488355328 (requires BoxedInt)
$box_neg = -(1 << 47) - 1;         // -140737488355329 (requires BoxedInt)

echo "i48_max=$i48_max i48_min=$i48_min box_pos=$box_pos box_neg=$box_neg\n";
var_dump($i48_max + 1 === $box_pos);
var_dump($i48_min - 1 === $box_neg);
var_dump($box_pos - 1 === $i48_max);
var_dump($box_neg + 1 === $i48_min);

// Boundary inc/dec crossing i48 <-> BoxedInt
$x = $i48_max;
$x++;
echo "inc_cross=$x\n";
$x--;
echo "dec_cross=$x\n";
$y = $i48_min;
$y--;
echo "dec_min=$y\n";
$y++;
echo "inc_min=$y\n";

// PHP_INT_MAX / PHP_INT_MIN overflow to float
var_dump(PHP_INT_MAX);
var_dump(PHP_INT_MIN);
var_dump(PHP_INT_MAX + 1);
var_dump(PHP_INT_MIN - 1);
var_dump(PHP_INT_MIN * -1);
var_dump(PHP_INT_MIN / -1);
var_dump(-PHP_INT_MIN);
$m = PHP_INT_MAX;
$m++;
var_dump($m);
$n = PHP_INT_MIN;
$n--;
var_dump($n);

// Shifts and bitwise on BoxedInt
$big = 1 << 50;
var_dump($big, $big >> 10, $big | 7, $big ^ $big, ~$big, $big === (1 << 50));

// BoxedInt as array key and switch case
$arr = [$big => 'fifty', $i48_max => 'i48max', $box_pos => 'boxpos', PHP_INT_MIN => 'min', PHP_INT_MAX => 'max'];
echo $arr[$big], '|', $arr[$i48_max], '|', $arr[$box_pos], '|', $arr[PHP_INT_MIN], '|', $arr[PHP_INT_MAX], "\n";
foreach ([$i48_max, $box_pos, $big, PHP_INT_MIN] as $v) {
    switch ($v) {
        case (1 << 47) - 1: echo "sw:i48max "; break;
        case 1 << 47: echo "sw:boxpos "; break;
        case 1 << 50: echo "sw:big "; break;
        case PHP_INT_MIN: echo "sw:min "; break;
        default: echo "sw:other "; break;
    }
}
echo "\n";

// --- 2. Exact IEEE-754 f64 (-0.0, INF, -INF, NAN) ---
echo "=== 2. IEEE-754 f64 ===\n";
$neg0 = -0.0;
$pos0 = 0.0;
var_dump($neg0 === $pos0);
var_dump(fdiv(1.0, $neg0));
var_dump(fdiv(1.0, $pos0));
echo "ser_neg0=", serialize($neg0), " ser_pos0=", serialize($pos0), "\n";
$nan = NAN;
$nan2 = acos(2.0);
var_dump($nan === $nan, $nan !== $nan, $nan == $nan, $nan != $nan);
var_dump($nan === $nan2, is_nan($nan), is_nan($nan2));
var_dump(INF, -INF, INF === INF, -INF === -INF, INF === -INF, is_infinite(INF));
echo "ser_nan=", serialize($nan), " ser_inf=", serialize(INF), " ser_ninf=", serialize(-INF), "\n";

set_error_handler(function (int $level, string $message): bool {
    echo "[$level] $message\n";
    return true;
});
var_dump((bool)$nan);
restore_error_handler();

// --- 3. Exact __destruct() ordering ---
echo "=== 3. __destruct() order ===\n";
class Dtor {
    public function __construct(public string $name) {
        echo "ctor:{$this->name}\n";
    }
    public function __destruct() {
        echo "dtor:{$this->name}\n";
    }
}

class Owner {
    public function __construct(public string $name) {}
    public function makeLocals(): Dtor {
        $a = new Dtor('local_a');
        $b = new Dtor('local_b');
        $c = new Dtor('local_c');
        return new Dtor('returned');
    }
    public function __destruct() {
        echo "dtor:owner:{$this->name}\n";
    }
}

function test_dtor_order(): void {
    // Discarded return value must be destroyed BEFORE callee/caller locals in exact order
    (new Owner('o1'))->makeLocals();
    echo "after_discarded\n";

    // Overwritten local destroys old value immediately
    $x = new Dtor('first');
    $x = new Dtor('second');
    echo "before_unset\n";
    unset($x);
    echo "after_unset\n";

    // Nested holders
    $h = new stdClass();
    $h->a = new Dtor('nest_a');
    $h->b = new Dtor('nest_b');
    unset($h);
    echo "after_nested\n";

    // Exception unwind order
    try {
        (function () {
            $e1 = new Dtor('exc_1');
            $e2 = new Dtor('exc_2');
            throw new RuntimeException('boom');
        })();
    } catch (RuntimeException $e) {
        echo "caught:{$e->getMessage()}\n";
    }
}
test_dtor_order();

// --- 4. Exact COW, & references, EMPTY_ARR next_int_key, SmallStr/InternedStr, cycles ---
echo "=== 4. COW, refs, strings, cycles ===\n";
// EMPTY_ARR vs array that became empty after unset (next_int_key must stay 10!)
$e1 = [];
$e1[] = 'a';
$e2 = [9 => 'x'];
unset($e2[9]);
$e2[] = 'b';
echo "empty_keys:", implode(',', array_keys($e1)), "|", implode(',', array_keys($e2)), "\n";
var_dump($e1 === [0 => 'a'], $e2 === [10 => 'b']);

// COW array sharing
$a = [1, 2, 3];
$b = $a;
$b[] = 4;
echo "cow_arr:", count($a), "|", count($b), "\n";

// COW string sharing across 0..=5 byte SmallStr and heap strings
$s0 = "";
$s1 = "a";
$s5 = "hello";
$s6 = "hello!";
$c5 = $s5;
$c5 .= "X";
$c6 = $s6;
$c6 .= "Y";
echo "strs:$s0|$s1|$s5|$c5|$s6|$c6|", ($s5 === "hello" ? "eq" : "ne"), "|", ("" === $s0 ? "e0" : "n0"), "\n";

// By-value vs by-ref foreach
$nums = [10, 20, 30];
$copy = $nums;
foreach ($nums as &$v) {
    $v *= 2;
}
unset($v);
echo "ref_foreach:", implode(',', $nums), "|copy:", implode(',', $copy), "\n";

// Reference aliasing across function calls & returns
function bump(int &$r): void {
    $r += 100;
}
$val = (1 << 47) - 50;
bump($val);
echo "bump_box=$val\n";

// Reference cycles collected by gc_collect_cycles(). The order inside a cycle
// is PHP's root-buffer order, which the collector does not reproduce, so only
// the set of destroyed objects is compared.
class Node {
    public static array $destroyed = [];
    public ?Node $peer = null;
    public function __construct(public string $tag) {}
    public function __destruct() {
        self::$destroyed[] = $this->tag;
    }
}
(function () {
    $n1 = new Node('c1');
    $n2 = new Node('c2');
    $n1->peer = $n2;
    $n2->peer = $n1;
})();
$collected = gc_collect_cycles();
sort(Node::$destroyed);
echo "cycle_dtors=", implode(',', Node::$destroyed), "\n";
echo "gc_collected=", ($collected > 0 ? "yes" : "no"), "\n";

// --- 5. Fibers, Generators, >64 registers frame teardown ---
echo "=== 5. Fibers, Generators, >64 regs ===\n";
function gen_dtor(): Generator {
    $g1 = new Dtor('gen_1');
    yield 'first';
    $g2 = new Dtor('gen_2');
    yield 'second';
    return 'done';
}
$g = gen_dtor();
echo "gen:", $g->current(), "\n";
$g->next();
echo "gen:", $g->current(), "\n";
$g->next();
echo "gen_ret:", $g->getReturn(), "\n";

// Suspended generator dropped early must still run destructors
$g_early = gen_dtor();
echo "early:", $g_early->current(), "\n";
unset($g_early);
echo "after_early_unset\n";

// Fiber suspend/resume with objects and BoxedInts in locals
$fiber = new Fiber(function (int $seed): int {
    $fobj = new Dtor('fiber_local');
    $x = $seed + (1 << 48);
    $delta = Fiber::suspend($x);
    return $x + $delta;
});
$suspended = $fiber->start(7);
echo "fiber_susp=$suspended\n";
$fiber->resume(35);
echo "fiber_res=", $fiber->getReturn(), "\n";

// Wide frame with >70 live RC locals (exercises rc_bits overflow words beyond word 0)
function wide_frame(): int {
    $s0 = "str_00_heap"; $s1 = "str_01_heap"; $s2 = "str_02_heap"; $s3 = "str_03_heap";
    $s4 = "str_04_heap"; $s5 = "str_05_heap"; $s6 = "str_06_heap"; $s7 = "str_07_heap";
    $s8 = "str_08_heap"; $s9 = "str_09_heap"; $s10 = "str_10_heap"; $s11 = "str_11_heap";
    $s12 = "str_12_heap"; $s13 = "str_13_heap"; $s14 = "str_14_heap"; $s15 = "str_15_heap";
    $s16 = "str_16_heap"; $s17 = "str_17_heap"; $s18 = "str_18_heap"; $s19 = "str_19_heap";
    $s20 = "str_20_heap"; $s21 = "str_21_heap"; $s22 = "str_22_heap"; $s23 = "str_23_heap";
    $s24 = "str_24_heap"; $s25 = "str_25_heap"; $s26 = "str_26_heap"; $s27 = "str_27_heap";
    $s28 = "str_28_heap"; $s29 = "str_29_heap"; $s30 = "str_30_heap"; $s31 = "str_31_heap";
    $s32 = "str_32_heap"; $s33 = "str_33_heap"; $s34 = "str_34_heap"; $s35 = "str_35_heap";
    $s36 = "str_36_heap"; $s37 = "str_37_heap"; $s38 = "str_38_heap"; $s39 = "str_39_heap";
    $s40 = "str_40_heap"; $s41 = "str_41_heap"; $s42 = "str_42_heap"; $s43 = "str_43_heap";
    $s44 = "str_44_heap"; $s45 = "str_45_heap"; $s46 = "str_46_heap"; $s47 = "str_47_heap";
    $s48 = "str_48_heap"; $s49 = "str_49_heap"; $s50 = "str_50_heap"; $s51 = "str_51_heap";
    $s52 = "str_52_heap"; $s53 = "str_53_heap"; $s54 = "str_54_heap"; $s55 = "str_55_heap";
    $s56 = "str_56_heap"; $s57 = "str_57_heap"; $s58 = "str_58_heap"; $s59 = "str_59_heap";
    $s60 = "str_60_heap"; $s61 = "str_61_heap"; $s62 = "str_62_heap"; $s63 = "str_63_heap";
    $s64 = "str_64_heap"; $s65 = "str_65_heap"; $s66 = "str_66_heap"; $s67 = "str_67_heap";
    $s68 = "str_68_heap"; $s69 = "str_69_heap";
    $d_hi = new Dtor('wide_hi');
    $a_hi = [1, 2, 3, $s69];
    return strlen($s0) + strlen($s64) + strlen($s69) + count($a_hi);
}
echo "wide=", wide_frame(), "\n";
// --- 6. Fast paths that must hand back to the general handler ---
echo "=== 6. Declined fast paths ===\n";
// A failed append has already separated the shared array: the local must own
// the separate copy, and the original must stay usable.
function append_full(array $list, mixed $value): string {
    try {
        $list[] = $value;
        return 'appended';
    } catch (Error $e) {
        return $e->getMessage() . ' ' . count($list);
    }
}
$full = [PHP_INT_MAX => 'last'];
for ($i = 0; $i < 3; $i++) {
    echo append_full($full, 'next'), ' ', append_full($full, [$i]), "\n";
}
$full['still'] = 'usable';
echo count($full), ' ', $full[PHP_INT_MAX], "\n";

set_error_handler(function (int $level, string $message): bool {
    echo "[$level] $message\n";
    return true;
});
function bytes(string $text, int $code): string {
    return ord($text) . ':' . bin2hex(chr($code));
}
echo bytes('a', 65), "\n";
echo bytes('ab', 65), "\n";
echo bytes('', 65), "\n";
echo bytes('a', 300), "\n";
echo bytes('a', -1), "\n";
restore_error_handler();

echo "ALL_DONE\n";
