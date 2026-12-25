--TEST--
Exceptions: finally, properties, previous and handlers
--FILE--
<?php
class Loud { function __construct(public $n) {} function __destruct() { echo "~$this->n "; } }
function f1($n) { try { if ($n == 1) throw new Exception('a'); if ($n == 2) return 'ret'; echo 'body '; } catch (Exception $e) { echo 'catch '; if ($n == 1) return 'from catch'; } finally { echo 'finally '; } return 'end'; }
foreach ([0, 1, 2] as $n) echo f1($n), "\n";
function f2() { foreach ([1, 2, 3] as $i) { try { if ($i == 2) continue; if ($i == 3) break; echo "b$i "; } finally { echo "f$i "; } } return 'done'; }
echo f2(), "\n";
function f3() { try { try { throw new Exception('one'); } finally { throw new Exception('two'); } } catch (Exception $e) { return $e->getMessage() . '<' . $e->getPrevious()->getMessage(); } }
echo f3(), "\n";
function f4() { try { throw new Exception('lost'); } finally { return 'override'; } } echo f4(), "\n";
function f5() { for ($i = 0; $i < 3; $i++) { try { throw new Exception("e$i"); } catch (Exception $e) { echo $e->getMessage(), ' '; continue; } finally { echo "[$i] "; } echo 'never'; } return $i; } echo f5(), "\n";
function f6() { try { try { throw new TypeError('t'); } catch (RuntimeException | LogicException $e) { echo 'no'; } finally { echo 'inner '; } } catch (Error $e) { return get_class($e); } } echo f6(), "\n";
function f7() { $r = 1; try { return $r; } finally { $r = 2; echo 'x'; } } echo f7(), "\n";
function nested($d) { try { if ($d) nested($d - 1); else throw new Exception('deep'); } finally { echo $d; } } try { nested(5); } catch (Exception $e) { echo ' ', $e->getMessage(), ' ', count($e->getTrace()), "\n"; }
// destructors while unwinding
function d1() { $l = new Loud('d1'); d2(new Loud('arg')); } function d2($x) { $m = new Loud('d2'); throw new Exception('unwind'); }
try { d1(); } catch (Exception $e) { echo 'caught '; } unset($e); echo "|\n";
class Bad { function __construct() { throw new Exception('ctor'); } function __destruct() { echo 'never'; } }
try { $b = new Bad; } catch (Exception $e) { echo $e->getMessage(), isset($b) ? 'set' : 'unset', "|\n"; }
class ThrowD { function __destruct() { throw new Exception('dtor'); } }
function td() { $t = new ThrowD; throw new Exception('orig'); } try { td(); } catch (Exception $e) { echo $e->getMessage(), '<', $e->getPrevious()?->getMessage(), "|\n"; }
try { $t = new ThrowD; $t = null; } catch (Exception $e) { echo $e->getMessage(), "|\n"; }
// throw in arguments, loops, expressions
function boom($m = 'boom') { throw new Exception($m); }
foreach ([1, 2] as $v) { foreach ([3, 4] as $w) { try { echo strlen('a' . boom("$v$w")); } catch (Exception $e) { echo $e->getMessage(), ' '; } } } echo "\n";
$a = [1]; try { $a[] = boom(); } catch (Exception $e) {} try { $a['k'] = [1, boom()]; } catch (Exception $e) {} echo json_encode($a), "\n";
$s = 'x'; try { $s .= boom(); } catch (Exception $e) { echo $s, "\n"; }
$n = null; echo $n ?? (function () { try { boom('q'); } catch (Exception $e) { return $e->getMessage(); } })(), "\n";
try { @boom('silenced'); } catch (Exception $e) { echo $e->getMessage(), error_reporting(), "\n"; }
function m($x) { return match (true) { $x > 1 => throw new RangeException('m'), default => 'ok' }; } echo m(1); try { m(2); } catch (RangeException $e) { echo $e->getMessage(), "\n"; }
try { echo match (5) { 1 => 2 }; } catch (\UnhandledMatchError $e) { echo $e->getMessage(), "\n"; }
// rethrow keeps the trace; same object
function re($e) { throw $e; } $o = new Exception('same'); $line = $o->getLine(); try { re($o); } catch (Exception $p) { var_dump($p === $o, $p->getLine() === $line, count($p->getTrace())); }
try { throw 'str'; } catch (Error $e) { echo $e->getMessage(), "\n"; } try { throw new stdClass; } catch (Error $e) { echo $e->getMessage(), "\n"; }
// handlers
set_error_handler(function ($no, $msg, $file, $line) { throw new ErrorException($msg, 0, $no, $file, $line); });
function warns() { return $undefined + 1; } try { warns(); } catch (ErrorException $e) { echo $e->getMessage(), $e->getSeverity(), ' ', $e->getTrace()[0]['function'], ' ', $e->getTrace()[1]['function'], "\n"; }
try { $r = [1][5]; } catch (ErrorException $e) { echo $e->getMessage(), "\n"; } try { echo (string) [] ; } catch (ErrorException $e) { echo $e->getMessage(), "\n"; }
try { file_get_contents('/nope/x'); } catch (ErrorException $e) { echo $e->getMessage(), ' ', $e->getTrace()[1]['function'], "\n"; } restore_error_handler();
// fields
class Pub extends Exception { public $code = 'str'; protected $message = 'preset'; public $file2; }
$p = new Pub; var_dump($p->getMessage(), $p->getCode()); $p = new Pub('given', 5); var_dump($p->getMessage(), $p->getCode(), $p->code);
class Un extends Exception { function __construct() { unset($this->message); } function m() { $this->message = [1]; $this->line = 99; return $this; } } $u = new Un; var_dump(@$u->getMessage()); var_dump($u->m()->getMessage(), $u->getLine());
class NoParent extends Exception { function __construct(public $z) {} } $np = new NoParent(1); var_dump($np->getMessage(), $np->getCode(), $np->getPrevious());
try { new Exception([]); } catch (TypeError $e) { echo $e->getMessage(), "\n"; } try { new Exception('a', 'b'); } catch (TypeError $e) { echo $e->getMessage(), "\n"; } try { new Exception('a', 1, new stdClass); } catch (TypeError $e) { echo $e->getMessage(), "\n"; } try { new Exception(1, 2, null, 4); } catch (Error $e) { echo $e->getMessage(), "\n"; }
$e = new Exception(123, 4.0); var_dump($e->getMessage(), $e->getCode()); $e = new Exception(code: 9); var_dump($e->getMessage(), $e->getCode()); $e = new Error(previous: $p); var_dump($e->getPrevious() === $p);
$e->__construct('again', 1); var_dump($e->getMessage(), $e->getPrevious() === $p);
class S { function __toString() { return 'strable'; } } var_dump((new Exception(new S))->getMessage());
print_r(new Exception('dump')); echo str_replace("\0", '~', print_r((array) new LogicException('arr', 2), true)); echo serialize(new Exception('ser')) === '' ? '' : 'ser ok', "\n"; var_dump(new Exception('x') == new Exception('x')); $c = (function () { try { clone new Exception; } catch (Error $e) { return $e->getMessage(); } })(); echo $c, "\n";
echo new Exception('str', 3, new Error('prev')), "\n";
$g = (function () { try { yield 1; } catch (Exception $e) { yield $e->getMessage(); } })(); $g->current(); echo $g->throw(new Exception('into')), "\n";
set_exception_handler(function ($e) { echo 'handler: ', $e->getMessage(), "\n"; throw new Exception('from handler', 0, $e); });
register_shutdown_function(function () { echo "shutdown\n"; });
function last($x) { throw new RuntimeException('uncaught', 0, new Exception('inner')); } last(new Loud('z'));
--EXPECTF--
body finally end
catch finally from catch
finally ret
b1 f1 f2 f3 done
two<one
override
e0 [0] e1 [1] e2 [2] 3
inner TypeError
x1
012345 deep 6
~d2 ~d1 caught ~arg |
ctorunset|
dtor<orig|
dtor|
13 14 23 24 
[1]
x
q
silenced30719
okm
Unhandled match case 5
bool(true)
bool(true)
int(0)
Can only throw objects
Cannot throw objects that do not implement Throwable
Undefined variable $undefined2 {closure:%s:35} warns
Undefined array key 5
Array to string conversion
file_get_contents(/nope/x): Failed to open stream: No such file or directory file_get_contents
string(6) "preset"
string(3) "str"
string(5) "given"
int(5)
int(5)
string(0) ""

