--TEST--
#[Deprecated] and #[NoDiscard] are reported before an argument is refused or converted
--FILE--
<?php
ini_set('zend.exception_string_param_max_len', '0');
function trace(array $frames): string {
    return implode(' < ', array_map(fn($f) => ($f['class'] ?? '') . ($f['type'] ?? '') . $f['function'] . '(' . count($f['args'] ?? []) . '):' . ($f['line'] ?? '-'), $frames));
}
class Handlers {
    public static bool $throw = false;
    static function handle(int $level, string $message, string $file, int $line): bool {
        echo '  ', $level, ' ', $message, ' @', $line, "\n    ", trace(debug_backtrace()), "\n";
        if (self::$throw) {
            throw new ErrorException($message, 0, $level, $file, $line);
        }
        return true;
    }
}
class Text {
    function __toString(): string { echo "  __toString runs\n"; return 'text'; }
    function __destruct() { echo "  Text is gone\n"; }
}
#[Deprecated] function typed(int $a, int $b = 0) { echo "  typed runs $a\n"; return $a; }
#[Deprecated] function text(string $a) { echo "  text runs $a\n"; return $a; }
#[Deprecated] function named($a, $b) { echo "  named runs\n"; }
#[Deprecated] function several(int ...$all) { echo "  several runs\n"; }
#[Deprecated] function numbers(int $a) { echo "  numbers starts\n"; yield $a; }
#[Deprecated('no'), NoDiscard('but use it')] function both(int $a) { return $a; }
#[NoDiscard] function keep(int $a) { return $a; }
class Shop {
    #[Deprecated] function __construct(public int $n = 1) { echo "  constructor runs\n"; }
    #[Deprecated] function method(int $a) { echo "  method runs\n"; return $a; }
    #[Deprecated] static function make(int $a) { echo "  static runs\n"; return $a; }
    #[Deprecated] function __invoke(int $a) { echo "  invoke runs\n"; return $a; }
}
class Quiet {
    #[Deprecated] function method(int $a) { return $a; }
    function __destruct() { echo "  Quiet is gone\n"; }
}
function all(): array {
    return [
        'function, wrong' => function () { typed('x'); },
        'function, missing' => function () { return typed(); },
        'function, converted' => function () { return typed('7'); },
        'function, reported conversion' => function () { return typed(1.5); },
        'function, second wrong' => function () { return typed(1.5, 'x'); },
        'object to text' => function () { return text(new Text); },
        'object for a number' => function () { return typed(new Text); },
        'not passed' => function () { named(b: 1); },
        'unknown name' => function () { named(c: 1); },
        'by name' => function () { named(b: 1, a: 2); },
        'variadic' => function () { several(1, 'x', 3); },
        'generator' => function () { foreach (numbers('x') as $n) { echo $n; } },
        'both' => function () { both('x'); },
        'both, used' => function () { return both('x'); },
        'no discard' => function () { keep('x'); },
        'no discard, missing' => function () { keep(); },
        'constructor' => function () { return new Shop('x'); },
        'method' => function () { return (new Shop)->method(); },
        'static' => function () { return Shop::make('x'); },
        'object called' => function () { $shop = new Shop; return $shop('x'); },
        'closure' => function () { return (#[Deprecated] fn(int $a) => $a)('x'); },
        'first class' => function () { $typed = typed(...); return $typed('x'); },
        'array_map' => function () { return array_map('typed', ['1', '7']); },
        'array_map, text' => function () { return array_map('text', [new Text]); },
        'call_user_func' => function () { return call_user_func('typed', 'x'); },
        'call_user_func, missing' => function () { return call_user_func('typed'); },
        'unpacked' => function () { return typed(...['x']); },
        'reflection' => function () { return (new ReflectionFunction('typed'))->invoke('x'); },
        'silenced' => function () { return @typed('x'); },
        'finally' => function () { try { typed('x'); } finally { echo "  finally\n"; } },
        'let go of' => function () { return (new Quiet)->method('x'); },
        'let go of, missing' => function () { return (new Quiet)->method(); },
        'argument let go of' => function () { return typed('x', new Text); },
    ];
}
function run(): void {
    foreach (all() as $name => $call) {
        echo "$name\n";
        try {
            $call();
        } catch (Throwable $e) {
            echo '  ', get_class($e), ': ', str_replace(__FILE__, 'FILE', $e->getMessage()), ' @', $e->getLine(), "\n    ", trace($e->getTrace()), "\n";
            if ($e->getPrevious()) { echo '    after ', $e->getPrevious()->getMessage(), "\n"; }
        }
        unset($e);
    }
}
echo "== no handler\n";
run();
echo "== handler\n";
set_error_handler([Handlers::class, 'handle']);
run();
echo "== throwing handler\n";
Handlers::$throw = true;
run();
--EXPECTF--
== no handler
function, wrong

Deprecated: Function typed() is deprecated in %s on line 39
  TypeError: typed(): Argument #1 ($a) must be of type int, string given, called in FILE on line 39 @20
    typed(1):39 < {closure:all():39}(0):78 < run(0):87
function, missing

Deprecated: Function typed() is deprecated in %s on line 40
  ArgumentCountError: Too few arguments to function typed(), 0 passed in FILE on line 40 and at least 1 expected @20
    typed(0):40 < {closure:all():40}(0):78 < run(0):87
function, converted

Deprecated: Function typed() is deprecated in %s on line 41
  typed runs 7
function, reported conversion

Deprecated: Function typed() is deprecated in %s on line 42

Deprecated: Implicit conversion from float 1.5 to int loses precision in %s on line 20
  typed runs 1
function, second wrong

Deprecated: Function typed() is deprecated in %s on line 43

Deprecated: Implicit conversion from float 1.5 to int loses precision in %s on line 20
  TypeError: typed(): Argument #2 ($b) must be of type int, string given, called in FILE on line 43 @20
    typed(2):43 < {closure:all():43}(0):78 < run(0):87
object to text

Deprecated: Function text() is deprecated in %s on line 44
  __toString runs
  Text is gone
  text runs text
object for a number

Deprecated: Function typed() is deprecated in %s on line 45
  TypeError: typed(): Argument #1 ($a) must be of type int, Text given, called in FILE on line 45 @20
    typed(1):45 < {closure:all():45}(0):78 < run(0):87
  Text is gone
not passed
  ArgumentCountError: named(): Argument #1 ($a) not passed @22
    named(2):46 < {closure:all():46}(0):78 < run(0):87
unknown name
  Error: Unknown named parameter $c @47
    {closure:all():47}(0):78 < run(0):87
by name

Deprecated: Function named() is deprecated in %s on line 48
  named runs
variadic

Deprecated: Function several() is deprecated in %s on line 49
  TypeError: several(): Argument #2 must be of type int, string given, called in FILE on line 49 @23
    several(3):49 < {closure:all():49}(0):78 < run(0):87
generator

Deprecated: Function numbers() is deprecated in %s on line 50
  TypeError: numbers(): Argument #1 ($a) must be of type int, string given, called in FILE on line 50 @24
    numbers(1):50 < {closure:all():50}(0):78 < run(0):87
both

Deprecated: Function both() is deprecated, no in %s on line 51

Warning: The return value of function both() should either be used or intentionally ignored by casting it as (void), but use it in %s on line 51
  TypeError: both(): Argument #1 ($a) must be of type int, string given, called in FILE on line 51 @25
    both(1):51 < {closure:all():51}(0):78 < run(0):87
both, used

Deprecated: Function both() is deprecated, no in %s on line 52
  TypeError: both(): Argument #1 ($a) must be of type int, string given, called in FILE on line 52 @25
    both(1):52 < {closure:all():52}(0):78 < run(0):87
no discard

Warning: The return value of function keep() should either be used or intentionally ignored by casting it as (void) in %s on line 53
  TypeError: keep(): Argument #1 ($a) must be of type int, string given, called in FILE on line 53 @26
    keep(1):53 < {closure:all():53}(0):78 < run(0):87
no discard, missing

Warning: The return value of function keep() should either be used or intentionally ignored by casting it as (void) in %s on line 54
  ArgumentCountError: Too few arguments to function keep(), 0 passed in FILE on line 54 and exactly 1 expected @26
    keep(0):54 < {closure:all():54}(0):78 < run(0):87
constructor

Deprecated: Method Shop::__construct() is deprecated in %s on line 55
  TypeError: Shop::__construct(): Argument #1 ($n) must be of type int, string given, called in FILE on line 55 @28
    Shop->__construct(1):55 < {closure:all():55}(0):78 < run(0):87
method

Deprecated: Method Shop::__construct() is deprecated in %s on line 56
  constructor runs

Deprecated: Method Shop::method() is deprecated in %s on line 56
  ArgumentCountError: Too few arguments to function Shop::method(), 0 passed in FILE on line 56 and exactly 1 expected @29
    Shop->method(0):56 < {closure:all():56}(0):78 < run(0):87
static

Deprecated: Method Shop::make() is deprecated in %s on line 57
  TypeError: Shop::make(): Argument #1 ($a) must be of type int, string given, called in FILE on line 57 @30
    Shop::make(1):57 < {closure:all():57}(0):78 < run(0):87
object called

Deprecated: Method Shop::__construct() is deprecated in %s on line 58
  constructor runs

Deprecated: Method Shop::__invoke() is deprecated in %s on line 58
  TypeError: Shop::__invoke(): Argument #1 ($a) must be of type int, string given, called in FILE on line 58 @31
    Shop->__invoke(1):58 < {closure:all():58}(0):78 < run(0):87
closure

Deprecated: Function {closure:{closure:all():59}:59}() is deprecated in %s on line 59
  TypeError: {closure:{closure:all():59}:59}(): Argument #1 ($a) must be of type int, string given, called in FILE on line 59 @59
    {closure:{closure:all():59}:59}(1):59 < {closure:all():59}(0):78 < run(0):87
first class

Deprecated: Function typed() is deprecated in %s on line 60
  TypeError: typed(): Argument #1 ($a) must be of type int, string given, called in FILE on line 60 @20
    typed(1):60 < {closure:all():60}(0):78 < run(0):87
array_map

Deprecated: Function typed() is deprecated in %s on line 61
  typed runs 1

Deprecated: Function typed() is deprecated in %s on line 61
  typed runs 7
array_map, text

Deprecated: Function text() is deprecated in %s on line 62
  __toString runs
  text runs text
  Text is gone
call_user_func

Deprecated: Function typed() is deprecated in %s on line 63
  TypeError: typed(): Argument #1 ($a) must be of type int, string given, called in FILE on line 63 @20
    typed(1):63 < {closure:all():63}(0):78 < run(0):87
call_user_func, missing

Deprecated: Function typed() is deprecated in %s on line 64
  ArgumentCountError: Too few arguments to function typed(), 0 passed in FILE on line 64 and at least 1 expected @20
    typed(0):64 < {closure:all():64}(0):78 < run(0):87
unpacked

Deprecated: Function typed() is deprecated in %s on line 65
  TypeError: typed(): Argument #1 ($a) must be of type int, string given, called in FILE on line 65 @20
    typed(1):65 < {closure:all():65}(0):78 < run(0):87
reflection

Deprecated: Function typed() is deprecated in %s on line 66
  TypeError: typed(): Argument #1 ($a) must be of type int, string given @20
    typed(1):- < ReflectionFunction->invoke(1):66 < {closure:all():66}(0):78 < run(0):87
silenced
  TypeError: typed(): Argument #1 ($a) must be of type int, string given, called in FILE on line 67 @20
    typed(1):67 < {closure:all():67}(0):78 < run(0):87
finally

Deprecated: Function typed() is deprecated in %s on line 68
  finally
  TypeError: typed(): Argument #1 ($a) must be of type int, string given, called in FILE on line 68 @20
    typed(1):68 < {closure:all():68}(0):78 < run(0):87
let go of

Deprecated: Method Quiet::method() is deprecated in %s on line 69
  Quiet is gone
  TypeError: Quiet::method(): Argument #1 ($a) must be of type int, string given, called in FILE on line 69 @34
    Quiet->method(1):69 < {closure:all():69}(0):78 < run(0):87
let go of, missing

Deprecated: Method Quiet::method() is deprecated in %s on line 70
  Quiet is gone
  ArgumentCountError: Too few arguments to function Quiet::method(), 0 passed in FILE on line 70 and exactly 1 expected @34
    Quiet->method(0):70 < {closure:all():70}(0):78 < run(0):87
argument let go of

Deprecated: Function typed() is deprecated in %s on line 71
  TypeError: typed(): Argument #1 ($a) must be of type int, string given, called in FILE on line 71 @20
    typed(2):71 < {closure:all():71}(0):78 < run(0):87
  Text is gone
== handler
function, wrong
  16384 Function typed() is deprecated @39
    Handlers::handle(4):39 < {closure:all():39}(0):78 < run(0):90
  TypeError: typed(): Argument #1 ($a) must be of type int, string given, called in FILE on line 39 @20
    typed(1):39 < {closure:all():39}(0):78 < run(0):90
function, missing
  16384 Function typed() is deprecated @40
    Handlers::handle(4):40 < {closure:all():40}(0):78 < run(0):90
  ArgumentCountError: Too few arguments to function typed(), 0 passed in FILE on line 40 and at least 1 expected @20
    typed(0):40 < {closure:all():40}(0):78 < run(0):90
function, converted
  16384 Function typed() is deprecated @41
    Handlers::handle(4):41 < {closure:all():41}(0):78 < run(0):90
  typed runs 7
function, reported conversion
  16384 Function typed() is deprecated @42
    Handlers::handle(4):42 < {closure:all():42}(0):78 < run(0):90
  8192 Implicit conversion from float 1.5 to int loses precision @20
    Handlers::handle(4):20 < typed(1):42 < {closure:all():42}(0):78 < run(0):90
  typed runs 1
function, second wrong
  16384 Function typed() is deprecated @43
    Handlers::handle(4):43 < {closure:all():43}(0):78 < run(0):90
  8192 Implicit conversion from float 1.5 to int loses precision @20
    Handlers::handle(4):20 < typed(2):43 < {closure:all():43}(0):78 < run(0):90
  TypeError: typed(): Argument #2 ($b) must be of type int, string given, called in FILE on line 43 @20
    typed(2):43 < {closure:all():43}(0):78 < run(0):90
object to text
  16384 Function text() is deprecated @44
    Handlers::handle(4):44 < {closure:all():44}(0):78 < run(0):90
  __toString runs
  Text is gone
  text runs text
object for a number
  16384 Function typed() is deprecated @45
    Handlers::handle(4):45 < {closure:all():45}(0):78 < run(0):90
  TypeError: typed(): Argument #1 ($a) must be of type int, Text given, called in FILE on line 45 @20
    typed(1):45 < {closure:all():45}(0):78 < run(0):90
  Text is gone
not passed
  ArgumentCountError: named(): Argument #1 ($a) not passed @22
    named(2):46 < {closure:all():46}(0):78 < run(0):90
unknown name
  Error: Unknown named parameter $c @47
    {closure:all():47}(0):78 < run(0):90
by name
  16384 Function named() is deprecated @48
    Handlers::handle(4):48 < {closure:all():48}(0):78 < run(0):90
  named runs
variadic
  16384 Function several() is deprecated @49
    Handlers::handle(4):49 < {closure:all():49}(0):78 < run(0):90
  TypeError: several(): Argument #2 must be of type int, string given, called in FILE on line 49 @23
    several(3):49 < {closure:all():49}(0):78 < run(0):90
generator
  16384 Function numbers() is deprecated @50
    Handlers::handle(4):50 < {closure:all():50}(0):78 < run(0):90
  TypeError: numbers(): Argument #1 ($a) must be of type int, string given, called in FILE on line 50 @24
    numbers(1):50 < {closure:all():50}(0):78 < run(0):90
both
  16384 Function both() is deprecated, no @51
    Handlers::handle(4):51 < {closure:all():51}(0):78 < run(0):90
  512 The return value of function both() should either be used or intentionally ignored by casting it as (void), but use it @51
    Handlers::handle(4):51 < {closure:all():51}(0):78 < run(0):90
  TypeError: both(): Argument #1 ($a) must be of type int, string given, called in FILE on line 51 @25
    both(1):51 < {closure:all():51}(0):78 < run(0):90
both, used
  16384 Function both() is deprecated, no @52
    Handlers::handle(4):52 < {closure:all():52}(0):78 < run(0):90
  TypeError: both(): Argument #1 ($a) must be of type int, string given, called in FILE on line 52 @25
    both(1):52 < {closure:all():52}(0):78 < run(0):90
no discard
  512 The return value of function keep() should either be used or intentionally ignored by casting it as (void) @53
    Handlers::handle(4):53 < {closure:all():53}(0):78 < run(0):90
  TypeError: keep(): Argument #1 ($a) must be of type int, string given, called in FILE on line 53 @26
    keep(1):53 < {closure:all():53}(0):78 < run(0):90
no discard, missing
  512 The return value of function keep() should either be used or intentionally ignored by casting it as (void) @54
    Handlers::handle(4):54 < {closure:all():54}(0):78 < run(0):90
  ArgumentCountError: Too few arguments to function keep(), 0 passed in FILE on line 54 and exactly 1 expected @26
    keep(0):54 < {closure:all():54}(0):78 < run(0):90
constructor
  16384 Method Shop::__construct() is deprecated @55
    Handlers::handle(4):55 < {closure:all():55}(0):78 < run(0):90
  TypeError: Shop::__construct(): Argument #1 ($n) must be of type int, string given, called in FILE on line 55 @28
    Shop->__construct(1):55 < {closure:all():55}(0):78 < run(0):90
method
  16384 Method Shop::__construct() is deprecated @56
    Handlers::handle(4):56 < {closure:all():56}(0):78 < run(0):90
  constructor runs
  16384 Method Shop::method() is deprecated @56
    Handlers::handle(4):56 < {closure:all():56}(0):78 < run(0):90
  ArgumentCountError: Too few arguments to function Shop::method(), 0 passed in FILE on line 56 and exactly 1 expected @29
    Shop->method(0):56 < {closure:all():56}(0):78 < run(0):90
static
  16384 Method Shop::make() is deprecated @57
    Handlers::handle(4):57 < {closure:all():57}(0):78 < run(0):90
  TypeError: Shop::make(): Argument #1 ($a) must be of type int, string given, called in FILE on line 57 @30
    Shop::make(1):57 < {closure:all():57}(0):78 < run(0):90
object called
  16384 Method Shop::__construct() is deprecated @58
    Handlers::handle(4):58 < {closure:all():58}(0):78 < run(0):90
  constructor runs
  16384 Method Shop::__invoke() is deprecated @58
    Handlers::handle(4):58 < {closure:all():58}(0):78 < run(0):90
  TypeError: Shop::__invoke(): Argument #1 ($a) must be of type int, string given, called in FILE on line 58 @31
    Shop->__invoke(1):58 < {closure:all():58}(0):78 < run(0):90
closure
  16384 Function {closure:{closure:all():59}:59}() is deprecated @59
    Handlers::handle(4):59 < {closure:all():59}(0):78 < run(0):90
  TypeError: {closure:{closure:all():59}:59}(): Argument #1 ($a) must be of type int, string given, called in FILE on line 59 @59
    {closure:{closure:all():59}:59}(1):59 < {closure:all():59}(0):78 < run(0):90
first class
  16384 Function typed() is deprecated @60
    Handlers::handle(4):60 < {closure:all():60}(0):78 < run(0):90
  TypeError: typed(): Argument #1 ($a) must be of type int, string given, called in FILE on line 60 @20
    typed(1):60 < {closure:all():60}(0):78 < run(0):90
array_map
  16384 Function typed() is deprecated @61
    Handlers::handle(4):- < array_map(2):61 < {closure:all():61}(0):78 < run(0):90
  typed runs 1
  16384 Function typed() is deprecated @61
    Handlers::handle(4):- < array_map(2):61 < {closure:all():61}(0):78 < run(0):90
  typed runs 7
array_map, text
  16384 Function text() is deprecated @62
    Handlers::handle(4):- < array_map(2):62 < {closure:all():62}(0):78 < run(0):90
  __toString runs
  text runs text
  Text is gone
call_user_func
  16384 Function typed() is deprecated @63
    Handlers::handle(4):63 < {closure:all():63}(0):78 < run(0):90
  TypeError: typed(): Argument #1 ($a) must be of type int, string given, called in FILE on line 63 @20
    typed(1):63 < {closure:all():63}(0):78 < run(0):90
call_user_func, missing
  16384 Function typed() is deprecated @64
    Handlers::handle(4):64 < {closure:all():64}(0):78 < run(0):90
  ArgumentCountError: Too few arguments to function typed(), 0 passed in FILE on line 64 and at least 1 expected @20
    typed(0):64 < {closure:all():64}(0):78 < run(0):90
unpacked
  16384 Function typed() is deprecated @65
    Handlers::handle(4):65 < {closure:all():65}(0):78 < run(0):90
  TypeError: typed(): Argument #1 ($a) must be of type int, string given, called in FILE on line 65 @20
    typed(1):65 < {closure:all():65}(0):78 < run(0):90
reflection
  16384 Function typed() is deprecated @66
    Handlers::handle(4):- < ReflectionFunction->invoke(1):66 < {closure:all():66}(0):78 < run(0):90
  TypeError: typed(): Argument #1 ($a) must be of type int, string given @20
    typed(1):- < ReflectionFunction->invoke(1):66 < {closure:all():66}(0):78 < run(0):90
silenced
  16384 Function typed() is deprecated @67
    Handlers::handle(4):67 < {closure:all():67}(0):78 < run(0):90
  TypeError: typed(): Argument #1 ($a) must be of type int, string given, called in FILE on line 67 @20
    typed(1):67 < {closure:all():67}(0):78 < run(0):90
finally
  16384 Function typed() is deprecated @68
    Handlers::handle(4):68 < {closure:all():68}(0):78 < run(0):90
  finally
  TypeError: typed(): Argument #1 ($a) must be of type int, string given, called in FILE on line 68 @20
    typed(1):68 < {closure:all():68}(0):78 < run(0):90
let go of
  16384 Method Quiet::method() is deprecated @69
    Handlers::handle(4):69 < {closure:all():69}(0):78 < run(0):90
  Quiet is gone
  TypeError: Quiet::method(): Argument #1 ($a) must be of type int, string given, called in FILE on line 69 @34
    Quiet->method(1):69 < {closure:all():69}(0):78 < run(0):90
let go of, missing
  16384 Method Quiet::method() is deprecated @70
    Handlers::handle(4):70 < {closure:all():70}(0):78 < run(0):90
  Quiet is gone
  ArgumentCountError: Too few arguments to function Quiet::method(), 0 passed in FILE on line 70 and exactly 1 expected @34
    Quiet->method(0):70 < {closure:all():70}(0):78 < run(0):90
argument let go of
  16384 Function typed() is deprecated @71
    Handlers::handle(4):71 < {closure:all():71}(0):78 < run(0):90
  TypeError: typed(): Argument #1 ($a) must be of type int, string given, called in FILE on line 71 @20
    typed(2):71 < {closure:all():71}(0):78 < run(0):90
  Text is gone
== throwing handler
function, wrong
  16384 Function typed() is deprecated @39
    Handlers::handle(4):39 < {closure:all():39}(0):78 < run(0):93
  ErrorException: Function typed() is deprecated @39
    Handlers::handle(4):39 < {closure:all():39}(0):78 < run(0):93
function, missing
  16384 Function typed() is deprecated @40
    Handlers::handle(4):40 < {closure:all():40}(0):78 < run(0):93
  ErrorException: Function typed() is deprecated @40
    Handlers::handle(4):40 < {closure:all():40}(0):78 < run(0):93
function, converted
  16384 Function typed() is deprecated @41
    Handlers::handle(4):41 < {closure:all():41}(0):78 < run(0):93
  ErrorException: Function typed() is deprecated @41
    Handlers::handle(4):41 < {closure:all():41}(0):78 < run(0):93
function, reported conversion
  16384 Function typed() is deprecated @42
    Handlers::handle(4):42 < {closure:all():42}(0):78 < run(0):93
  ErrorException: Function typed() is deprecated @42
    Handlers::handle(4):42 < {closure:all():42}(0):78 < run(0):93
function, second wrong
  16384 Function typed() is deprecated @43
    Handlers::handle(4):43 < {closure:all():43}(0):78 < run(0):93
  ErrorException: Function typed() is deprecated @43
    Handlers::handle(4):43 < {closure:all():43}(0):78 < run(0):93
object to text
  16384 Function text() is deprecated @44
    Handlers::handle(4):44 < {closure:all():44}(0):78 < run(0):93
  Text is gone
  ErrorException: Function text() is deprecated @44
    Handlers::handle(4):44 < {closure:all():44}(0):78 < run(0):93
object for a number
  16384 Function typed() is deprecated @45
    Handlers::handle(4):45 < {closure:all():45}(0):78 < run(0):93
  Text is gone
  ErrorException: Function typed() is deprecated @45
    Handlers::handle(4):45 < {closure:all():45}(0):78 < run(0):93
not passed
  ArgumentCountError: named(): Argument #1 ($a) not passed @22
    named(2):46 < {closure:all():46}(0):78 < run(0):93
unknown name
  Error: Unknown named parameter $c @47
    {closure:all():47}(0):78 < run(0):93
by name
  16384 Function named() is deprecated @48
    Handlers::handle(4):48 < {closure:all():48}(0):78 < run(0):93
  ErrorException: Function named() is deprecated @48
    Handlers::handle(4):48 < {closure:all():48}(0):78 < run(0):93
variadic
  16384 Function several() is deprecated @49
    Handlers::handle(4):49 < {closure:all():49}(0):78 < run(0):93
  ErrorException: Function several() is deprecated @49
    Handlers::handle(4):49 < {closure:all():49}(0):78 < run(0):93
generator
  16384 Function numbers() is deprecated @50
    Handlers::handle(4):50 < {closure:all():50}(0):78 < run(0):93
  ErrorException: Function numbers() is deprecated @50
    Handlers::handle(4):50 < {closure:all():50}(0):78 < run(0):93
both
  16384 Function both() is deprecated, no @51
    Handlers::handle(4):51 < {closure:all():51}(0):78 < run(0):93
  ErrorException: Function both() is deprecated, no @51
    Handlers::handle(4):51 < {closure:all():51}(0):78 < run(0):93
both, used
  16384 Function both() is deprecated, no @52
    Handlers::handle(4):52 < {closure:all():52}(0):78 < run(0):93
  ErrorException: Function both() is deprecated, no @52
    Handlers::handle(4):52 < {closure:all():52}(0):78 < run(0):93
no discard
  512 The return value of function keep() should either be used or intentionally ignored by casting it as (void) @53
    Handlers::handle(4):53 < {closure:all():53}(0):78 < run(0):93
  ErrorException: The return value of function keep() should either be used or intentionally ignored by casting it as (void) @53
    Handlers::handle(4):53 < {closure:all():53}(0):78 < run(0):93
no discard, missing
  512 The return value of function keep() should either be used or intentionally ignored by casting it as (void) @54
    Handlers::handle(4):54 < {closure:all():54}(0):78 < run(0):93
  ErrorException: The return value of function keep() should either be used or intentionally ignored by casting it as (void) @54
    Handlers::handle(4):54 < {closure:all():54}(0):78 < run(0):93
constructor
  16384 Method Shop::__construct() is deprecated @55
    Handlers::handle(4):55 < {closure:all():55}(0):78 < run(0):93
  ErrorException: Method Shop::__construct() is deprecated @55
    Handlers::handle(4):55 < {closure:all():55}(0):78 < run(0):93
method
  16384 Method Shop::__construct() is deprecated @56
    Handlers::handle(4):56 < {closure:all():56}(0):78 < run(0):93
  ErrorException: Method Shop::__construct() is deprecated @56
    Handlers::handle(4):56 < {closure:all():56}(0):78 < run(0):93
static
  16384 Method Shop::make() is deprecated @57
    Handlers::handle(4):57 < {closure:all():57}(0):78 < run(0):93
  ErrorException: Method Shop::make() is deprecated @57
    Handlers::handle(4):57 < {closure:all():57}(0):78 < run(0):93
object called
  16384 Method Shop::__construct() is deprecated @58
    Handlers::handle(4):58 < {closure:all():58}(0):78 < run(0):93
  ErrorException: Method Shop::__construct() is deprecated @58
    Handlers::handle(4):58 < {closure:all():58}(0):78 < run(0):93
closure
  16384 Function {closure:{closure:all():59}:59}() is deprecated @59
    Handlers::handle(4):59 < {closure:all():59}(0):78 < run(0):93
  ErrorException: Function {closure:{closure:all():59}:59}() is deprecated @59
    Handlers::handle(4):59 < {closure:all():59}(0):78 < run(0):93
first class
  16384 Function typed() is deprecated @60
    Handlers::handle(4):60 < {closure:all():60}(0):78 < run(0):93
  ErrorException: Function typed() is deprecated @60
    Handlers::handle(4):60 < {closure:all():60}(0):78 < run(0):93
array_map
  16384 Function typed() is deprecated @61
    Handlers::handle(4):- < array_map(2):61 < {closure:all():61}(0):78 < run(0):93
  ErrorException: Function typed() is deprecated @61
    Handlers::handle(4):- < array_map(2):61 < {closure:all():61}(0):78 < run(0):93
array_map, text
  16384 Function text() is deprecated @62
    Handlers::handle(4):- < array_map(2):62 < {closure:all():62}(0):78 < run(0):93
  ErrorException: Function text() is deprecated @62
    Handlers::handle(4):- < array_map(2):62 < {closure:all():62}(0):78 < run(0):93
  Text is gone
call_user_func
  16384 Function typed() is deprecated @63
    Handlers::handle(4):63 < {closure:all():63}(0):78 < run(0):93
  ErrorException: Function typed() is deprecated @63
    Handlers::handle(4):63 < {closure:all():63}(0):78 < run(0):93
call_user_func, missing
  16384 Function typed() is deprecated @64
    Handlers::handle(4):64 < {closure:all():64}(0):78 < run(0):93
  ErrorException: Function typed() is deprecated @64
    Handlers::handle(4):64 < {closure:all():64}(0):78 < run(0):93
unpacked
  16384 Function typed() is deprecated @65
    Handlers::handle(4):65 < {closure:all():65}(0):78 < run(0):93
  ErrorException: Function typed() is deprecated @65
    Handlers::handle(4):65 < {closure:all():65}(0):78 < run(0):93
reflection
  16384 Function typed() is deprecated @66
    Handlers::handle(4):- < ReflectionFunction->invoke(1):66 < {closure:all():66}(0):78 < run(0):93
  ErrorException: Function typed() is deprecated @66
    Handlers::handle(4):- < ReflectionFunction->invoke(1):66 < {closure:all():66}(0):78 < run(0):93
silenced
  16384 Function typed() is deprecated @67
    Handlers::handle(4):67 < {closure:all():67}(0):78 < run(0):93
  ErrorException: Function typed() is deprecated @67
    Handlers::handle(4):67 < {closure:all():67}(0):78 < run(0):93
finally
  16384 Function typed() is deprecated @68
    Handlers::handle(4):68 < {closure:all():68}(0):78 < run(0):93
  finally
  ErrorException: Function typed() is deprecated @68
    Handlers::handle(4):68 < {closure:all():68}(0):78 < run(0):93
let go of
  16384 Method Quiet::method() is deprecated @69
    Handlers::handle(4):69 < {closure:all():69}(0):78 < run(0):93
  Quiet is gone
  ErrorException: Method Quiet::method() is deprecated @69
    Handlers::handle(4):69 < {closure:all():69}(0):78 < run(0):93
let go of, missing
  16384 Method Quiet::method() is deprecated @70
    Handlers::handle(4):70 < {closure:all():70}(0):78 < run(0):93
  Quiet is gone
  ErrorException: Method Quiet::method() is deprecated @70
    Handlers::handle(4):70 < {closure:all():70}(0):78 < run(0):93
argument let go of
  16384 Function typed() is deprecated @71
    Handlers::handle(4):71 < {closure:all():71}(0):78 < run(0):93
  Text is gone
  ErrorException: Function typed() is deprecated @71
    Handlers::handle(4):71 < {closure:all():71}(0):78 < run(0):93
