--TEST--
A literal assigned to a variable in a loop: what it replaces, references and other files
--FILE--
<?php
class Gone {
    public $other;
    function __construct(public string $name) {}
    function __destruct() { echo "gone $this->name\n"; }
}

// A literal over a string, a number, an array and an object.
function over(array $values): void {
    foreach ($values as $value) {
        $held = $value;
        unset($value);
        $held = 'text';
        echo $held, ' ';
        $held = [1, 'two' => 2];
        $held['three'] = 3;
        echo count($held), ' ';
        $held = 1.5;
        echo $held, ' ';
        $held = [1, 'two' => 2];
        echo count($held), "\n";
    }
}
over(['a', 7, [1, 2, 3], null, str_repeat('ab', 3)]);

// The object goes at the assignment, before what follows it.
function released(int $rounds): void {
    for ($i = 0; $i < $rounds; $i++) {
        $held = new Gone("object $i");
        $held = 'literal';
        echo "after $i: $held\n";
    }
}
released(3);

// What a destructor writes stays, and what it throws comes out here.
class Writes {
    function __construct(public array $log) {}
    function __destruct() { global $last; $last = 'written'; throw new LogicException('from the destructor'); }
}
function thrown(): void {
    global $last;
    for ($i = 0; $i < 2; $i++) {
        try {
            $held = new Writes([$i]);
            $last = 'before';
            $held = 'literal';
            echo "not here\n";
        } catch (LogicException $e) {
            echo $e->getMessage(), ', line ', $e->getLine(), ": $held, $last\n";
        }
    }
}
thrown();

// Through a reference, also one that a variable gets in the loop.
function through(array &$list): string {
    $alias = 'start';
    $texts = '';
    for ($i = 0; $i < 4; $i++) {
        $alias = 'literal';
        $texts .= ($list[$i] ?? 'none') . ' ';
        $alias = &$list[$i];
        $alias = 'linked';
    }
    return $texts . implode(',', $list);
}
$list = ['a', 'b', 'c', 'd'];
echo through($list), "\n";
print_r($list);

// A typed property and a static variable by reference.
class Typed { public int $number = 1; public string $text = 'x'; }
function typed(Typed $object): void {
    $text = &$object->text;
    $number = &$object->number;
    static $kept = 'first';
    for ($i = 0; $i < 2; $i++) {
        echo $kept, ' ';
        $kept = 'second';
        $text = 'long enough text';
        try {
            $number = 'no number';
        } catch (TypeError $e) {
            echo $e->getMessage(), "\n";
        }
    }
    var_dump($object);
}
typed(new Typed);

// Each function reads the literals of its own file.
$other = tempnam(sys_get_temp_dir(), 'lit');
file_put_contents($other, '<?php function elsewhere(int $i) { $a = "one"; $b = "two"; $c = "three"; if ($i > 1) { $a = "many"; } return "$a $b $c"; }');
require $other;
unlink($other);
function here(int $rounds): void {
    for ($i = 0; $i < $rounds; $i++) {
        $a = 'here one';
        $b = elsewhere($i);
        $c = 'here two';
        echo "$a, $b, $c\n";
    }
}
here(3);
--EXPECT--
text 3 1.5 2
text 3 1.5 2
text 3 1.5 2
text 3 1.5 2
text 3 1.5 2
gone object 0
after 0: literal
gone object 1
after 1: literal
gone object 2
after 2: literal
from the destructor, line 39: literal, written
from the destructor, line 39: literal, written
a b c d literal,literal,literal,linked
Array
(
    [0] => literal
    [1] => literal
    [2] => literal
    [3] => linked
)
first Cannot assign string to reference held by property Typed::$number of type int
second Cannot assign string to reference held by property Typed::$number of type int
object(Typed)#3 (2) {
  ["number"]=>
  &int(1)
  ["text"]=>
  &string(16) "long enough text"
}
here one, one two three, here two
here one, one two three, here two
here one, many two three, here two
