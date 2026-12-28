--TEST--
Merging arrays with an index keeps keys, order, references and the next key
--FILE--
<?php
// More than eight keys, so that the arrays have an index.
function defaults(): array {
    $all = [];
    foreach (['id', 'name', 'email', 'role', 'active', 'created', 'updated', 'score', 'tags', 'meta', 'last'] as $at => $key) {
        $all[$key] = $at;
    }
    return $all;
}
function show(string $label, array $array): void {
    echo $label, ': ', json_encode($array), ' ', count($array), "\n";
}
$defaults = defaults();

echo "-- few options and many defaults\n";
foreach ([[], ['id' => 'a'], ['id' => 'a', 'name' => 'b'], ['name' => 'b', 'id' => 'a'], ['zip' => 1, 'last' => 2], [5 => 'x', 'tags' => 'y']] as $options) {
    show('union', $options + $defaults);
    show('merge', array_merge($defaults, $options));
    show('replace', array_replace($defaults, $options));
    $own = $options;
    $own += $defaults;
    var_dump($own === $options + $defaults);
}

echo "-- the operands keep their keys\n";
$merged = array_merge($defaults, ['name' => 'x']);
$merged['added'] = 1;
unset($merged['id']);
$union = ['id' => 1] + $defaults;
$union['more'] = 2;
unset($union['meta']);
show('defaults', $defaults);
var_dump(isset($defaults['added']), isset($defaults['more']), isset($defaults['id'], $defaults['meta']), isset($merged['id']), isset($union['meta']));
show('merged', $merged);
show('union', $union);

echo "-- holes, integer keys and the next key\n";
$holes = $defaults;
unset($holes['name'], $holes['last']);
show('merge', array_merge($holes, ['name' => 'again', 'id' => 0]));
show('union', ['last' => 'first'] + $holes);
$mixed = $defaults + [7 => 'seven', -3 => 'minus', '12' => 'twelve', '08' => 'text'];
$sum = ['x' => 0, 7 => 'left'] + $mixed;
$sum[] = 'next';
show('union', $sum);
$list = array_merge($mixed, ['08' => 'changed', 7 => 'appended']);
$list[] = 'next';
show('merge', $list);
$low = ['x' => 0, 50 => 1];
unset($low[50]);
$low += $mixed;
$low[] = 'next';
show('assign', $low);

echo "-- keys made at run time\n";
$made = [];
foreach (array_keys($defaults) as $key) {
    $made[substr("_$key", 1)] = strtoupper($key);
}
show('merge', array_merge($defaults, $made));
show('merge', array_merge($made, $defaults, ['id' => 'end'], array_reverse($made)));
show('union', [substr('_role', 1) => 'r'] + $defaults);

echo "-- references\n";
$live = 1;
$many = $defaults;
$many['name'] = &$live;
foreach (['id', 'role'] as $key) {
    $ended = &$many[$key];
    unset($ended);
}
$union = ['id' => 'own'] + $many;
$merged = array_merge($many, ['score' => 's']);
$many['role'] = 'changed';
$live = 2;
show('union', $union);
show('merge', $merged);
$own = ['name' => 'plain'];
$alias = &$own['name'];
$own += $many;
$alias = 'through';
show('assign', $own);
$written = array_merge($many, ['name' => 'replaced']);
var_dump($live, $written['name']);

echo "-- internal pointer\n";
$few = ['a' => 1, 'b' => 2];
next($few);
$sum = $few + $defaults;
var_dump(key($sum), key(array_merge($defaults, $few)));
next($few);
next($few);
$few += $defaults;
var_dump(key($few));

echo "-- a loop by reference goes on in what is added\n";
$loop = ['a' => 1, 'id' => 2];
foreach ($loop as $key => &$value) {
    if ($key === 'a') {
        $loop += $defaults;
    }
    echo $key, ' ';
    $value = 'seen';
}
unset($value);
echo "\n";
show('loop', $loop);

