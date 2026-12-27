--TEST--
A reference loop variable follows the live element and respects property constraints
--FILE--
<?php
class Holder {
    public int $n = 2;
    public static int $s = 5;
}
class Released {
    function __destruct() { echo "released\n"; }
}
function walk(Holder $h) {
    $items = ['a' => &$h->n, 'b' => 3, 'c' => &Holder::$s];
    $value = new Released;
    foreach ($items as $k => &$value) {
        echo "$k=$value\n";
        if ($k === 'a') {
            $first =& $value;
            unset($items['b']);
            $items['d'] = 7;
        }
        try { $value = 'bad'; }
        catch (TypeError $e) { echo "typed\n"; ++$value; }
    }
    $value = 9;
    ++$first;
    echo json_encode($items), " ", $h->n, " ", Holder::$s, "\n";
    $copy = [1, 2];
    $source = $copy;
    foreach ($source as &$value) {
        $value += 5;
        if ($value > 6) break;
    }
    ++$value;
    echo json_encode([$copy, $source]), "\n";
}
walk(new Holder);
?>
--EXPECT--
released
a=2
typed
c=5
typed
d=7
{"a":4,"c":6,"d":9} 4 6
[[1,2],[6,8]]
