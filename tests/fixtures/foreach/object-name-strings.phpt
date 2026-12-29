--TEST--
foreach over an object: which names are strings of their own
--FILE--
<?php
// The name of a public property is the class's own string. PHP cuts the name
// of a protected or private one out of its mangled key, so it is a new one.
#[AllowDynamicProperties]
class Box {
    public $open = 1; protected $guarded = 2; private $secret = 3; public $last = 4;
    public function inspect() { foreach ($this as $key => $value) { show($key); } }
    public function kept() { $names = []; foreach ($this as $key => $value) { $names[] = $key; } return $names; }
}
class Sub extends Box { protected $guarded = 5; private $own = 6; }
function show($key) {
    ob_start();
    debug_zval_dump($key);
    echo $key, ': ', str_contains(ob_get_clean(), 'interned') ? 'interned' : 'counted', "\n";
}
(new Box)->inspect();
(new Sub)->inspect();
foreach (new Box as $key => $value) { show($key); }
$box = new Box; $box->dynamic = 1; $box->inspect();
echo implode(',', $box->kept()), "\n";
// A name of one byte is no exception.
class Short {
    private $a = 1; protected $b = 2; public $c = 3;
    public function inspect() { foreach ($this as $key => $value) { show($key); } }
}
(new Short)->inspect();
--EXPECT--
interned
counted
counted
interned
interned
counted
counted
interned
interned
interned
interned
counted
counted
interned
interned
open,guarded,secret,last,dynamic
counted
counted
interned
