--TEST--
Appending to lists with room, holes, a moved pointer and other owners
--FILE--
<?php
// Appends to lists of every state: which key comes next, where the array
// pointer stands, and who else sees the element.
function show(string $what, array $a): void
{
    echo $what, ': ', json_encode(array_map(null, array_keys($a), array_values($a))), ' at ', json_encode(current($a)), "\n";
}

$a = [];
for ($i = 0; $i < 6; $i++) {
    $a[] = $i;
}
show('grown', $a);
$b = $a;
$b[] = 'only in b';
$a[] = 'only in a';
show('copy', $b);
show('original', $a);

array_pop($a);
$a[] = 'after pop';
show('pop', $a);
array_shift($a);
$a[] = 'after shift';
show('shift', $a);

unset($a[count($a) - 1]);
$a[] = 'after unset of the last';
show('unset last', $a);
unset($a[1], $a[2], $a[3], $a[4]);
for ($i = 0; $i < 5; $i++) {
    $a[] = "hole $i";
}
show('holes', $a);

foreach ([-5, 3, 2147483646] as $start) {
    $c = [$start => 'first'];
    for ($i = 0; $i < 4; $i++) {
        $c[] = $i;
    }
    show("from $start", $c);
}

$p = [1, 2, 3];
next($p);
$p[] = 4;
show('moved pointer', $p);
end($p);
$p[] = 5;
show('pointer at the end', $p);
next($p);
next($p);
$p[] = 6;
$p[] = 7;
show('pointer past the end', $p);

$emptied = [1, 2, 3];
while ($emptied) {
    unset($emptied[array_key_last($emptied)]);
}
$emptied[] = 'x';
$emptied[] = 'y';
show('emptied', $emptied);

$shared = [1];
$reference = &$shared[0];
$shared[] = 2;
$copy = $shared;
$reference = 'changed';
$copy[] = 3;
show('reference', $copy);

$self = [1];
$self[] = $self;
$self[] = &$self[0];
$self[0] = 'both';
echo json_encode($self), "\n";

foreach ($p as $key => $value) {
    if ($key < 3) {
        $p[] = $value * 10;
    }
}
show('loop by value', $p);
$q = [1, 2];
foreach ($q as &$value) {
    if (count($q) < 7) {
        $q[] = $value + 1;
    }
}
unset($value);
show('loop by reference', $q);

$last = [PHP_INT_MAX => 'end'];
try {
    $last[] = 'no room';
} catch (Error $error) {
    echo $error->getMessage(), "\n";
}
show('full', $last);

class Released
{
    public function __construct(public string $name)
    {
    }

    public function __destruct()
    {
        echo "released $this->name\n";
    }
}
$objects = [];
$objects[] = new Released('one');
$objects[] = new Released('two');
$objects[] = $objects[0];
array_pop($objects);
unset($objects[0]);
$objects[] = 'text';
echo "end\n";
$objects = null;
--EXPECT--
grown: [[0,0],[1,1],[2,2],[3,3],[4,4],[5,5]] at 0
copy: [[0,0],[1,1],[2,2],[3,3],[4,4],[5,5],[6,"only in b"]] at 0
original: [[0,0],[1,1],[2,2],[3,3],[4,4],[5,5],[6,"only in a"]] at 0
pop: [[0,0],[1,1],[2,2],[3,3],[4,4],[5,5],[6,"after pop"]] at 0
shift: [[0,1],[1,2],[2,3],[3,4],[4,5],[5,"after pop"],[6,"after shift"]] at 1
unset last: [[0,1],[1,2],[2,3],[3,4],[4,5],[5,"after pop"],[7,"after unset of the last"]] at 1
holes: [[0,1],[5,"after pop"],[7,"after unset of the last"],[8,"hole 0"],[9,"hole 1"],[10,"hole 2"],[11,"hole 3"],[12,"hole 4"]] at 1
from -5: [[-5,"first"],[-4,0],[-3,1],[-2,2],[-1,3]] at "first"
from 3: [[3,"first"],[4,0],[5,1],[6,2],[7,3]] at "first"
from 2147483646: [[2147483646,"first"],[2147483647,0],[2147483648,1],[2147483649,2],[2147483650,3]] at "first"
moved pointer: [[0,1],[1,2],[2,3],[3,4]] at 2
pointer at the end: [[0,1],[1,2],[2,3],[3,4],[4,5]] at 4
pointer past the end: [[0,1],[1,2],[2,3],[3,4],[4,5],[5,6],[6,7]] at 6
emptied: [[3,"x"],[4,"y"]] at "x"
reference: [[0,"changed"],[1,2],[2,3]] at "changed"
["both",[1],"both"]
loop by value: [[0,1],[1,2],[2,3],[3,4],[4,5],[5,6],[6,7],[7,10],[8,20],[9,30]] at 6
loop by reference: [[0,1],[1,2],[2,2],[3,3],[4,3],[5,4],[6,4]] at 1
Cannot add element to the array as the next element is already occupied
full: [[9223372036854775807,"end"]] at "end"
released one
end
released two
