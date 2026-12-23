--TEST--
ARRAY_AS_PROPS: updates and references reach the array
--FILE--
<?php
// With ARRAY_AS_PROPS a property is an element of the array, also when it is
// updated, bound to a reference or changed inside.
set_error_handler(function ($level, $message) { echo "[$message]\n"; return true; });
class Bag extends ArrayObject { public $declared = 5; }
foreach (['ArrayObject', 'Bag', 'ArrayIterator'] as $class) {
    echo "== $class\n";
    $a = new $class(['x' => 1, 'list' => [1], 5 => 'five'], ArrayObject::ARRAY_AS_PROPS);
    echo json_encode([$a->x, $a->missing, isset($a->missing), $a->missing ?? 'default', $a->{'5'}]), "\n";
    $a->sum += 1;
    $a->text .= 'a';
    $a->count++;
    --$a->down;
    var_dump($a->before--);
    $a->x += 4;
    $a->{'5'} .= '!';
    $a->fallback ??= 'set';
    $a->new['b'] = 3;
    $a->list[] = 2;
    $a->list[0] += 10;
    $a->list['none'] += 10;
    $a->deep['a']['b']['c'] = 1;
    $r = &$a->bound; $r = 'through the reference';
    $e = &$a->list[1]; $e = 'second'; unset($e);
    unset($a->list[0], $a->nothing['x'], $a->nothing);
    foreach ([1, 2] as $a->last);
    [$a->first, $a->second] = [10, 20];
    var_dump($a->getArrayCopy(), get_object_vars($a));
}
$bag = new Bag([], ArrayObject::ARRAY_AS_PROPS);
$bag->declared += 1; $bag->declared .= 'x'; var_dump($bag->declared, count($bag));
$inner = new ArrayObject(['o' => new stdClass], ArrayObject::ARRAY_AS_PROPS);
$inner->o->name = 'object'; $inner->o->list['a'] = 1; $inner->o->n ??= 2; var_dump($inner['o']);
$plain = new ArrayObject([]); $plain->name = 1; $plain->name += 1; var_dump(count($plain), $plain->name);
?>
--EXPECT--
== ArrayObject
[Undefined array key "missing"]
[1,null,false,"default","five"]
[Undefined array key "sum"]
[Undefined array key "text"]
[Undefined array key "count"]
[Undefined array key "down"]
[Decrement on type null has no effect, this will change in the next major version of PHP]
[Undefined array key "before"]
[Decrement on type null has no effect, this will change in the next major version of PHP]
NULL
[Undefined array key "none"]
array(15) {
  ["x"]=>
  int(5)
  ["list"]=>
  array(2) {
    [1]=>
    string(6) "second"
    ["none"]=>
    int(10)
  }
  [5]=>
  string(5) "five!"
  ["sum"]=>
  int(1)
  ["text"]=>
  string(1) "a"
  ["count"]=>
  int(1)
  ["down"]=>
  NULL
  ["before"]=>
  NULL
  ["fallback"]=>
  string(3) "set"
  ["new"]=>
  array(1) {
    ["b"]=>
    int(3)
  }
  ["deep"]=>
  array(1) {
    ["a"]=>
    array(1) {
      ["b"]=>
      array(1) {
        ["c"]=>
        int(1)
      }
    }
  }
  ["bound"]=>
  &string(21) "through the reference"
  ["last"]=>
  int(2)
  ["first"]=>
  int(10)
  ["second"]=>
  int(20)
}
array(0) {
}
== Bag
[Undefined array key "missing"]
[1,null,false,"default","five"]
[Undefined array key "sum"]
[Undefined array key "text"]
[Undefined array key "count"]
[Undefined array key "down"]
[Decrement on type null has no effect, this will change in the next major version of PHP]
[Undefined array key "before"]
[Decrement on type null has no effect, this will change in the next major version of PHP]
NULL
[Undefined array key "none"]
array(15) {
  ["x"]=>
  int(5)
  ["list"]=>
  array(2) {
    [1]=>
    string(6) "second"
    ["none"]=>
    int(10)
  }
  [5]=>
  string(5) "five!"
  ["sum"]=>
  int(1)
  ["text"]=>
  string(1) "a"
  ["count"]=>
  int(1)
  ["down"]=>
  NULL
  ["before"]=>
  NULL
  ["fallback"]=>
  string(3) "set"
  ["new"]=>
  array(1) {
    ["b"]=>
    int(3)
  }
  ["deep"]=>
  array(1) {
    ["a"]=>
    array(1) {
      ["b"]=>
      array(1) {
        ["c"]=>
        int(1)
      }
    }
  }
  ["bound"]=>
  &string(21) "through the reference"
  ["last"]=>
  int(2)
  ["first"]=>
  int(10)
  ["second"]=>
  int(20)
}
array(1) {
  ["declared"]=>
  int(5)
}
== ArrayIterator
[Undefined array key "missing"]
[1,null,false,"default","five"]
[Undefined array key "sum"]
[Undefined array key "text"]
[Undefined array key "count"]
[Undefined array key "down"]
[Decrement on type null has no effect, this will change in the next major version of PHP]
[Undefined array key "before"]
[Decrement on type null has no effect, this will change in the next major version of PHP]
NULL
[Undefined array key "none"]
array(15) {
  ["x"]=>
  int(5)
  ["list"]=>
  array(2) {
    [1]=>
    string(6) "second"
    ["none"]=>
    int(10)
  }
  [5]=>
  string(5) "five!"
  ["sum"]=>
  int(1)
  ["text"]=>
  string(1) "a"
  ["count"]=>
  int(1)
  ["down"]=>
  NULL
  ["before"]=>
  NULL
  ["fallback"]=>
  string(3) "set"
  ["new"]=>
  array(1) {
    ["b"]=>
    int(3)
  }
  ["deep"]=>
  array(1) {
    ["a"]=>
    array(1) {
      ["b"]=>
      array(1) {
        ["c"]=>
        int(1)
      }
    }
  }
  ["bound"]=>
  &string(21) "through the reference"
  ["last"]=>
  int(2)
  ["first"]=>
  int(10)
  ["second"]=>
  int(20)
}
array(0) {
}
string(2) "6x"
int(0)
object(stdClass)#5 (3) {
  ["name"]=>
  string(6) "object"
  ["list"]=>
  array(1) {
    ["a"]=>
    int(1)
  }
  ["n"]=>
  int(2)
}
[Creation of dynamic property ArrayObject::$name is deprecated]
int(0)
int(2)