echo "-- destructors\n";
final class Loud {
    public function __construct(private string $name) {}
    public function __destruct() { echo "free {$this->name}\n"; }
}
$objects = $defaults;
$objects['id'] = new Loud('first');
$objects['last'] = new Loud('last');
$merged = array_merge($objects, ['id' => new Loud('option')]);
$union = ['last' => new Loud('left')] + $objects;
echo "drop objects\n";
unset($objects);
echo "drop merged\n";
unset($merged);
echo "drop union\n";
unset($union);
echo "done\n";
--EXPECT--
-- few options and many defaults
union: {"id":0,"name":1,"email":2,"role":3,"active":4,"created":5,"updated":6,"score":7,"tags":8,"meta":9,"last":10} 11
merge: {"id":0,"name":1,"email":2,"role":3,"active":4,"created":5,"updated":6,"score":7,"tags":8,"meta":9,"last":10} 11
replace: {"id":0,"name":1,"email":2,"role":3,"active":4,"created":5,"updated":6,"score":7,"tags":8,"meta":9,"last":10} 11
bool(true)
union: {"id":"a","name":1,"email":2,"role":3,"active":4,"created":5,"updated":6,"score":7,"tags":8,"meta":9,"last":10} 11
merge: {"id":"a","name":1,"email":2,"role":3,"active":4,"created":5,"updated":6,"score":7,"tags":8,"meta":9,"last":10} 11
replace: {"id":"a","name":1,"email":2,"role":3,"active":4,"created":5,"updated":6,"score":7,"tags":8,"meta":9,"last":10} 11
bool(true)
union: {"id":"a","name":"b","email":2,"role":3,"active":4,"created":5,"updated":6,"score":7,"tags":8,"meta":9,"last":10} 11
merge: {"id":"a","name":"b","email":2,"role":3,"active":4,"created":5,"updated":6,"score":7,"tags":8,"meta":9,"last":10} 11
replace: {"id":"a","name":"b","email":2,"role":3,"active":4,"created":5,"updated":6,"score":7,"tags":8,"meta":9,"last":10} 11
bool(true)
union: {"name":"b","id":"a","email":2,"role":3,"active":4,"created":5,"updated":6,"score":7,"tags":8,"meta":9,"last":10} 11
merge: {"id":"a","name":"b","email":2,"role":3,"active":4,"created":5,"updated":6,"score":7,"tags":8,"meta":9,"last":10} 11
replace: {"id":"a","name":"b","email":2,"role":3,"active":4,"created":5,"updated":6,"score":7,"tags":8,"meta":9,"last":10} 11
bool(true)
union: {"zip":1,"last":2,"id":0,"name":1,"email":2,"role":3,"active":4,"created":5,"updated":6,"score":7,"tags":8,"meta":9} 12
merge: {"id":0,"name":1,"email":2,"role":3,"active":4,"created":5,"updated":6,"score":7,"tags":8,"meta":9,"last":2,"zip":1} 12
replace: {"id":0,"name":1,"email":2,"role":3,"active":4,"created":5,"updated":6,"score":7,"tags":8,"meta":9,"last":2,"zip":1} 12
bool(true)
union: {"5":"x","tags":"y","id":0,"name":1,"email":2,"role":3,"active":4,"created":5,"updated":6,"score":7,"meta":9,"last":10} 12
merge: {"id":0,"name":1,"email":2,"role":3,"active":4,"created":5,"updated":6,"score":7,"tags":"y","meta":9,"last":10,"0":"x"} 12
replace: {"id":0,"name":1,"email":2,"role":3,"active":4,"created":5,"updated":6,"score":7,"tags":"y","meta":9,"last":10,"5":"x"} 12
bool(true)
-- the operands keep their keys
defaults: {"id":0,"name":1,"email":2,"role":3,"active":4,"created":5,"updated":6,"score":7,"tags":8,"meta":9,"last":10} 11
bool(false)
bool(false)
bool(true)
bool(false)
bool(false)
merged: {"name":"x","email":2,"role":3,"active":4,"created":5,"updated":6,"score":7,"tags":8,"meta":9,"last":10,"added":1} 11
union: {"id":1,"name":1,"email":2,"role":3,"active":4,"created":5,"updated":6,"score":7,"tags":8,"last":10,"more":2} 11
-- holes, integer keys and the next key
merge: {"id":0,"email":2,"role":3,"active":4,"created":5,"updated":6,"score":7,"tags":8,"meta":9,"name":"again"} 10
union: {"last":"first","id":0,"email":2,"role":3,"active":4,"created":5,"updated":6,"score":7,"tags":8,"meta":9} 10
union: {"x":0,"7":"left","id":0,"name":1,"email":2,"role":3,"active":4,"created":5,"updated":6,"score":7,"tags":8,"meta":9,"last":10,"-3":"minus","12":"twelve","08":"text","13":"next"} 17
merge: {"id":0,"name":1,"email":2,"role":3,"active":4,"created":5,"updated":6,"score":7,"tags":8,"meta":9,"last":10,"0":"seven","1":"minus","2":"twelve","08":"changed","3":"appended","4":"next"} 17
assign: {"x":0,"id":0,"name":1,"email":2,"role":3,"active":4,"created":5,"updated":6,"score":7,"tags":8,"meta":9,"last":10,"7":"seven","-3":"minus","12":"twelve","08":"text","51":"next"} 17
-- keys made at run time
merge: {"id":"ID","name":"NAME","email":"EMAIL","role":"ROLE","active":"ACTIVE","created":"CREATED","updated":"UPDATED","score":"SCORE","tags":"TAGS","meta":"META","last":"LAST"} 11
merge: {"id":"ID","name":"NAME","email":"EMAIL","role":"ROLE","active":"ACTIVE","created":"CREATED","updated":"UPDATED","score":"SCORE","tags":"TAGS","meta":"META","last":"LAST"} 11
union: {"role":"r","id":0,"name":1,"email":2,"active":4,"created":5,"updated":6,"score":7,"tags":8,"meta":9,"last":10} 11
-- references
union: {"id":"own","name":2,"email":2,"role":3,"active":4,"created":5,"updated":6,"score":7,"tags":8,"meta":9,"last":10} 11
merge: {"id":0,"name":2,"email":2,"role":3,"active":4,"created":5,"updated":6,"score":"s","tags":8,"meta":9,"last":10} 11
assign: {"name":"through","id":0,"email":2,"role":"changed","active":4,"created":5,"updated":6,"score":7,"tags":8,"meta":9,"last":10} 11
int(2)
string(8) "replaced"
-- internal pointer
string(1) "b"
string(2) "id"
string(2) "id"
-- a loop by reference goes on in what is added
a id name email role active created updated score tags meta last 
loop: {"a":"seen","id":"seen","name":"seen","email":"seen","role":"seen","active":"seen","created":"seen","updated":"seen","score":"seen","tags":"seen","meta":"seen","last":"seen"} 12
-- destructors
drop objects
drop merged
free option
free last
drop union
free left
free first
done
