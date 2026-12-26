--TEST--
array_merge keeps order, aliases and destructor order across numeric and string inputs
--FILE--
<?php
$one = 10;
$a = [8, 9, 10, 11];
unset($a[1]);
$b = [100 => 20, 'name' => 'first', -5 => 21, '02' => 22, 'ref' => &$one];
$c = ['name' => 'last', 7 => 30, 'removed' => 31, '2' => 32];
unset($c['removed']);
$alias =& $b[100];
unset($alias);
$merged = array_merge($a, $b, [], [5 => 40], $c);
$merged['ref']++;
$merged[3]++;
$merged[] = 'tail';
echo json_encode([$merged, $one, $b[100], key($merged)]), "\n";
$numeric = ['gone' => 0, -4 => 10, 80 => 20, 90 => 30];
unset($numeric['gone'], $numeric[80]);
echo json_encode(array_merge($numeric, $a)), "\n";
$map = array_combine(range('a','l'), range(1,12));
unset($map['e']);
echo json_encode(array_merge($map, [6,7], ['b'=>0, 'e'=>2, 'k'=>1])), "\n";

class Item {
    function __construct(public string $name) {}
    function __destruct() { echo $this->name, "\n"; }
}
$x = [new Item('list')];
$y = ['x' => new Item('old'), 'z' => new Item('last')];
$z = ['x' => new Item('new')];
$result = array_merge($x, $y, $z);
unset($x,$y,$z);
echo "release\n";
unset($result);
--EXPECT--
[{"0":8,"1":10,"2":11,"3":21,"name":"last","4":21,"02":22,"ref":11,"5":40,"6":30,"7":32,"8":"tail"},11,20,0]
[10,30,8,10,11]
{"a":1,"b":0,"c":3,"d":4,"f":6,"g":7,"h":8,"i":9,"j":10,"k":1,"l":12,"0":6,"1":7,"e":2}
old
release
list
new
last
