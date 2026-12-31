--TEST--
A loop that native code takes over from Tier 2 gives the same result at every number of rounds
--FILE--
<?php
// Tier 2 hands a running loop over to native code after 64 rounds and calls.
// Every number of rounds around that has to give the same result.
class Box {
    public int $n = 0;
    public function __construct(public string $name) {}
    public function add(int $x): int { return $x + 3; }
    public function step(): int { return ++$this->n; }
    public function __destruct() { echo "~", $this->name, " "; }
}
function one($x) { return $x + 1; }
function guard($x, $limit) { if ($x === $limit) throw new Exception("at $x"); return $x; }
function fill($n) { $list = []; for ($i = 0; $i < $n; $i++) { $list[] = $i * 2; } return $list; }
function text($n) { $s = ''; for ($i = 0; $i < $n; $i++) { $s .= $i % 10; } return $s; }
function overflow($n) { $a = []; $s = PHP_INT_MAX - $n + 5; for ($i = 0; $i < $n; $i++) { $s += 1; } return $s; }
function turns($n, $at) { $a = []; $s = 0; for ($i = 0; $i < $n; $i++) { $s += $i === $at ? "2.5" : 1; } return $s; }
function calls($n) { $a = [1]; $s = 0; for ($i = 0; $i < $n; $i++) { $s = one($s) + one($i) + one(1); } return $s + $a[0]; }
function method($n, Box $b) { $a = []; $s = 0; for ($i = 0; $i < $n; $i++) { $s += $b->add($i); } return $s; }
function state($n, Box $b) { $s = 0; for ($i = 0; $i < $n; $i++) { $s += $b->step(); } return $s; }
function throws($n, $limit) {
    $box = new Box("t$n"); $s = 0;
    for ($i = 0; $i < $n; $i++) { $s += guard($i, $limit); }
    return $s;
}
function boxes($n) { $last = null; for ($i = 0; $i < $n; $i++) { if ($i % 32 === 0) { $last = new Box("b$i"); } } return $i; }
function reference($n) { $a = []; $s = 0; $r = &$s; for ($i = 0; $i < $n; $i++) { $s += $i; if ($i === 65) { $r = 7; } } return $r; }
function walk(array $list) { $a = []; $s = 0; foreach ($list as $k => $v) { $s += $k * $v + one($v); } return $s; }
function changes(array $list) { $s = 0; foreach ($list as $i => $v) { $s += $v; if ($i === 64) { $list[] = 1000; } } return $s + count($list); }
function nested($n) { $s = 0; for ($i = 0; $i < 9; $i++) { for ($j = 0; $j < $n; $j++) { $s += $i * $j; } } return $s; }
function forever($n) { $i = 0; while (true) { if (++$i >= $n) { break; } if ($i & 1) { continue; } $i = one($i); } return $i; }
function counts($n) { for ($i = 0; $i < $n; $i++) { yield $i; } }
function generated($n) { $s = 0; foreach (counts($n) as $v) { $s += $v; } return $s; }

