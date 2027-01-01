--TEST--
Conversions to text call __toString() and join its result with the text beside it
--FILE--
<?php
// Every conversion is made in a function and more than once, so that the interpreter loop runs it.
class Name
{
    public static $calls = 0;
    public function __construct(private $name = 'name', private $kept = []) {}
    public function __toString(): string { self::$calls++; return $this->name; }
}
class Child extends Name { public function __toString(): string { return 'child of ' . parent::__toString(); } }
class Loose { public function __construct(private $value) {} public function __toString(): string { return $this->value; } }
class Failing { public $at = 2; public function __toString(): string { if (--$this->at <= 0) { throw new LogicException('no text'); } return 'once'; } }
class Nested { public function __toString(): string { $name = new Name('inner'); $text = "[$name"; $text .= $name; return $text . $name . ']'; } }
class Referenced { public $text = 'by reference'; public function &__toString(): string { return $this->text; } }
class Arguments { public function __toString(): string { return 'arguments ' . count(func_get_args()) . ' ' . func_num_args(); } }
class Suspended { public function __toString(): string { return Fiber::getCurrent() ? 'fiber ' . Fiber::suspend('inside') : 'no fiber'; } }
class Loud { public function __construct(private string $name) {} public function __toString(): string { return $this->name; } public function __destruct() { echo "gone {$this->name}\n"; } }
class Changing
{
    public $line = 'line'; public static $shared = 'shared';
    public function __toString(): string { $this->line .= '+'; self::$shared .= '-'; $GLOBALS['text'] = 'global'; return 'changed'; }
}
class Without {}
class Deep { public $next; public function __toString(): string { return 'd' . ($this->next ?? ''); } }

