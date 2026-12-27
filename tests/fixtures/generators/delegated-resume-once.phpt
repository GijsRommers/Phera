--TEST--
A delegated send resumes at the first callback after consuming its input
--FILE--
<?php
function consume($callback) {
    $sum = 0;
    for ($i = 0; $i < 4; ++$i) {
        $sum += yield $i => $sum;
        if ($sum > 5) {
            $callback($sum);
        }
    }
    return $sum;
}
function relay($source) {
    return yield from $source;
}
$source = consume(function ($sum) {
    echo "callback $sum\n";
    if ($sum > 8) throw new Exception("done");
});
$g = relay(relay($source));
foreach ([1, 2, 3, 4] as $input) {
    echo $g->key(), '=', $g->current(), ' ', $source->current(), "\n";
    try {
        $g->send($input);
    } catch (Exception $e) {
        echo $e->getMessage(), "\n";
    }
}
var_dump($g->valid(), $source->valid());
?>
--EXPECT--
0=0 0
1=1 1
2=3 3
callback 6
3=6 6
callback 10
done
bool(false)
bool(false)
