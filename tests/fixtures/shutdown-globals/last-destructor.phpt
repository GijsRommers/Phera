--TEST--
The last phase reaches destructors and generators among objects that have neither
--FILE--
<?php
class Plain { public $held; }
class Loud {
    public $held;
    function __construct(public string $name) {}
    function __destruct() {
        echo "~{$this->name}\n";
        if ($this->name === 'last') {
            // Later than every object alive: reached all the same.
            $late = new Plain;
            $late->held = new Loud('made by the last');
            $GLOBALS['keep'][] = $late;
            $GLOBALS['keep'][] = closing('generator of the last');
            $GLOBALS['keep'][array_key_last($GLOBALS['keep'])]->current();
        }
    }
}
function closing($name) {
    try { yield 1; } finally {
        echo "closed $name\n";
        if ($name === 'generator of the last') {
            $GLOBALS['keep'][] = new Loud('made by finally');
        }
    }
}
function open($name) { $local = new Loud("local of $name"); yield 1; }
$keep = [];
for ($i = 0; $i < 300; $i++) {
    $keep[] = $plain = new Plain;
    if ($i === 40) { $plain->held = new Loud('first'); }
    if ($i === 90) { $plain->held = closing('suspended'); $plain->held->current(); }
    if ($i === 91) { $plain->held = closing('never started'); }
    if ($i === 92) { $plain->held = closing('finished'); foreach ($plain->held as $x) {} }
    if ($i === 120) { $plain->held = open('open'); $plain->held->current(); }
    if ($i === 200) { $plain->held = new Loud('last'); }
}
unset($plain);
echo "script ends\n";
--EXPECT--
closed finished
script ends
~first
closed suspended
~local of open
~last
~made by the last
closed generator of the last
~made by finally

