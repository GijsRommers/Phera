--TEST--
What the constructors of exceptions store, messages that are objects, and constructors that are not public
--FILE--
<?php
// Which arguments an exception's constructor stores, and what a subclass may do with them.
class E extends Exception { protected $code = 5; protected $message = 'default'; }
class R extends Error { protected $code = 5; protected $message = 'default'; }
class X extends ErrorException { protected $code = 5; protected $message = 'default'; protected int $severity = 7; }
class Coded extends E { public $code = 'text'; }
function show($e) { echo var_export($e->getMessage(), true), ' ', var_export($e->getCode(), true), $e instanceof X ? ' ' . $e->getSeverity() . ' ' . basename($e->getFile(), '.php') . ' ' . $e->getLine() : '', "\n"; }
foreach ([E::class, R::class, X::class, Coded::class] as $class) {
    echo "$class\n";
    foreach ([[], ['m'], ['m', 0], ['m', 3], ['', 0], ['m', -1], ['m', false], ['m', true], ['code' => 0], ['code' => 4]] as $arguments) show(new $class(...$arguments));
    show(new $class('m', 0)); show(new $class('m', 3)); show(new $class('m')); show(new $class); $zero = 0; show(new $class('m', $zero));
}
show(new Exception('m', 0)); show(new Error('m', 0)); show(new RuntimeException('m', 0, new E('p')));
echo "ErrorException\n";
foreach ([['m', 0, 0], ['m', 0, 2], ['m', 0, 1, 'file.php'], ['m', 0, 1, 'file.php', 0], ['m', 0, 1, 'file.php', 4], ['m', 2, 1, 'file.php', null], ['m', 0, 1, null, 4]] as $arguments) show(new X(...$arguments));
echo "again\n";
$e = new E('a', 3, $first = new E('first')); $e->__construct('b', 0); show($e); $e->__construct(); show($e); $e->__construct(code: 0); show($e); $e->__construct('', 4, null); show($e); var_dump($e->getPrevious() === $first);
class Passes extends Exception { protected $code = 9; public function __construct($m, $c) { parent::__construct($m, $c); } }
for ($i = 0; $i < 3; $i++) try { throw new Passes('p', $i); } catch (Exception $e) { show($e); }

echo "messages\n";
class T extends Exception { function set($message) { $this->message = $message; return $this; } function refer(&$message) { $this->message = &$message; return $this; } }
class Text { function __construct(public $text) {} function __toString(): string { echo 'called '; return $this->text; } }
class Fails { function __toString(): string { throw new LogicException('inner'); } }
$t = new T;
var_dump($t->set(new Text('text'))->getMessage(), call_user_func([$t, 'getMessage']), [$t, 'getMessage'](), $t->getMessage(...)());
$text = new Text('referred'); var_dump($t->refer($text)->getMessage());
foreach ([5, 1.5, true, null, [1]] as $value) var_dump((new T)->set($value)->getMessage());
try { (new T)->set(new stdClass)->getMessage(); } catch (Error $e) { echo $e->getMessage(), "\n"; }
try { (new T)->set(new Fails)->getMessage(); } catch (LogicException $e) { echo $e->getMessage(), ' ', preg_replace('~/\S*/~', '', preg_replace('/\S+\.php/', 'file', $e->getTraceAsString())), "\n"; }

echo "redeclared and unset\n";
class Open extends Exception { public $message = 'open'; public $code = 3; public string $file = 'ff'; public int $line = 9; }
class Severe extends ErrorException { public $message = 'severe'; public int $severity = 7; }
class Bare extends Exception { function __construct() { unset($this->message, $this->code, $this->file, $this->line); } }
class Empty_ extends Error { function __construct() { unset($this->line); } }
for ($i = 0; $i < 2; $i++) { $e = new Open; echo $e->getMessage(), $e->getCode(), ' '; $e = new Open('given', 4); echo $e->message, $e->getMessage(), $e->code, $e->getCode(), ' '; echo basename($e->getFile(), '.php') === basename($e->file, '.php') && $e->file === __FILE__ ? 'file' : 'other', $e->getLine() - __LINE__, $e->line - __LINE__, ' '; $e = new Severe; echo $e->getMessage(), $e->severity, ' '; $e = new Severe('given', 0, 2); echo $e->message, $e->getSeverity(), "\n"; }
echo preg_replace('~/\S*/~', '', explode("\n", (string) new Open('shown'))[0]), "\n";
foreach ([new Bare, new Empty_] as $e) foreach (['getMessage', 'getCode', 'getFile', 'getLine'] as $getter) try { $value = $e->$getter(); echo $getter, ' ', $getter === 'getFile' ? 'file' : var_export($value, true), "\n"; } catch (Error $error) { echo $error->getMessage(), "\n"; }