Warning: Array to string conversion in %s on line 42
string(5) "Array"
int(99)
string(0) ""
int(0)
NULL
Exception::__construct(): Argument #1 ($message) must be of type string, array given
Exception::__construct(): Argument #2 ($code) must be of type int, string given
Exception::__construct(): Argument #3 ($previous) must be of type ?Throwable, stdClass given
Exception::__construct() expects at most 3 arguments, 4 given
string(3) "123"
int(4)
string(0) ""
int(9)
bool(true)
string(5) "again"
bool(true)
string(7) "strable"
Exception Object
(
    [message:protected] => dump
    [string:Exception:private] => 
    [code:protected] => 0
    [file:protected] => %s
    [line:protected] => 48
    [trace:Exception:private] => Array
        (
        )

    [previous:Exception:private] => 
)
Array
(
    [~*~message] => arr
    [~Exception~string] => 
    [~*~code] => 2
    [~*~file] => %s
    [~*~line] => 48
    [~Exception~trace] => Array
        (
        )

    [~Exception~previous] => 
)
ser ok
bool(true)
Trying to clone an uncloneable object of class Exception
Error: prev in %s:49
Stack trace:
#0 {main}

Next Exception: str in %s:49
Stack trace:
#0 {main}
into
handler: uncaught

Fatal error: Uncaught Exception: inner in %s:53
Stack trace:
#0 %s(53): last(Object(Loud))
#1 {main}

Next RuntimeException: uncaught in %s:53
Stack trace:
#0 %s(53): last(Object(Loud))
#1 {main}

Next Exception: from handler in %s:51
Stack trace:
#0 [internal function]: {closure:%s:51}(Object(RuntimeException))
#1 {main}
  thrown in %s on line 51
shutdown
~z