$box = new Box('main');
$sum = 0;
foreach ([0, 1, 2, 20, 30, ...range(18, 23), ...range(30, 34), ...range(60, 76), 127, 128, 129, 300, 70000] as $n) {
    $row = [
        $n, md5(serialize(fill($n))), md5(text($n)), overflow($n), turns($n, 63), turns($n, 64), turns($n, 70), calls($n),
        method($n, $box), state($n, $box), reference($n), walk(fill($n)), changes(range(0, $n)), nested(min($n, 300)), forever($n), generated($n),
    ];
    foreach ($row as &$value) { $value = json_encode($value); }
    unset($value);
    echo $n < 60 || $n > 76 ? implode(' ', $row) : $n . ' ' . md5(implode(' ', $row)), "\n";
}
foreach (range(60, 72) as $limit) {
    try { throws(100, $limit); } catch (Exception $e) { echo $e->getMessage(), ' line ', $e->getTrace()[0]['line'], ' ', $e->getTrace()[1]['function'], "\n"; }
}
echo throws(66, 200), "\n", boxes(100), "\n";
--EXPECT--
0 "40cd750bba9870f18aada2478b24840a" "d41d8cd98f00b204e9800998ecf8427e" 9.223372036854776e+18 0 0 0 1 0 0 0 0 1 0 1 0
1 "087886d6bcd311a92de967591304e9d8" "cfcd208495d565ef66e7dff9f98764da" 9.223372036854776e+18 1 1 1 5 3 1 0 1 3 0 1 0
2 "937363df564f8ebc7c66462d04a97023" "96a3be3cf272e017046d1b2674a52bd3" 9.223372036854776e+18 2 2 2 10 7 5 1 6 6 36 2 1
20 "9de9cae4dfe81088736676a36cc7b723" "be497c2168e374f414a351c49379c01a" 9.223372036854776e+18 20 20 20 271 250 270 190 5340 231 6840 20 190
30 "5dfd79ee1412a173311aa13c9bbdc0f1" "4f7223ebadee9fb57b6796570d60638f" 9.223372036854776e+18 30 30 30 556 525 1155 435 18010 496 15660 30 435
18 "bb1a7a078e952a0186edaf66400c51de" "d02ebde979264c79e141559fc9f6b65c" 9.223372036854776e+18 18 18 18 226 207 1125 153 3894 190 5508 18 153
19 "a27812bbf5fbe96c5110fef3e5543f70" "b61fd0bcc895bb16c784558934586d97" 9.223372036854776e+18 19 19 19 248 228 1539 171 4579 210 6156 20 171
20 "9de9cae4dfe81088736676a36cc7b723" "be497c2168e374f414a351c49379c01a" 9.223372036854776e+18 20 20 20 271 250 2010 190 5340 231 6840 20 190
21 "1067b80fd9442a214f57d2090f5fdd94" "eaf9acee4b07a9986ce13edadd72ffcc" 9.223372036854776e+18 21 21 21 295 273 2541 210 6181 253 7560 22 210
22 "e5c01b34b7b438b2d656fed0fc7e36b7" "8b50575826e6ab4102f1335396b29bba" 9.223372036854776e+18 22 22 22 320 297 3135 231 7106 276 8316 22 231
23 "f80058aa9a996386c0cbd83dd1831f1b" "dbdf3116a6627638bff94877f31e56af" 9.223372036854776e+18 23 23 23 346 322 3795 253 8119 300 9108 24 253
30 "5dfd79ee1412a173311aa13c9bbdc0f1" "4f7223ebadee9fb57b6796570d60638f" 9.223372036854776e+18 30 30 30 556 525 5745 435 18010 496 15660 30 435
31 "25b8b120fc870f6089e1ebb9b9b3aaf0" "274f173711cb1d36f5ce2d4d48ac2350" 9.223372036854776e+18 31 31 31 590 558 6882 465 19871 528 16740 32 465
32 "e02c255f0533005f767acefc921042c5" "298bf0197a05149e366b6bb61835a1c1" 9.223372036854776e+18 32 32 32 625 592 8112 496 21856 561 17856 32 496
33 "01ad6a3d93e1471b8c91874a1b7b3c69" "cf09b5cb769d068e70d248ac7e013ac9" 9.223372036854776e+18 33 33 33 661 627 9438 528 23969 595 19008 34 528
34 "56366d035eecb5cb9e34676a8b171577" "c448e84be268303d169b20280f82bc8b" 9.223372036854776e+18 34 34 34 698 663 10863 561 26214 630 20196 34 561
60 de60abdf5b54601d55af02b5fdeb00c1
61 cb502b38263e48f5cf4dea57cc37e801
62 0c59339dbf9dd72f01aca8acf8eb5a08
63 d7e4e679f1b9db097b32034c12a1a324
64 b9d5cf7bacf396baed9b5be9e284f3f3
65 0499d22c2ea638746bea2ebc2ac1674f
66 2617704ee674c2364a82bc247f859eb5
67 1d01c83ab5ad51b330bbe3be7683bcd2
68 96119791ec389cfd06d75c56f9638c34
69 d08f4241f52c58f508d47c1d191e36b8
70 8a1e589ba8850dd9b43cb000e575d982
71 09bfeddeba4ab141d24e66e1d60e7548
72 5d2690bb3d9989d8f7fc59df040a36e9
73 dca21e9fe873a467c6ac0f63454a24b9
74 1722e0d88b6610e0463b0f3c23947e8c
75 bff0ef837c031f6c867b590fcde1d851
76 1e1f573fbdb5d50473ebcb8c1aa8b612
127 "4d3cd601cef1f845900f6cc7658cf187" "21e222f8c8b8ab9030e89a4534a7f5e9" 9.223372036854776e+18 128.5 128.5 128.5 8510 8382 197612 5863 1365631 8257 288036 128 8001
128 "4378ae472c2a893a18fc9797bebddae0" "1f7d0dad0e987e87a084268b8aaaf77b" 9.223372036854776e+18 129.5 129.5 129.5 8641 8512 215488 5990 1398144 8386 292608 128 8128
129 "421a34af2515141fb0b73822b556649d" "6bf03df9b5e44d6d8be380e612f3ac60" 9.223372036854776e+18 130.5 130.5 130.5 8773 8643 233748 6118 1431169 8516 297216 130 8256
300 "8951e751a98f4104a0818fd659d55d2f" "b60b5c6644c049e58f5c485578634c1f" 9.223372036854776e+18 301.5 301.5 301.5 46051 45750 607950 42712 18000100 45452 1614600 300 44850
70000 "fb637f16d3f67725421760b2a48ad810" "f91a28da786c611817111cec85a66344" 9.223372036854776e+18 70001.5 70001.5 70001.5 2450245001 2450175000 2602355000 2449962862 228666666690000 2450105002 1614600 70000 2449965000
~t100 at 60 line 22 throws
~t100 at 61 line 22 throws
~t100 at 62 line 22 throws
~t100 at 63 line 22 throws
~t100 at 64 line 22 throws
~t100 at 65 line 22 throws
~t100 at 66 line 22 throws
~t100 at 67 line 22 throws
~t100 at 68 line 22 throws
~t100 at 69 line 22 throws
~t100 at 70 line 22 throws
~t100 at 71 line 22 throws
~t100 at 72 line 22 throws
~t66 2145
~b0 ~b32 ~b64 ~b96 100
~main 