echo "constructors\n";
class Hidden extends Exception { private function __construct(string $m) { parent::__construct($m, 1); } static function make($m) { return new self($m); } }
class Guarded extends Error { protected function __construct() {} static function make() { return new static; } }
trait Makes { private function __construct() {} static function make() { return new self; } }
class Made extends ErrorException { use Makes; }
show(Hidden::make('hidden')); show(Guarded::make()); echo get_class(Made::make()), "\n";
foreach (['Hidden', 'Guarded', 'Made'] as $class) try { new $class('x'); } catch (Error $e) { echo $e->getMessage(), "\n"; }
--EXPECTF--
E
'default' 5
'm' 5
'm' 5
'm' 3
'' 5
'm' -1
'm' 5
'm' 1
'' 5
'' 4
'm' 5
'm' 3
'm' 5
'default' 5
'm' 5
R
'default' 5
'm' 5
'm' 5
'm' 3
'' 5
'm' -1
'm' 5
'm' 1
'' 5
'' 4
'm' 5
'm' 3
'm' 5
'default' 5
'm' 5
X
'default' 5 1 constructor-arguments 10
'm' 5 1 constructor-arguments 10
'm' 5 1 constructor-arguments 10
'm' 3 1 constructor-arguments 10
'' 5 1 constructor-arguments 10
'm' -1 1 constructor-arguments 10
'm' 5 1 constructor-arguments 10
'm' 1 1 constructor-arguments 10
'' 5 1 constructor-arguments 10
'' 4 1 constructor-arguments 10
'm' 5 1 constructor-arguments 11
'm' 3 1 constructor-arguments 11
'm' 5 1 constructor-arguments 11
'default' 5 1 constructor-arguments 11
'm' 5 1 constructor-arguments 11
Coded
'default' 'text'
'm' 'text'
'm' 'text'
'm' 3
'' 'text'
'm' -1
'm' 'text'
'm' 1
'' 'text'
'' 4
'm' 'text'
'm' 3
'm' 'text'
'default' 'text'
'm' 'text'
'm' 0
'm' 0
'm' 0
ErrorException
'm' 5 0 constructor-arguments 15
'm' 5 2 constructor-arguments 15
'm' 5 1 file 0
'm' 5 1 file 0
'm' 5 1 file 4
'm' 2 1 file 0
'm' 5 1 constructor-arguments 4
again
'b' 3
'b' 3
'' 3
'' 4
bool(true)
'p' 9
'p' 1
'p' 2
messages
called called called called string(4) "text"
string(4) "text"
string(4) "text"
string(4) "text"
called string(8) "referred"
string(1) "5"
string(3) "1.5"
string(1) "1"
string(0) ""

Warning: Array to string conversion in %s on line 28
string(5) "Array"
Object of class stdClass could not be converted to string
inner #0 [internal function]: Fails->__toString()
#1 file(30): Exception->getMessage()
#2 {main}
redeclared and unset
open3 givengiven44 file00 severe1 given2
open3 givengiven44 file00 severe1 given2
Open: shown in constructor-arguments.php:38

Warning: Undefined property: Bare::$message in %s on line 39
getMessage ''

Warning: Undefined property: Bare::$code in %s on line 39
getCode NULL
Typed property Exception::$file must not be accessed before initialization
Typed property Exception::$line must not be accessed before initialization
getMessage ''
getCode 0
getFile file
Typed property Error::$line must not be accessed before initialization
constructors
'hidden' 1
'' 0
Made
Call to private Hidden::__construct() from global scope
Call to protected Guarded::__construct() from global scope
Call to private Made::__construct() from global scope
