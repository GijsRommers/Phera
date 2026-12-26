--TEST--
Closure::call(): object ids, shared statics, order of release, generators
--FILE--
<?php
class Named
{
    public function __construct(public string $name) {}
    public function __destruct() { echo "~$this->name "; }
}
$id = fn() => spl_object_id(new stdClass);
$counted = function ($argument) {
    static $calls = 0;
    $local = new Named('local');

    return $this->name . ' ' . $argument->name . ' ' . ++$calls . ' ';
};
$takes = function ($argument) {
    $argument = null;
    echo 'taken ';
};
$fails = function ($argument) {
    $local = new Named('local');
    throw new Exception('failed');
};
$list = function (int $count) {
    for ($i = 0; $i < $count; ++$i) {
        yield $this->name => $i;
    }
};
for ($i = 0; $i < 3; ++$i) {
    $free = $id();
    var_dump((function () { return spl_object_id(new stdClass); })->call(new class {}) - $free);
    var_dump($id() === $free);
    echo $counted->call(new Named('this'), new Named('argument')), "|\n";
    $takes->call(new Named('this'), new Named('argument'));
    echo "|\n";
    (function () { echo 'temporary '; })->call(new Named('this'));
    echo "|\n";
    try {
        $fails->call(new Named('this'), new Named('argument'));
    } catch (Exception $exception) {
        echo $exception->getMessage(), ' ';
        unset($exception);
    }
    echo "|\n";
}
for ($i = 0; $i < 2; ++$i) {
    foreach ($list->call(new Named('generator'), 2) as $name => $value) {
        echo $name, $value, ' ';
    }
    echo "|\n";
}
$named = new Named('last');
echo $counted(...)->call($named, argument: $named), "\n";
--EXPECT--
int(2)
bool(true)
~local ~this ~argument this argument 1 |
taken ~this ~argument |
temporary ~this |
~local failed ~this ~argument |
int(-3)
bool(true)
~local ~this ~argument this argument 2 |
taken ~this ~argument |
temporary ~this |
~local failed ~this ~argument |
int(1)
bool(true)
~local ~this ~argument this argument 3 |
taken ~this ~argument |
temporary ~this |
~local failed ~this ~argument |
generator0 generator1 ~generator |
generator0 generator1 ~generator |
~local last last 4 
~last 