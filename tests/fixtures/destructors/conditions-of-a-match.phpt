--TEST--
A match destroys the value of a condition before the arm that follows
--FILE--
<?php
class D
{
    public function __construct(public $n) {}
    public function __destruct() { echo "~{$this->n} "; }
    public function same($o) { echo "same{$this->n} "; return $o; }
}
class S { public static $z = []; }
function say($x) { echo "$x "; return $x; }
set_error_handler(function ($level, $message) {
    echo "<$message> ";
    return true;
});
$d = new D('d');
$tests = [
    'default reads' => fn($u) => match (new D(3)) { ('5' && $u), new D('5') => 1, default => S::$z['x'] },
    'default calls' => fn($u) => match (new D(3)) { new D('5') => 1, new D('6') => 2, default => say('default') },
    'second arm' => fn($u) => match ($d) { new D('5') => 1, new D('6'), $d => say('arm'), default => 0 },
    'method' => fn($u) => match ($d) { (new D('5'))->same($d) => say('arm'), default => 0 },
    'next condition' => fn($u) => match (1) { new D('5'), say(2) => 1, new D('6'), say(1) => say('arm') },
    'true' => fn($u) => match (true) { new D('5') instanceof S => 1, (bool) new D('6') => say('arm') },
    'array' => fn($u) => match ([1]) { [new D('5')], [1] => say('arm'), default => 0 },
    'none' => fn($u) => match (4) { new D('5') => 1 },
];
foreach ($tests as $name => $test) {
    echo "$name: ";
    try {
        echo json_encode($test(1));
    } catch (Error $e) {
        echo $e->getMessage();
    }
    echo "\n";
}
function choose($value)
{
    switch ($value) {
        case new D('5'):
        case say(7):
            return say('case');
        default:
            return say('default');
    }
}
choose(7);
choose(8);
echo "\n";
--EXPECT--
default reads: ~5 <Undefined array key "x"> ~3 null
default calls: ~5 ~6 default ~3 "default"
second arm: ~5 ~6 arm "arm"
method: same5 ~5 arm "arm"
next condition: ~5 2 ~6 1 arm "arm"
true: ~5 ~6 arm "arm"
array: ~5 arm "arm"
none: ~5 Unhandled match case 4
<Object of class D could not be converted to int> ~5 7 case <Object of class D could not be converted to int> ~5 7 default 
~d
