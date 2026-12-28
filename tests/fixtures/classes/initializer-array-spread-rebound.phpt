--TEST--
A spread of self:: in both arrow and regular closures follows the bound scope
--FILE--
<?php
class Origin {
    const DATA = 1;
    public static function closures() {
        return [
            fn() => [...self::DATA],
            function () { return [...self::DATA]; },
        ];
    }
}
class Target { const DATA = [7]; }
foreach (Origin::closures() as $closure) {
    $rebound = $closure->bindTo(null, Target::class);
    var_dump($rebound());
}
--EXPECT--
array(1) {
  [0]=>
  int(7)
}
array(1) {
  [0]=>
  int(7)
}
