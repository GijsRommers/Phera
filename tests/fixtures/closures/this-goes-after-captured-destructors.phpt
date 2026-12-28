--TEST--
$this goes after the destructors of what a closure captured
--FILE--
<?php
// `$this` goes after the destructor of what the closure captured, also when
// that destructor lets go of its other owner.
class Owner {
    public function __construct(public string $name) {}
    public function __destruct() { echo "~{$this->name}\n"; }
    public function around($next) { return function () use ($next) { return [$next, $this]; }; }
}
class Clears {
    public function __destruct() { echo "clearing\n"; $GLOBALS['owner'] = null; echo "cleared\n"; }
}
function holding($value) { return fn() => $value; }
$owner = new Owner('nested');
$f = $owner->around(holding(new Clears));
$f = null;
echo "--\n";
$owner = new Owner('direct');
$f = $owner->around(new Clears);
$f = null;
echo "--\n";
$owner = new Owner('deeper');
$f = $owner->around(holding(holding(new Clears)));
$f = null;
echo "end\n";
--EXPECT--
clearing
cleared
~nested
--
clearing
cleared
~direct
--
clearing
cleared
~deeper
end
