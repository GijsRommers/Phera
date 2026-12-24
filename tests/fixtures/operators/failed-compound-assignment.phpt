--TEST--
What stays behind when the operator of a compound assignment throws
--FILE--
<?php
// What `$place += $value` leaves behind when the operator throws.
function attempt(string $title, callable $code): void { echo "-- $title\n"; try { $code(); } catch (Throwable $error) { do { echo get_class($error), ": ", $error->getMessage(), "\n"; } while ($error = $error->getPrevious()); } }
class Typed {
    public int $int = 3; public ?int $maybe = 3; public float $float = 1.5; public int|float $number = 2;
    public int|string $either = 'u'; public string $text = 'x'; public bool $flag = true; public array $list = [1];
    public mixed $mixed = 5; public $free = 5; public private(set) int $guarded = 3;
    public int $hooked = 4 { set { echo "hook\n"; $this->hooked = $value; } }
    public static int $count = 3; public static ?array $names = ['a'];
}
$names = ['int', 'maybe', 'float', 'number', 'either', 'text', 'flag', 'list', 'mixed', 'free', 'guarded', 'hooked'];
foreach ($names as $name) {
    $typed = new Typed;
    $other = is_array($typed->$name) ? 1 : [1];
    attempt("\$typed->$name +=", function () use ($typed, $name, $other) { $typed->$name += $other; });
    var_dump($typed->$name);
    if ($name === 'guarded' || $name === 'hooked') continue;
    $typed = new Typed;
    $reference = &$typed->$name;
    attempt("reference to \$typed->$name", function () use (&$reference, $other) { $reference += $other; });
    var_dump($typed->$name);
    unset($reference);
}
attempt('static int', function () { Typed::$count += [1]; });
attempt('static array', function () { Typed::$names *= 2; });
var_dump(Typed::$count, Typed::$names);
foreach (['%', '<<', '/'] as $operator) {
    $typed = new Typed;
    attempt("int $operator=", function () use ($typed, $operator) { eval("\$typed->int $operator= " . ($operator === '<<' ? -1 : 0) . ';'); });
    var_dump($typed->int);
}
attempt('text .= object', function () { global $typed; $typed->text .= new Typed; });
var_dump($typed->text);

echo "missing places\n";
set_error_handler(function ($level, $message) { echo "warning: $message\n"; return true; });
class Open { public $any; public array $list = []; public static $shared; }
attempt('element', function () { $list = [1]; try { $list['k'] += [1]; } finally { echo json_encode($list), "\n"; } });
attempt('nested element', function () { $list = [1]; try { $list['k']['l'] -= [1]; } finally { echo json_encode($list), "\n"; } });
attempt('appended element', function () { $list = []; try { $list['k'][] += [1]; } finally { echo json_encode($list), "\n"; } });
attempt('missing variable', function () { try { $list['k'] += [1]; } finally { echo json_encode($list), "\n"; } });
attempt('element there', function () { $list = ['k' => 1]; try { $list['k'] %= 0; } finally { echo json_encode($list), "\n"; } });
attempt('element of a property', function () { $open = new Open; try { $open->list['k']['l'] += [1]; } finally { echo json_encode($open), "\n"; } });
attempt('element of null', function () { $open = new Open; try { $open->any['k'] += [1]; } finally { echo json_encode($open), "\n"; } });
attempt('missing property', function () { $open = new Open; try { $open->new += [1]; } finally { echo json_encode($open), "\n"; } });
attempt('element of a static property', function () { try { Open::$shared['k'] += [1]; } finally { echo json_encode(Open::$shared), "\n"; } });
--EXPECT--
-- $typed->int +=
TypeError: Unsupported operand types: int + array
int(0)
-- reference to $typed->int
TypeError: Unsupported operand types: int + array
int(0)
-- $typed->maybe +=
TypeError: Unsupported operand types: int + array
int(0)
-- reference to $typed->maybe
TypeError: Unsupported operand types: int + array
int(0)
-- $typed->float +=
TypeError: Unsupported operand types: float + array
float(0)
-- reference to $typed->float
TypeError: Unsupported operand types: float + array
float(0)
-- $typed->number +=
TypeError: Unsupported operand types: int + array
int(0)
-- reference to $typed->number
TypeError: Unsupported operand types: int + array
int(0)
-- $typed->either +=
TypeError: Unsupported operand types: string + array
int(0)
-- reference to $typed->either
TypeError: Unsupported operand types: string + array
int(0)
-- $typed->text +=
TypeError: Unsupported operand types: string + array
string(1) "x"
-- reference to $typed->text
TypeError: Cannot assign null to reference held by property Typed::$text of type string
TypeError: Unsupported operand types: string + array
string(1) "x"
-- $typed->flag +=
TypeError: Unsupported operand types: bool + array
bool(true)
-- reference to $typed->flag
TypeError: Cannot assign null to reference held by property Typed::$flag of type bool
TypeError: Unsupported operand types: bool + array
bool(true)
-- $typed->list +=
TypeError: Unsupported operand types: array + int
array(1) {
  [0]=>
  int(1)
}
-- reference to $typed->list
TypeError: Cannot assign null to reference held by property Typed::$list of type array
TypeError: Unsupported operand types: array + int
array(1) {
  [0]=>
  int(1)
}
-- $typed->mixed +=
TypeError: Unsupported operand types: int + array
int(0)
-- reference to $typed->mixed
TypeError: Unsupported operand types: int + array
int(0)
-- $typed->free +=
TypeError: Unsupported operand types: int + array
int(5)
-- reference to $typed->free
TypeError: Unsupported operand types: int + array
int(5)
-- $typed->guarded +=
TypeError: Unsupported operand types: int + array
int(3)
-- $typed->hooked +=
TypeError: Unsupported operand types: int + array
int(4)
-- static int
TypeError: Unsupported operand types: int + array
-- static array
TypeError: Unsupported operand types: array * int
int(0)
array(1) {
  [0]=>
  string(1) "a"
}
-- int %=
DivisionByZeroError: Modulo by zero
int(0)
-- int <<=
ArithmeticError: Bit shift by negative number
int(0)
-- int /=
DivisionByZeroError: Division by zero
int(0)
-- text .= object
Error: Object of class Typed could not be converted to string
string(1) "x"
missing places
-- element
warning: Undefined array key "k"
{"0":1,"k":null}
TypeError: Unsupported operand types: null + array
-- nested element
warning: Undefined array key "k"
warning: Undefined array key "l"
{"0":1,"k":{"l":null}}
TypeError: Unsupported operand types: null - array
-- appended element
warning: Undefined array key "k"
{"k":[null]}
TypeError: Unsupported operand types: null + array
-- missing variable
warning: Undefined variable $list
warning: Undefined array key "k"
{"k":null}
TypeError: Unsupported operand types: null + array
-- element there
{"k":1}
DivisionByZeroError: Modulo by zero
-- element of a property
warning: Undefined array key "k"
warning: Undefined array key "l"
{"any":null,"list":{"k":{"l":null}}}
TypeError: Unsupported operand types: null + array
-- element of null
warning: Undefined array key "k"
{"any":{"k":null},"list":[]}
TypeError: Unsupported operand types: null + array
-- missing property
warning: Creation of dynamic property Open::$new is deprecated
warning: Undefined property: Open::$new
{"any":null,"list":[],"new":null}
TypeError: Unsupported operand types: null + array
-- element of a static property
warning: Undefined array key "k"
{"k":null}
TypeError: Unsupported operand types: null + array
