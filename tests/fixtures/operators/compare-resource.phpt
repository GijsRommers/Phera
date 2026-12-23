--TEST--
Comparing a resource with values of other types
--FILE--
<?php
$object = new stdClass;
enum Suit { case Hearts; }
$memory = fopen('php://memory', 'r');
$others = [
    'true' => true, 'false' => false, 'null' => null, 'object' => $object,
    'closure' => fn () => 1, 'enum' => Suit::Hearts, 'zero' => 0, 'text' => 'text',
    'empty' => '', 'array' => [], 'filled' => [1], 'float' => 0.5, 'itself' => $memory,
];
foreach ($others as $name => $other) {
    echo str_pad($name, 8),
        json_encode([$memory <=> $other, $other <=> $memory]), ' ',
        json_encode([$memory == $other, $other == $memory, $memory < $other, $memory > $other]), ' ',
        json_encode([in_array($memory, [$other]), [$memory] == [$other]]), ' ',
        get_debug_type(min($memory, $other)), ' ', get_debug_type(max($memory, $other)), "\n";
}
echo match (true) { $memory == true => "a resource is true\n", default => "no\n" };
switch ($memory) { case true: echo "in a switch too\n"; }
--EXPECT--
true    [0,0] [true,true,false,false] [true,true] bool resource (stream)
false   [1,-1] [false,false,false,true] [false,false] bool resource (stream)
null    [1,-1] [false,false,false,true] [false,false] null resource (stream)
object  [-1,1] [false,false,true,false] [false,false] resource (stream) stdClass
closure [-1,1] [false,false,true,false] [false,false] resource (stream) Closure
enum    [1,1] [false,false,false,false] [false,false] Suit resource (stream)
zero    [1,-1] [false,false,false,true] [false,false] int resource (stream)
text    [1,-1] [false,false,false,true] [false,false] string resource (stream)
empty   [1,-1] [false,false,false,true] [false,false] string resource (stream)
array   [-1,1] [false,false,true,false] [false,false] resource (stream) array
filled  [-1,1] [false,false,true,false] [false,false] resource (stream) array
float   [1,-1] [false,false,false,true] [false,false] float resource (stream)
itself  [0,0] [true,true,false,false] [true,true] resource (stream) resource (stream)
a resource is true
in a switch too
