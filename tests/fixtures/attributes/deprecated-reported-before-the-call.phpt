--TEST--
#[Deprecated] and #[NoDiscard] are reported before the call: the error handler is called from the caller
--FILE--
<?php
ini_set('zend.exception_string_param_max_len', '0');
function trace(array $frames): string {
    return implode(' < ', array_map(fn($f) => ($f['class'] ?? '') . ($f['type'] ?? '') . $f['function'] . '(' . count($f['args'] ?? []) . '):' . ($f['line'] ?? '-'), $frames));
}
class Handlers {
    public static bool $throw = false;
    static function handle(int $level, string $message, string $file, int $line): bool {
        echo $level, ' ', $message, ' @', $line, "\n  ", trace(debug_backtrace()), "\n";
        if (self::$throw) {
            throw new ErrorException($message, 0, $level, $file, $line);
        }
        return true;
    }
}
#[Deprecated] function old($a = null) { echo "  old runs\n"; return $a; }
#[NoDiscard] function keep() { echo "  keep runs\n"; return 1; }
#[Deprecated('no'), NoDiscard('but use it')] function both() { echo "  both runs\n"; return 1; }
#[Deprecated] function typed(int $a) { echo "  typed runs\n"; return $a; }
#[Deprecated] function numbers() { echo "  numbers starts\n"; yield 1; yield 2; }
#[Deprecated] function by_name(...$all) { echo "  by_name runs ", json_encode($all), "\n"; return 0; }
class Shop {
    #[Deprecated] function __construct(public int $n = 1) { echo "  constructor runs\n"; }
    #[Deprecated] function method($a) { echo "  method runs\n"; return $a; }
    #[Deprecated] static function make($a) { echo "  static runs\n"; return $a; }
    #[NoDiscard] function kept() { echo "  kept runs\n"; return $this; }
    #[Deprecated] function __invoke($a) { echo "  invoke runs\n"; return $a; }
    #[Deprecated] function __toString(): string { echo "  __toString runs\n"; return 's'; }
    #[Deprecated] function __get($n) { echo "  __get runs\n"; return 5; }
    #[Deprecated] function __destruct() { echo "  destructor runs\n"; }
}
class Kept {
    public $hooked {
        #[Deprecated] get { echo "  hook runs\n"; return 1; }
    }
}
class Child extends Shop {
    function __construct() {
        parent::__construct(2);
    }
    function method($a) {
        return parent::method($a);
    }
}
function argument($name, $value) { echo "  argument $name\n"; return $value; }