function casts($object)
{
    for ($i = 0; $i < 3; $i++) {
        $text = (string) $object;
        $left = 'a' . $object;
        $right = $object . 'b';
        $number = $i . $object . $i;
        $long = "x{$object}y{$object}z";
        $line = 'line'; $line .= $object; $line .= $object;
        $count = $i; $count .= $object;
        $empty = ''; $empty .= $object;
        $both = $object . $object;
        $same = clone $object; $same .= '!';
        $self = clone $object; $self = (string) $self;
        $one = 'x' . $object . 1.5 . $object . true . null . $object;
    }
    return [$text, $left, $right, $number, $long, $line, $count, $empty, $both, $same, $self, $one, strval($object), strlen($object), (string) $object === "$object", $object == 'name'];
}
function references()
{
    $name = new Name('ref'); $line = 'start'; $alias = &$line; $object = &$name; $all = ['k' => 'element'];
    for ($i = 0; $i < 3; $i++) {
        $line .= $name; $alias = "$alias|$object"; $all['k'] .= $name; $all[(string) $name] = $name . $i;
        $copy = $line; $copy .= $object;
    }
    return [$line, $alias, $all, $copy];
}
function changing()
{
    $object = new Changing; $line = &$object->line; $plain = 'plain'; $kept = $plain;
    for ($i = 0; $i < 3; $i++) {
        $line .= $object; $object->line = $object->line . $object; Changing::$shared .= $object; $plain .= $object;
        $mixed = $line . $object; $other = $object . Changing::$shared;
    }
    return [$object->line, Changing::$shared, $plain, $kept, $mixed, $other];
}
function failing()
{
    for ($i = 0; $i < 3; $i++) {
        $line = 'kept'; $object = new Failing;
        try { $line .= $object; $line .= $object; } catch (LogicException $e) { echo $line, ' ', $e->getMessage(), ' line ', $e->getLine(); foreach ($e->getTrace() as $at) { echo ' | ', $at['class'] ?? '', $at['type'] ?? '', $at['function'], ' ', $at['line'] ?? '-', ' ', count($at['args'] ?? []); } echo "\n"; }
        try { $text = 'old'; $text = 'a' . $object; } catch (LogicException $e) { echo $text, ' ', $e->getMessage(), "\n"; }
        try { $text = (string) $object; } catch (LogicException $e) { echo $text, ' ', $e->getMessage(), "\n"; } finally { echo "finally\n"; }
        foreach ([new Without, [], new ArrayObject([1])] as $none) {
            try { echo @('a' . $none), "\n"; } catch (Error $e) { echo $e->getMessage(), "\n"; }
            try { echo @(string) $none, "\n"; } catch (Error $e) { echo $e->getMessage(), "\n"; }
        }
        foreach ([5, 1.5, true, 'text', null, [], new Name('object')] as $value) {
            try { var_dump((string) new Loose($value), 'x' . new Loose($value)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
        }
    }
}
function gone()
{
    for ($i = 0; $i < 3; $i++) {
        $object = new Loud("concat $i"); echo 'text ' . $object, "\n"; $object = null;
        $text = (string) new Loud("cast $i"); echo $text, "\n";
        $line = 'line '; $line .= new Loud("appended $i"); echo $line, "\n";
        $object = new Loud("replaced $i"); $object = "($object)"; echo $object, "\n";
        $object = new Loud("self $i"); $object .= '!'; echo $object, "\n";
        $object = new Loud("casted $i"); $object = (string) $object; echo $object, "\n";
        $array = [new Loud("in array $i")]; $array = 'a' . $array[0]; echo $array, "\n";
    }
}
function suspended()
{
    $fiber = new Fiber(function () { $line = 'line '; for ($i = 0; $i < 3; $i++) { $line .= new Suspended; $line = $i . $line . new Suspended; $line = (string) new Suspended . $line; } return $line; });
    $seen = $fiber->start(); $n = 0;
    while (!$fiber->isTerminated()) { $seen = $fiber->resume("resumed$n"); $n++; }
    return [$fiber->getReturn(), $n, (string) new Suspended];
}
function generated() { $name = new Name('yielded'); for ($i = 0; $i < 3; $i++) { yield 'y' . $name => $i . $name; } }
function deep() { $first = null; for ($i = 0; $i < 300; $i++) { $deep = new Deep; $deep->next = $first; $first = $deep; } return strlen("$first"); }

foreach ([new Name, new Child('parent'), new Nested, new Arguments, new Name(''), new Name('7')] as $object) { echo json_encode(casts($object)), "\n"; }
$referenced = new Referenced; echo json_encode(casts($referenced)), "\n"; var_dump($referenced);
echo json_encode(references()), "\n", json_encode(changing()), "\n";
failing(); gone();
echo json_encode(suspended()), "\n"; foreach (generated() as $key => $value) { echo "$key=$value\n"; }
echo deep(), "\n", Name::$calls, "\n";
$main = 'main'; $name = new Name; for ($i = 0; $i < 3; $i++) { $main = $main . $name; $main .= $name; $main = $name . $main; } echo $main, "\n";
set_error_handler(function ($level, $message) { echo "handler $message\n"; return true; });
class Warning { public function __toString(): string { return 'w' . $missing; } }
function warned() { $line = 'line'; for ($i = 0; $i < 2; $i++) { $line .= new Warning; $line = 'x' . new Warning; } return $line; }
echo warned(), "\n";
--EXPECT--
["name","aname","nameb","2name2","xnameynamez","linenamename","2name","name","namename","name!","name","xname1.5name1name","name",4,true,true]
["child of parent","achild of parent","child of parentb","2child of parent2","xchild of parentychild of parentz","linechild of parentchild of parent","2child of parent","child of parent","child of parentchild of parent","child of parent!","child of parent","xchild of parent1.5child of parent1child of parent","child of parent",15,true,false]
["[innerinnerinner]","a[innerinnerinner]","[innerinnerinner]b","2[innerinnerinner]2","x[innerinnerinner]y[innerinnerinner]z","line[innerinnerinner][innerinnerinner]","2[innerinnerinner]","[innerinnerinner]","[innerinnerinner][innerinnerinner]","[innerinnerinner]!","[innerinnerinner]","x[innerinnerinner]1.5[innerinnerinner]1[innerinnerinner]","[innerinnerinner]",17,true,false]
["arguments 0 0","aarguments 0 0","arguments 0 0b","2arguments 0 02","xarguments 0 0yarguments 0 0z","linearguments 0 0arguments 0 0","2arguments 0 0","arguments 0 0","arguments 0 0arguments 0 0","arguments 0 0!","arguments 0 0","xarguments 0 01.5arguments 0 01arguments 0 0","arguments 0 0",13,true,false]
["","a","b","22","xyz","line","2","","","!","","x1.51","",0,true,false]
["7","a7","7b","272","x7y7z","line77","27","7","77","7!","7","x71.5717","7",1,true,false]
["by reference","aby reference","by referenceb","2by reference2","xby referenceyby referencez","lineby referenceby reference","2by reference","by reference","by referenceby reference","by reference!","by reference","xby reference1.5by reference1by reference","by reference",12,true,false]
object(Referenced)#5 (1) {
  ["text"]=>
  string(12) "by reference"
}
["startref|refref|refref|ref","startref|refref|refref|ref",{"k":"elementrefrefref","ref":"ref2"},"startref|refref|refref|refref"]
["linechangedchanged++++changedchanged++++changedchanged++++","shared--changed-----changed-----changed---","plainchangedchangedchanged","plain","linechangedchanged++++changedchanged++++changedchanged++changed","changedshared--changed-----changed-----changed--"]
keptonce no text line 11 | Failing->__toString 65 0 | failing 102 0
old no text
old no text
finally
Object of class Without could not be converted to string
Object of class Without could not be converted to string
aArray
Array
Object of class ArrayObject could not be converted to string
Object of class ArrayObject could not be converted to string
string(1) "5"
string(2) "x5"
string(3) "1.5"
string(4) "x1.5"
string(1) "1"
string(2) "x1"
string(4) "text"
string(5) "xtext"
Loose::__toString(): Return value must be of type string, null returned
Loose::__toString(): Return value must be of type string, array returned
string(6) "object"
string(7) "xobject"
keptonce no text line 11 | Failing->__toString 65 0 | failing 102 0
old no text
old no text
finally
Object of class Without could not be converted to string
Object of class Without could not be converted to string
aArray
Array
Object of class ArrayObject could not be converted to string
Object of class ArrayObject could not be converted to string
string(1) "5"
string(2) "x5"
string(3) "1.5"
string(4) "x1.5"
string(1) "1"
string(2) "x1"
string(4) "text"
string(5) "xtext"
Loose::__toString(): Return value must be of type string, null returned
Loose::__toString(): Return value must be of type string, array returned
string(6) "object"
string(7) "xobject"
keptonce no text line 11 | Failing->__toString 65 0 | failing 102 0
old no text
old no text
finally
Object of class Without could not be converted to string
Object of class Without could not be converted to string
aArray
Array
Object of class ArrayObject could not be converted to string
Object of class ArrayObject could not be converted to string
string(1) "5"
string(2) "x5"
string(3) "1.5"
string(4) "x1.5"
string(1) "1"
string(2) "x1"
string(4) "text"
string(5) "xtext"
Loose::__toString(): Return value must be of type string, null returned
Loose::__toString(): Return value must be of type string, array returned
string(6) "object"
string(7) "xobject"
text concat 0
gone concat 0
gone cast 0
cast 0
gone appended 0
line appended 0
gone replaced 0
(replaced 0)
gone self 0
self 0!
gone casted 0
casted 0
gone in array 0
ain array 0
text concat 1
gone concat 1
gone cast 1
cast 1
gone appended 1
line appended 1
gone replaced 1
(replaced 1)
gone self 1
self 1!
gone casted 1
casted 1
gone in array 1
ain array 1
text concat 2
gone concat 2
gone cast 2
cast 2
gone appended 2
line appended 2
gone replaced 2
(replaced 2)
gone self 2
self 2!
gone casted 2
casted 2
gone in array 2
ain array 2
["fiber resumed82fiber resumed51fiber resumed20line fiber resumed0fiber resumed1fiber resumed3fiber resumed4fiber resumed6fiber resumed7",9,"no fiber"]
yyielded=0yielded
yyielded=1yielded
yyielded=2yielded
300
422
namenamenamemainnamenamenamenamenamename
handler Undefined variable $missing
handler Undefined variable $missing
handler Undefined variable $missing
handler Undefined variable $missing
xw
