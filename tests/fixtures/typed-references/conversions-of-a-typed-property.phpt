--TEST--
A by-reference parameter or result converts nothing that a typed property holds
--FILE--
<?php
class Typed
{
    public int $number = 1;
    public ?string $text = '5';
    public static int $shared = 2;
    public int|float $either = 1;
    public float $float = 1.5;
    public bool $flag = true;
    public $plain = 1;
    public array $list = ['a' => 1];
    public ?int $none = null;
    public function &string(string $name): string { return $this->$name; }
    public function &float(string $name): float { return $this->$name; }
    public function &int(string $name): ?int { return $this->$name; }
    public static function &shared(): string { return self::$shared; }
    public function &finally(): string { try { return $this->number; } finally { echo "finally\n"; } }
}
class Text { public function __toString(): string { return 'text'; } }
class Holder { public Text|string $text; }
function string(string &$value) { $value .= '!'; return $value; }
function float(float &$value) { $value += 1; return $value; }
function int(?int &$value) { $value = 7; return $value; }
function either(int|string &$value) { return $value; }
function all(string &...$values) { foreach ($values as &$value) { $value .= '.'; } return $values; }
function attempt(callable $call)
{
    for ($i = 0; $i < 2; $i++) {
        try { echo json_encode($call()), "\n"; } catch (TypeError $e) { echo preg_replace('/, called in .*/', '', $e->getMessage()), "\n"; }
    }
}
$typed = new Typed;
foreach (['number', 'text', 'either', 'float', 'flag', 'plain', 'none'] as $name) {
    echo "$name\n";
    attempt(fn() => string($typed->$name));
    attempt(fn() => float($typed->$name));
    attempt(fn() => int($typed->$name));
    attempt(fn() => either($typed->$name));
    attempt(fn() => all($typed->$name));
    attempt(fn() => call_user_func_array('string', [&$typed->$name]));
    attempt(fn() => $typed->string($name));
    attempt(fn() => $typed->float($name));
    attempt(fn() => $typed->int($name));
    var_dump($typed->$name);
}
echo "others\n";
attempt(fn() => string(Typed::$shared)); attempt(fn() => Typed::shared()); var_dump(Typed::$shared);
attempt(fn() => string($typed->list['a'])); var_dump($typed->list);
attempt(fn() => $typed->finally());
$holder = new Holder; $holder->text = new Text; attempt(fn() => string($holder->text)); var_dump($holder);
$number = 3; $alias = &$number; attempt(fn() => string($number)); attempt(function () use (&$number) { return string($number); }); var_dump($number);
$own = 4; $bound = &$own; $typed->plain = &$bound; attempt(fn() => string($typed->plain)); var_dump($own);
$copy = $typed->number; attempt(function () use (&$copy) { return string($copy); }); var_dump($copy, $typed->number);
--EXPECT--
number
string(): Argument #1 ($value) must be of type string, int given
string(): Argument #1 ($value) must be of type string, int given
float(): Argument #1 ($value) must be of type float, int given
float(): Argument #1 ($value) must be of type float, int given
7
7
7
7
all(): Argument #1 must be of type string, int given
all(): Argument #1 must be of type string, int given
string(): Argument #1 ($value) must be of type string, int given
string(): Argument #1 ($value) must be of type string, int given
Typed::string(): Return value must be of type string, int returned
Typed::string(): Return value must be of type string, int returned
Typed::float(): Return value must be of type float, int returned
Typed::float(): Return value must be of type float, int returned
7
7
int(7)
text
"5!"
"5!!"
float(): Argument #1 ($value) must be of type float, string given
float(): Argument #1 ($value) must be of type float, string given
int(): Argument #1 ($value) must be of type ?int, string given
int(): Argument #1 ($value) must be of type ?int, string given
"5!!"
"5!!"
["5!!."]
["5!!.."]
"5!!..!"
"5!!..!!"
"5!!..!!"
"5!!..!!"
Typed::float(): Return value must be of type float, string returned
Typed::float(): Return value must be of type float, string returned
Typed::int(): Return value must be of type ?int, string returned
Typed::int(): Return value must be of type ?int, string returned
string(7) "5!!..!!"
either
string(): Argument #1 ($value) must be of type string, int given
string(): Argument #1 ($value) must be of type string, int given
float(): Argument #1 ($value) must be of type float, int given
float(): Argument #1 ($value) must be of type float, int given
7
7
7
7
all(): Argument #1 must be of type string, int given
all(): Argument #1 must be of type string, int given
string(): Argument #1 ($value) must be of type string, int given
string(): Argument #1 ($value) must be of type string, int given
Typed::string(): Return value must be of type string, int returned
Typed::string(): Return value must be of type string, int returned
Typed::float(): Return value must be of type float, int returned
Typed::float(): Return value must be of type float, int returned
7
7
int(7)
float
string(): Argument #1 ($value) must be of type string, float given
string(): Argument #1 ($value) must be of type string, float given
2.5
3.5
int(): Argument #1 ($value) must be of type ?int, float given
int(): Argument #1 ($value) must be of type ?int, float given
either(): Argument #1 ($value) must be of type string|int, float given
either(): Argument #1 ($value) must be of type string|int, float given
all(): Argument #1 must be of type string, float given
all(): Argument #1 must be of type string, float given
string(): Argument #1 ($value) must be of type string, float given
string(): Argument #1 ($value) must be of type string, float given
Typed::string(): Return value must be of type string, float returned
Typed::string(): Return value must be of type string, float returned
3.5
3.5
Typed::int(): Return value must be of type ?int, float returned
Typed::int(): Return value must be of type ?int, float returned
float(3.5)
flag
string(): Argument #1 ($value) must be of type string, true given
string(): Argument #1 ($value) must be of type string, true given
float(): Argument #1 ($value) must be of type float, true given
float(): Argument #1 ($value) must be of type float, true given
int(): Argument #1 ($value) must be of type ?int, true given
int(): Argument #1 ($value) must be of type ?int, true given
either(): Argument #1 ($value) must be of type string|int, true given
either(): Argument #1 ($value) must be of type string|int, true given
all(): Argument #1 must be of type string, true given
all(): Argument #1 must be of type string, true given
string(): Argument #1 ($value) must be of type string, true given
string(): Argument #1 ($value) must be of type string, true given
Typed::string(): Return value must be of type string, true returned
Typed::string(): Return value must be of type string, true returned
Typed::float(): Return value must be of type float, true returned
Typed::float(): Return value must be of type float, true returned
Typed::int(): Return value must be of type ?int, true returned
Typed::int(): Return value must be of type ?int, true returned
bool(true)
plain
"1!"
"1!!"
float(): Argument #1 ($value) must be of type float, string given
float(): Argument #1 ($value) must be of type float, string given
int(): Argument #1 ($value) must be of type ?int, string given
int(): Argument #1 ($value) must be of type ?int, string given
"1!!"
"1!!"
["1!!."]
["1!!.."]
"1!!..!"
"1!!..!!"
"1!!..!!"
"1!!..!!"
Typed::float(): Return value must be of type float, string returned
Typed::float(): Return value must be of type float, string returned
Typed::int(): Return value must be of type ?int, string returned
Typed::int(): Return value must be of type ?int, string returned
string(7) "1!!..!!"
none
string(): Argument #1 ($value) must be of type string, null given
string(): Argument #1 ($value) must be of type string, null given
float(): Argument #1 ($value) must be of type float, null given
float(): Argument #1 ($value) must be of type float, null given
7
7
7
7
all(): Argument #1 must be of type string, int given
all(): Argument #1 must be of type string, int given
string(): Argument #1 ($value) must be of type string, int given
string(): Argument #1 ($value) must be of type string, int given
Typed::string(): Return value must be of type string, int returned
Typed::string(): Return value must be of type string, int returned
Typed::float(): Return value must be of type float, int returned
Typed::float(): Return value must be of type float, int returned
7
7
int(7)
others
string(): Argument #1 ($value) must be of type string, int given
string(): Argument #1 ($value) must be of type string, int given
Typed::shared(): Return value must be of type string, int returned
Typed::shared(): Return value must be of type string, int returned
int(2)
"1!"
"1!!"
array(1) {
  ["a"]=>
  string(3) "1!!"
}
finally
Typed::finally(): Return value must be of type string, int returned
finally
Typed::finally(): Return value must be of type string, int returned
string(): Argument #1 ($value) must be of type string, Text given
string(): Argument #1 ($value) must be of type string, Text given
object(Holder)#2 (1) {
  ["text"]=>
  object(Text)#3 (0) {
  }
}
"3!"
"3!"
"3!"
"3!!"
string(3) "3!!"
"4!"
"4!!"
string(3) "4!!"
"7!"
"7!!"
string(3) "7!!"
int(7)