function calls() {
    old(5);
    $x = old(argument('a', 6));
    keep();
    $x = keep();
    (void) keep();
    both();
    $x = both();
    by_name(1, two: 2);
    foreach (numbers() as $n) { echo "  $n\n"; }
}
function methods() {
    $shop = new Shop(argument('n', 3));
    $shop->method(argument('m', 1));
    $x = $shop?->method(1);
    Shop::make(2);
    $shop->kept();
    $shop
        ->kept()
        ->kept();
    $shop(4);
    echo "  $shop\n";
    $x = $shop->missing;
    $child = new Child;
    $child->method(9);
    unset($shop, $child);
}
function closures() {
    $closure = #[Deprecated] function ($a) { echo "  closure runs\n"; return $a; };
    $closure(1);
    $arrow = #[NoDiscard] fn() => 1;
    $arrow();
    $x = $arrow();
    $first = old(...);
    $first(2);
    $kept = keep(...);
    $kept();
}
function callbacks() {
    call_user_func("old", 1);
    call_user_func_array("old", [1]);
    $x = array_map("old", [1, 2]);
    call_user_func("keep");
    array_map("keep", [1]);
}
function sorting() {
    $list = [3, 1];
    usort($list, #[Deprecated] function ($a, $b) { echo "  compares\n"; return $a <=> $b; });
    $x = array_map([new ArrayObject([1]), 'count'], []);
    $x = array_filter([1], 'old');
    $x = array_map('Shop::make', [1]);
    $x = iterator_to_array(numbers());
    (new ReflectionFunction('old'))->invoke(3);
    (new ReflectionMethod('Shop', 'make'))->invoke(null, 3);
}
function others() {
    @old();
    $fiber = new Fiber(function ($a) { return old($a); });
    $fiber->start(1);
    echo '  ', $fiber->getReturn(), "\n";
    include __DIR__ . '/deprecated-calls.inc';
    eval('old(1);');
}
function kept_exception() {
    // A handler that calls another deprecated function, with its own handler.
    set_error_handler(function (int $level, string $message) {
        set_error_handler(function (int $level, string $message) {
            echo "  inner: $message\n", preg_replace('~/\S+/~', '', (new Exception)->getTraceAsString()), "\n";
            echo count(debug_backtrace()), "\n";
        });
        Shop::make(1);
        restore_error_handler();
        echo "  outer: $message\n", preg_replace('~/\S+/~', '', (new Exception)->getTraceAsString()), "\n";
    });
    old(1);
    keep();
    // A handler that cannot take the message.
    set_error_handler(function (int $level, int $message) {});
    try {
        old(2);
    } catch (TypeError $e) {
        echo '  ', strtok($e->getMessage(), ','), "\n    ", trace($e->getTrace()), "\n";
    }
    restore_error_handler();
    restore_error_handler();
}
function throwing() {
    $calls = [
        'function' => function () { old(argument('a', 1)); },
        'result' => function () { return old(argument('a', 1)) . argument('later', 2); },
        'no discard' => function () { keep(); },
        'constructor' => function () { new Shop(argument('n', 3)); },
        'static' => function () { Shop::make(argument('s', 3)); },
        'callback' => function () { return array_map('old', [1, 2]); },
        'generator' => function () { foreach (numbers() as $n) { echo $n; } },
        'hook' => function () { return (new Kept)->hooked; },
        'finally' => function () { try { old(1); } finally { echo "  finally\n"; } },
    ];
    foreach ($calls as $name => $call) {
        echo "$name:\n";
        try {
            $call();
            echo "  not reached\n";
        } catch (ErrorException $e) {
            echo '  ', $e->getMessage(), ' @', $e->getLine(), "\n    ", trace($e->getTrace()), "\n";
        }
    }
}
foreach (['calls', 'methods', 'closures', 'callbacks', 'sorting', 'others'] as $part) {
    echo "== $part with a handler\n";
    set_error_handler('Handlers::handle');
    $part();
    restore_error_handler();
    echo "== $part without\n";
    $part();
}
echo "== other handlers\n";
kept_exception();
keep();
echo "  type ", error_get_last()['type'], "\n";
error_reporting(E_ALL & ~E_USER_WARNING);
keep();
old();
error_reporting(E_ALL & ~E_USER_DEPRECATED);
keep();
old();
error_reporting(E_ALL);
echo "== throwing\n";
Handlers::$throw = true;
set_error_handler([Handlers::class, 'handle']);
throwing();
--EXPECTF--
== calls with a handler
16384 Function old() is deprecated @48
  Handlers::handle(4):48 < calls(0):158
  old runs
  argument a
16384 Function old() is deprecated @49
  Handlers::handle(4):49 < calls(0):158
  old runs
512 The return value of function keep() should either be used or intentionally ignored by casting it as (void) @50
  Handlers::handle(4):50 < calls(0):158
  keep runs
  keep runs
  keep runs
16384 Function both() is deprecated, no @53
  Handlers::handle(4):53 < calls(0):158
512 The return value of function both() should either be used or intentionally ignored by casting it as (void), but use it @53
  Handlers::handle(4):53 < calls(0):158
  both runs
16384 Function both() is deprecated, no @54
  Handlers::handle(4):54 < calls(0):158
  both runs
16384 Function by_name() is deprecated @55
  Handlers::handle(4):55 < calls(0):158
  by_name runs {"0":1,"two":2}
16384 Function numbers() is deprecated @56
  Handlers::handle(4):56 < calls(0):158
  numbers starts
  1
  2
== calls without

Deprecated: Function old() is deprecated in %s on line 48
  old runs
  argument a

Deprecated: Function old() is deprecated in %s on line 49
  old runs

Warning: The return value of function keep() should either be used or intentionally ignored by casting it as (void) in %s on line 50
  keep runs
  keep runs
  keep runs

Deprecated: Function both() is deprecated, no in %s on line 53

Warning: The return value of function both() should either be used or intentionally ignored by casting it as (void), but use it in %s on line 53
  both runs

Deprecated: Function both() is deprecated, no in %s on line 54
  both runs

Deprecated: Function by_name() is deprecated in %s on line 55
  by_name runs {"0":1,"two":2}

Deprecated: Function numbers() is deprecated in %s on line 56
  numbers starts
  1
  2
== methods with a handler
  argument n
16384 Method Shop::__construct() is deprecated @59
  Handlers::handle(4):59 < methods(0):158
  constructor runs
  argument m
16384 Method Shop::method() is deprecated @60
  Handlers::handle(4):60 < methods(0):158
  method runs
16384 Method Shop::method() is deprecated @61
  Handlers::handle(4):61 < methods(0):158
  method runs
16384 Method Shop::make() is deprecated @62
  Handlers::handle(4):62 < methods(0):158
  static runs
512 The return value of method Shop::kept() should either be used or intentionally ignored by casting it as (void) @63
  Handlers::handle(4):63 < methods(0):158
  kept runs
  kept runs
512 The return value of method Shop::kept() should either be used or intentionally ignored by casting it as (void) @66
  Handlers::handle(4):66 < methods(0):158
  kept runs
16384 Method Shop::__invoke() is deprecated @67
  Handlers::handle(4):67 < methods(0):158
  invoke runs
16384 Method Shop::__toString() is deprecated @68
  Handlers::handle(4):68 < methods(0):158
  __toString runs
  s
16384 Method Shop::__get() is deprecated @69
  Handlers::handle(4):69 < methods(0):158
  __get runs
16384 Method Shop::__construct() is deprecated @39
  Handlers::handle(4):39 < Child->__construct(0):70 < methods(0):158
  constructor runs
16384 Method Shop::method() is deprecated @42
  Handlers::handle(4):42 < Child->method(1):71 < methods(0):158
  method runs
16384 Method Shop::__destruct() is deprecated @72
  Handlers::handle(4):72 < methods(0):158
  destructor runs
16384 Method Shop::__destruct() is deprecated @72
  Handlers::handle(4):72 < methods(0):158
  destructor runs
== methods without
  argument n

Deprecated: Method Shop::__construct() is deprecated in %s on line 59
  constructor runs
  argument m

Deprecated: Method Shop::method() is deprecated in %s on line 60
  method runs

Deprecated: Method Shop::method() is deprecated in %s on line 61
  method runs

Deprecated: Method Shop::make() is deprecated in %s on line 62
  static runs

Warning: The return value of method Shop::kept() should either be used or intentionally ignored by casting it as (void) in %s on line 63
  kept runs
  kept runs

Warning: The return value of method Shop::kept() should either be used or intentionally ignored by casting it as (void) in %s on line 66
  kept runs

Deprecated: Method Shop::__invoke() is deprecated in %s on line 67
  invoke runs

Deprecated: Method Shop::__toString() is deprecated in %s on line 68
  __toString runs
  s

Deprecated: Method Shop::__get() is deprecated in %s on line 69
  __get runs

Deprecated: Method Shop::__construct() is deprecated in %s on line 39
  constructor runs

Deprecated: Method Shop::method() is deprecated in %s on line 42
  method runs

Deprecated: Method Shop::__destruct() is deprecated in %s on line 72
  destructor runs

Deprecated: Method Shop::__destruct() is deprecated in %s on line 72
  destructor runs
== closures with a handler
16384 Function {closure:closures():75}() is deprecated @76
  Handlers::handle(4):76 < closures(0):158
  closure runs
512 The return value of function {closure:closures():77}() should either be used or intentionally ignored by casting it as (void) @78
  Handlers::handle(4):78 < closures(0):158
16384 Function old() is deprecated @81
  Handlers::handle(4):81 < closures(0):158
  old runs
512 The return value of function keep() should either be used or intentionally ignored by casting it as (void) @83
  Handlers::handle(4):83 < closures(0):158
  keep runs
== closures without

Deprecated: Function {closure:closures():75}() is deprecated in %s on line 76
  closure runs

Warning: The return value of function {closure:closures():77}() should either be used or intentionally ignored by casting it as (void) in %s on line 78

Deprecated: Function old() is deprecated in %s on line 81
  old runs

Warning: The return value of function keep() should either be used or intentionally ignored by casting it as (void) in %s on line 83
  keep runs
== callbacks with a handler
16384 Function old() is deprecated @86
  Handlers::handle(4):86 < callbacks(0):158
  old runs
16384 Function old() is deprecated @87
  Handlers::handle(4):87 < callbacks(0):158
  old runs
16384 Function old() is deprecated @88
  Handlers::handle(4):- < array_map(2):88 < callbacks(0):158
  old runs
16384 Function old() is deprecated @88
  Handlers::handle(4):- < array_map(2):88 < callbacks(0):158
  old runs
512 The return value of function keep() should either be used or intentionally ignored by casting it as (void) @89
  Handlers::handle(4):89 < callbacks(0):158
  keep runs
  keep runs
== callbacks without

Deprecated: Function old() is deprecated in %s on line 86
  old runs

Deprecated: Function old() is deprecated in %s on line 87
  old runs

Deprecated: Function old() is deprecated in %s on line 88
  old runs

Deprecated: Function old() is deprecated in %s on line 88
  old runs

Warning: The return value of function keep() should either be used or intentionally ignored by casting it as (void) in %s on line 89
  keep runs
  keep runs
== sorting with a handler
16384 Function {closure:sorting():94}() is deprecated @94
  Handlers::handle(4):- < usort(2):94 < sorting(0):158
  compares
16384 Function old() is deprecated @96
  Handlers::handle(4):- < array_filter(2):96 < sorting(0):158
  old runs
16384 Method Shop::make() is deprecated @97
  Handlers::handle(4):- < array_map(2):97 < sorting(0):158
  static runs
16384 Function numbers() is deprecated @98
  Handlers::handle(4):98 < sorting(0):158
  numbers starts
16384 Function old() is deprecated @99
  Handlers::handle(4):- < ReflectionFunction->invoke(1):99 < sorting(0):158
  old runs
16384 Method Shop::make() is deprecated @100
  Handlers::handle(4):- < ReflectionMethod->invoke(2):100 < sorting(0):158
  static runs
== sorting without

Deprecated: Function {closure:sorting():94}() is deprecated in %s on line 94
  compares

Deprecated: Function old() is deprecated in %s on line 96
  old runs

Deprecated: Method Shop::make() is deprecated in %s on line 97
  static runs

Deprecated: Function numbers() is deprecated in %s on line 98
  numbers starts

Deprecated: Function old() is deprecated in %s on line 99
  old runs

Deprecated: Method Shop::make() is deprecated in %s on line 100
  static runs
== others with a handler
16384 Function old() is deprecated @103
  Handlers::handle(4):103 < others(0):158
  old runs
16384 Function old() is deprecated @104
  Handlers::handle(4):104 < {closure:others():104}(1):- < Fiber->start(1):105 < others(0):158
  old runs
  1
16384 Function old() is deprecated @3
  Handlers::handle(4):3 < include(1):107 < others(0):158
  old runs
512 The return value of function keep() should either be used or intentionally ignored by casting it as (void) @4
  Handlers::handle(4):4 < include(1):107 < others(0):158
  keep runs
16384 Function old() is deprecated @1
  Handlers::handle(4):1 < eval(0):108 < others(0):158
  old runs
== others without
  old runs

Deprecated: Function old() is deprecated in %s on line 104
  old runs
  1

Deprecated: Function old() is deprecated in %sdeprecated-calls.inc on line 3
  old runs

Warning: The return value of function keep() should either be used or intentionally ignored by casting it as (void) in %sdeprecated-calls.inc on line 4
  keep runs

Deprecated: Function old() is deprecated in %s(108) : eval()'d code on line 1
  old runs
== other handlers
  inner: Method Shop::make() is deprecated
#0 %s(117): {closure:{closure:kept_exception():112}:113}(16384, '...', '...', 117)
#1 %s(121): {closure:kept_exception():112}(16384, '...', '...', 121)
#2 %s(164): kept_exception()
#3 {main}
3
  static runs
  outer: Function old() is deprecated
#0 %s(121): {closure:kept_exception():112}(16384, '...', '...', 121)
#1 %s(164): kept_exception()
#2 {main}
  old runs
  inner: Method Shop::make() is deprecated
#0 %s(117): {closure:{closure:kept_exception():112}:113}(16384, '...', '...', 117)
#1 %s(122): {closure:kept_exception():112}(512, '...', '...', 122)
#2 %s(164): kept_exception()
#3 {main}
3
  static runs
  outer: The return value of function keep() should either be used or intentionally ignored by casting it as (void)
#0 %s(122): {closure:kept_exception():112}(512, '...', '...', 122)
#1 %s(164): kept_exception()
#2 {main}
  keep runs
  {closure:kept_exception():124}(): Argument #2 ($message) must be of type int
    {closure:kept_exception():124}(4):126 < kept_exception(0):164

Warning: The return value of function keep() should either be used or intentionally ignored by casting it as (void) in %s on line 165
  keep runs
  type 512
  keep runs

Deprecated: Function old() is deprecated in %s on line 169
  old runs

Warning: The return value of function keep() should either be used or intentionally ignored by casting it as (void) in %s on line 171
  keep runs
  old runs
== throwing
function:
  argument a
16384 Function old() is deprecated @135
  Handlers::handle(4):135 < {closure:throwing():135}(0):148 < throwing(0):177
  Function old() is deprecated @135
    Handlers::handle(4):135 < {closure:throwing():135}(0):148 < throwing(0):177
result:
  argument a
16384 Function old() is deprecated @136
  Handlers::handle(4):136 < {closure:throwing():136}(0):148 < throwing(0):177
  Function old() is deprecated @136
    Handlers::handle(4):136 < {closure:throwing():136}(0):148 < throwing(0):177
no discard:
512 The return value of function keep() should either be used or intentionally ignored by casting it as (void) @137
  Handlers::handle(4):137 < {closure:throwing():137}(0):148 < throwing(0):177
  The return value of function keep() should either be used or intentionally ignored by casting it as (void) @137
    Handlers::handle(4):137 < {closure:throwing():137}(0):148 < throwing(0):177
constructor:
  argument n
16384 Method Shop::__construct() is deprecated @138
  Handlers::handle(4):138 < {closure:throwing():138}(0):148 < throwing(0):177
  Method Shop::__construct() is deprecated @138
    Handlers::handle(4):138 < {closure:throwing():138}(0):148 < throwing(0):177
static:
  argument s
16384 Method Shop::make() is deprecated @139
  Handlers::handle(4):139 < {closure:throwing():139}(0):148 < throwing(0):177
  Method Shop::make() is deprecated @139
    Handlers::handle(4):139 < {closure:throwing():139}(0):148 < throwing(0):177
callback:
16384 Function old() is deprecated @140
  Handlers::handle(4):- < array_map(2):140 < {closure:throwing():140}(0):148 < throwing(0):177
  Function old() is deprecated @140
    Handlers::handle(4):- < array_map(2):140 < {closure:throwing():140}(0):148 < throwing(0):177
generator:
16384 Function numbers() is deprecated @141
  Handlers::handle(4):141 < {closure:throwing():141}(0):148 < throwing(0):177
  Function numbers() is deprecated @141
    Handlers::handle(4):141 < {closure:throwing():141}(0):148 < throwing(0):177
hook:
16384 Method Kept::$hooked::get() is deprecated @142
  Handlers::handle(4):142 < {closure:throwing():142}(0):148 < throwing(0):177
  Method Kept::$hooked::get() is deprecated @142
    Handlers::handle(4):142 < {closure:throwing():142}(0):148 < throwing(0):177
finally:
16384 Function old() is deprecated @143
  Handlers::handle(4):143 < {closure:throwing():143}(0):148 < throwing(0):177
  finally
  Function old() is deprecated @143
    Handlers::handle(4):143 < {closure:throwing():143}(0):148 < throwing(0):177
