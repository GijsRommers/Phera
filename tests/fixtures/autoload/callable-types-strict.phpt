--TEST--
Callable classes load once and in order, with defaults, hooks and loaders that throw, warn or exit
--FILE--
<?php
declare(strict_types=1);
spl_autoload_register(function (string $class) {
    echo "  load $class\n";
    if (!str_starts_with($class, 'Lazy')) return;
    eval("class $class { static function go() {} }");
    if (str_starts_with($class, 'LazyWarn')) {
        trigger_error("inside $class");
        $undefined++;
    }
    if (str_starts_with($class, 'LazyThrown')) throw new LogicException("after $class");
});
set_error_handler(function ($number, $message, $file, $line) { echo "  handler: $message at $line\n"; return true; });
const FIRST = ['LazyDefault', 'go'];
const TEXT = 'LazyText::go';
const NONE = ['Absent', 'go'];
function first(callable $call = FIRST) { return 'first'; }
function text(callable $call = TEXT) { return 'text'; }
function none(callable $call = NONE) { return 'none'; }
function one(callable $call) { return 'one'; }
function back($value): callable { return $value; }
function mixed_(string $text, callable $call) { return $text; }
function three(callable $first, callable $second, callable $third) { return 'three'; }
class Base { function go() {} }
class Child extends Base {
    function run() { return three([$this, 'parent::go'], ['LazyDeprecated', 'go'], 'self::go'); }
    function go() {}
    static function relative($value): callable { return $value; }
}
class Hooked {
    public mixed $call { set(mixed $value) { $this->call = one($value); } }
    public array $typed { set(callable|array $value) => $value; }
}
class Name { function __toString(): string { return 'name'; } }
function show(string $title, callable $run): void
{
    echo "$title\n";
    try {
        echo '  ', json_encode($run()), "\n";
    } catch (Throwable $error) {
        do {
            echo '  ', get_class($error), ': ', preg_replace(['/, called in .*/', '~ in /\S+~'], '', $error->getMessage()), ' at ', $error->getLine(), "\n";
        } while ($error = $error->getPrevious());
    }
}
show('default', fn() => first());
show('default again', fn() => first());
show('default text', fn() => text());
show('default fails', fn() => none());
show('defined and thrown', fn() => one(['LazyThrown1', 'go']));
show('defined and thrown back', fn() => gettype(back(['LazyThrown2', 'go'])));
show('defined and thrown string', fn() => gettype(back('LazyThrown3::go')));
show('deprecated', fn() => (new Child)->run());
class Fine extends Base { function run() { return two([$this, 'parent::go'], ['LazyFine', 'go'], 1.5, ['LazyFine', 'go']); } function go() {} }
function two(callable $first, callable $second, int|bool|float $third, callable ...$more) { return $third; }
function gap(callable $first, callable $second, int $third = 0) {}
show('deprecated and fine', fn() => (new Fine)->run());
show('gap', fn() => gap(['LazyGap', 'go'], third: 1));
show('gap at the end', fn() => gap(first: ['LazyGap', 'go']));
show('unknown name', fn() => gap(['LazyGap2', 'go'], none: 1));
show('warnings', fn() => [one(['LazyWarn1', 'go']), one('LazyWarn2::go'), gettype(back(['LazyWarn3', 'go']))]);
show('strict string', fn() => mixed_(new Name, ['LazyStrict', 'go']));
show('hook', function () { $hooked = new Hooked; $hooked->call = ['LazyHook', 'go']; return $hooked->call; });
show('typed hook', function () { $hooked = new Hooked; $hooked->typed = ['LazyTyped', 'go']; return $hooked->typed; });
show('usort', function () { $list = [2, 1]; usort($list, back(function ($a, $b) { return $a <=> $b; })); return $list; });
show('filter', fn() => array_filter([['LazyFilter', 'go'], ['LazyFilter', 'go']], 'one'));
show('walk', function () { $list = [['LazyWalk', 'go']]; array_walk($list, function (callable $call, $key) { echo "  $key\n"; }); });
show('nested', function () {
    spl_autoload_register($loader = function ($class) { echo "  nested $class\n"; one([$class, 'go']); }, prepend: true);
    try { return one(['LazyNested', 'go']); } finally { spl_autoload_unregister($loader); }
});
show('references', function () { $class = 'LazyReference'; $method = 'go'; $call = [&$class, &$method]; return one($call); });
class Destroyed { function __destruct() { echo "  destroyed\n"; } }
show('destructor', function () { $object = new Destroyed; $run = function (callable $call) use ($object) { return 'ran'; }; unset($object); return $run(['LazyDestroy', 'go']); });
show('exit', fn() => one(['Absent2', 'go']));
spl_autoload_register(function ($class) { echo "  leaving\n"; exit(0); });
show('exits', fn() => gettype(back(['Absent3', 'go'])));
echo "not here\n";
--EXPECT--
default
    load LazyDefault
"first"
default again
  "first"
default text
    load LazyText
"text"
default fails
    load Absent
  TypeError: none(): Argument #1 ($call) must be of type callable, array given at 19
defined and thrown
    load LazyThrown1
  LogicException: after LazyThrown1 at 11
defined and thrown back
    load LazyThrown2
  TypeError: back(): Return value must be of type callable, array returned at 21
  LogicException: after LazyThrown2 at 11
defined and thrown string
    load LazyThrown3
  TypeError: back(): Return value must be of type callable, string returned at 21
  LogicException: after LazyThrown3 at 11
deprecated
    handler: Callables of the form ["Child", "parent::go"] are deprecated at 23
  load LazyDeprecated
  TypeError: three(): Argument #3 ($third) must be of type callable, string given at 23
deprecated and fine
    handler: Callables of the form ["Fine", "parent::go"] are deprecated at 55
  load LazyFine
1.5
gap
    ArgumentCountError: gap(): Argument #2 ($second) not passed at 56
gap at the end
    load LazyGap
  ArgumentCountError: Too few arguments to function gap(), 1 passed on line 59 and at least 2 expected at 56
unknown name
    Error: Unknown named parameter $none at 60
warnings
    load LazyWarn1
  handler: inside LazyWarn1 at 8
  handler: Undefined variable $undefined at 9
  load LazyWarn2
  handler: inside LazyWarn2 at 8
  handler: Undefined variable $undefined at 9
  load LazyWarn3
  handler: inside LazyWarn3 at 8
  handler: Undefined variable $undefined at 9
["one","one","array"]
strict string
    TypeError: mixed_(): Argument #1 ($text) must be of type string, Name given at 22
hook
    load LazyHook
"one"
typed hook
  ["LazyTyped","go"]
usort
  [1,2]
filter
    load LazyFilter
[["LazyFilter","go"],["LazyFilter","go"]]
walk
    load LazyWalk
  0
null
nested
    nested LazyNested
  TypeError: one(): Argument #1 ($call) must be of type callable, array given at 20
references
    load LazyReference
"one"
destructor
    load LazyDestroy
  destroyed
"ran"
exit
    load Absent2
  TypeError: one(): Argument #1 ($call) must be of type callable, array given at 20
exits
    load Absent3
  leaving
