--TEST--
Built-in functions that make arrays keep order, first places and the next key
--FILE--
<?php
function show(array $a): void { $a[] = 'next'; echo json_encode($a), "\n"; }
show(array_flip(['a', 'b', 'a', '7', 'c']));
show(array_flip(['7', 'a', 3]));
show(array_combine(['x', 'y', 'x', '08', '8'], [1, 2, 3, 4, 5]));
show(array_combine([3, 4, 5], ['c', 'd', 'e']));
show(array_fill_keys(['k', 5, 'k', '6'], 0));
show(array_fill_keys(range('a', 'l'), 0));
show(array_count_values(['b', 'a', 'b', 1, '1']));
$mixed = ['x' => 1, 5 => 2, 'y' => 3, 9 => 4];
show(array_slice($mixed, 1));
show(array_slice($mixed, 1, 2, true));
show(array_reverse($mixed));
show(array_reverse($mixed, true));
show(array_diff_key($mixed, ['x' => 0]));
show(array_intersect_key($mixed, ['y' => 0, 9 => 0]));
show(array_unique(['p' => 1, 'q' => '1', 'r' => 2]));
show(array_merge([5 => 'a', 6 => 'b'], [9 => 'c']));
show(array_merge(['k' => 1, 3 => 2], ['z' => 0, 'k' => 9, 4 => 5]));
$holes = [1, 2, 3, 4];
unset($holes[1], $holes[3]);
show($holes);
show(array_merge($holes, $holes));
show(array_merge($holes, []));
show(array_replace($holes, [1 => 'new', 'k' => 'v']));
$one = 1;
$cells = ['r' => &$one, 'v' => 2];
$copy = array_merge($cells, ['w' => 3]);
$copy['r'] = 'through';
$copy['v'] = 'own';
echo json_encode([$cells, $copy, $one]), "\n";
--EXPECT--
{"a":2,"b":1,"7":3,"c":4,"8":"next"}
{"7":0,"a":1,"3":2,"8":"next"}
{"x":3,"y":2,"08":4,"8":5,"9":"next"}
{"3":"c","4":"d","5":"e","6":"next"}
{"k":0,"5":0,"6":0,"7":"next"}
{"a":0,"b":0,"c":0,"d":0,"e":0,"f":0,"g":0,"h":0,"i":0,"j":0,"k":0,"l":0,"0":"next"}
{"b":2,"a":1,"1":2,"2":"next"}
{"0":2,"y":3,"1":4,"2":"next"}
{"5":2,"y":3,"6":"next"}
{"0":4,"y":3,"1":2,"x":1,"2":"next"}
{"9":4,"y":3,"5":2,"x":1,"10":"next"}
{"5":2,"y":3,"9":4,"10":"next"}
{"y":3,"9":4,"10":"next"}
{"p":1,"r":2,"0":"next"}
["a","b","c","next"]
{"k":9,"0":2,"z":0,"1":5,"2":"next"}
{"0":1,"2":3,"4":"next"}
[1,3,1,3,"next"]
[1,3,"next"]
{"0":1,"2":3,"1":"new","k":"v","4":"next"}
[{"r":"through","v":2},{"r":"through","v":"own","w":3},"through"]
