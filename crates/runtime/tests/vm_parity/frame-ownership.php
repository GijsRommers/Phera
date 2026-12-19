<?php
// Counted arguments, optional parameters, variadics and captured values
// occupy different prefixes of the register window on successive calls.
class Marker {
    public function __construct(public string $name) {}
    public function __destruct() { echo "drop ", $this->name, "\n"; }
}

function collect($first = null, $second = null, ...$rest) {
    $local = new Marker('local');
    $local = 0;
    return count($rest);
}

$captured = new Marker('captured');
$call = function ($arg = null, ...$rest) use ($captured) {
    echo $captured->name, " ", count($rest), "\n";
    return 17;
};
unset($captured);
echo collect(), "\n";
echo collect(new Marker('first')), "\n";
echo collect(null, null, new Marker('extra')), "\n";
echo $call(), "\n";
echo $call(null, new Marker('tail')), "\n";
unset($call);
echo "done\n";

// The first and last objects share a mask bit. The middle one must still
// be destroyed between them. The second call reuses the same register window.
function wide($allocate) {
    $first = new Marker('wide first');
    $middle = new Marker('wide middle');
    if ($allocate) {
        $a01 = $a02 = $a03 = $a04 = $a05 = $a06 = $a07 = $a08 =
        $a09 = $a10 = $a11 = $a12 = $a13 = $a14 = $a15 = $a16 =
        $a17 = $a18 = $a19 = $a20 = $a21 = $a22 = $a23 = $a24 =
        $a25 = $a26 = $a27 = $a28 = $a29 = $a30 = $a31 = $a32 =
        $a33 = $a34 = $a35 = $a36 = $a37 = $a38 = $a39 = $a40 =
        $a41 = $a42 = $a43 = $a44 = $a45 = $a46 = $a47 = $a48 =
        $a49 = $a50 = $a51 = $a52 = $a53 = $a54 = $a55 = $a56 =
        $a57 = $a58 = $a59 = $a60 = $a61 = $a62 = 1;
        $last = new Marker('wide last');
    }
}
wide(true);
wide(false);
