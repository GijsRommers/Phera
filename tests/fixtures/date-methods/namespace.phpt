--TEST--
Only direct built-ins consume method lists, preserving overridden functions and escaped results
--FILE--
<?php
namespace App;
function implode($sep, $value) { echo "override\n"; return $value; }
class Item { public function title() {} private function secret() {} }
function fields($name) { return implode('-', get_class_methods($name)); }
function joined($name, $sep) { return \implode($sep, get_class_methods($name)); }
class Sep { function __toString() { echo "separator\n"; return '|'; } }
for ($i=0; $i<3; $i++) {
    $names = fields(Item::class);
    $names[0] = 'changed';
    echo joined(Item::class, new Sep), "\n";
}
namespace Other;
function get_class_methods($value) { return ['over', 'ride']; }
echo implode('-', get_class_methods(\App\Item::class)), "\n";
?>
--EXPECT--
override
separator
title
override
separator
title
override
separator
title
over-ride
