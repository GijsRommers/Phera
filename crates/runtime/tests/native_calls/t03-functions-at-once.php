<?php
// Functions of the engine that run where they are called: their results,
// their warnings and what the trace of a failure shows.
namespace App;

function show(string $label, mixed $value): void
{
    \printf("%s: %s\n", $label, \var_export($value, true));
}
function attempt(string $label, callable $run): void
{
    try {
        show($label, $run());
    } catch (\Throwable $error) {
        echo $label, ': ', $error::class, ' ', $error->getMessage(), "\n";
        foreach ($error->getTrace() as $frame) {
            echo '  ', $frame['class'] ?? '', $frame['type'] ?? '', $frame['function'],
                ' ', $frame['line'] ?? '-', ' ', \json_encode(\array_map(\get_debug_type(...), $frame['args'] ?? [])), "\n";
        }
    }
}

function arguments($a, $b = 2, ...$rest)
{
    $a = 'changed';
    return [\func_num_args(), \func_get_args(), \func_get_arg(0)];
}
show('arguments', arguments(1));
show('arguments', arguments(1, 3, 4, 5));
attempt('position', function () { return \func_get_arg(3); });
attempt('negative', function () { return \func_get_arg(-1); });
attempt('position type', function () { return \func_get_arg('x'); });
attempt('too many', function () { return \func_num_args(1); });
attempt('dynamic', function () { $f = 'func_get_args'; return $f(); });
attempt('through callback', fn() => \array_map('func_num_args', [1]));
attempt('call_user_func', fn() => \call_user_func('compact', 'a'));

function scope()
{
    $one = 1;
    $two = [2];
    $ref = &$two;
    $all = \get_defined_vars();
    $some = \compact('one', ['two', ['ref']], 'missing');
    $count = \extract(['one' => 'new', 'three' => 3, '1x' => 5]);
    $skipped = \extract(['one' => 'other'], EXTR_SKIP);
    $prefixed = \extract(['one' => 'other', 5 => 'five'], EXTR_PREFIX_ALL, 'p');
    return [$all, $some, $count, $skipped, $prefixed, $one, $three, $p_one, $p_5];
}
show('scope', scope());
attempt('extract this', function () { return \extract(['this' => 4]); });
foreach ([EXTR_OVERWRITE, EXTR_SKIP, EXTR_PREFIX_SAME, EXTR_PREFIX_ALL, EXTR_PREFIX_INVALID, EXTR_IF_EXISTS] as $mode) {
    foreach ([0, EXTR_REFS] as $kind) {
        attempt("extract this $mode", function () use ($mode, $kind) {
            $source = ['new' => 1, 'this' => 2, '0k' => 3];
            $count = \extract($source, $mode | $kind, 'p');
            unset($source);
            $names = \array_keys(\get_defined_vars());
            \sort($names);
            return [$count, $names];
        });
    }
}
show('no this', (static fn() => \compact('this'))());
attempt('compact nothing', function () { return \compact(); });
attempt('extract flags', function () { return \extract([], 99); });
attempt('extract prefix', function () { return \extract([], EXTR_PREFIX_ALL); });
attempt('extract type', function () { return \extract('x'); });
class Scoped
{
    public function run()
    {
        $here = 1;
        return \array_keys(\compact('this', 'here'));
    }
}
show('this', (new Scoped)->run());

\set_error_handler(function (int $level, string $message, string $file, int $line) {
    echo "[$level] $message @$line\n";
    foreach (\array_slice(\debug_backtrace(), 1) as $frame) {
        echo '    ', $frame['function'], ' ', \count($frame['args'] ?? []), ' ', $frame['line'] ?? '-', "\n";
    }
    return true;
});
function warned()
{
    $a = \compact('nothing', 'other');
    $b = \define('App\TWICE', 1);
    $c = \define('App\TWICE', 2);
    $d = \ob_end_clean();
    $e = \ob_get_clean();
    $f = \func_get_args(...[]);
    return [$a, $b, $c, $d, $e, $f];
}
show('warned', warned());
attempt('thrown compact', function () {
    \set_error_handler(function ($level, $message) { throw new \ErrorException($message); });
    try {
        $result = 'before';
        $result = \compact('nothing');
    } finally {
        \restore_error_handler();
        show('kept', $result);
    }
});
show('defined', \App\TWICE);
attempt('class constant', function () { return \define('A::B', 1); });

$first = function ($e) { echo 'first ', $e->getMessage(), "\n"; };
class Handler
{
    public function __construct(public string $name) {}
    public function __destruct() { echo "gone {$this->name}\n"; }
    public function handle($e) { echo $this->name, "\n"; }
    public function __invoke($e) { echo $this->name, "\n"; }
}
show('none', \set_exception_handler($first) === null);
show('same', \set_exception_handler([new Handler('array'), 'handle']) === $first);
show('get', \get_exception_handler()[1]);
show('was array', \set_exception_handler(new Handler('invoked'))[1]);
show('restore', \restore_exception_handler());
echo "after restore\n";
show('null', \set_exception_handler(null)[1]);
show('empty', \get_exception_handler());
show('restore', \restore_exception_handler());
show('restore', \restore_exception_handler());
echo "after all\n";
show('restored', \get_exception_handler() === $first);
\restore_exception_handler();
\restore_exception_handler();
\restore_exception_handler();
show('nothing', \get_exception_handler());
attempt('bad method', function () { return \set_exception_handler([new Scoped, 'nope']); });
attempt('bad object', function () { return \set_error_handler(new Scoped); });
attempt('bad count', function () { return \restore_error_handler(1); });
show('levels', \set_error_handler(fn() => print("notices\n"), E_USER_NOTICE) instanceof \Closure);
\trigger_error('seen');
\restore_error_handler();
\trigger_error('seen by the first');
show('get error', \get_error_handler() instanceof \Closure);

function buffers()
{
    $levels = [\ob_get_level()];
    \ob_start();
    echo 'outer';
    $levels[] = \ob_get_level();
    \ob_start(null, 0, PHP_OUTPUT_HANDLER_STDFLAGS ^ PHP_OUTPUT_HANDLER_REMOVABLE);
    echo 'inner';
    $length = \ob_get_length();
    $contents = \ob_get_contents();
    $denied = \ob_get_clean();
    $cleaned = \ob_clean();
    $empty = \ob_get_contents();
    $status = \ob_get_status(true);
    $handlers = \ob_list_handlers();
    return [$levels, $length, $contents, $denied, $cleaned, $empty, $status, $handlers];
}
$state = buffers();
\ob_start(fn($text) => \strtoupper($text));
echo 'handled';
$handled = \ob_get_clean();
\ob_start();
echo 'plain';
$plain = \ob_get_clean();
\ob_start();
echo 'dropped';
$ended = \ob_end_clean();
\ob_start();
echo 'flushed|';
$flushed = \ob_get_flush();
$level = \ob_get_level();
echo \json_encode([$handled, $plain, $ended, $flushed, $level]), "\n";
echo \var_export($state, true), "\n";
attempt('ob argument', function () { return \ob_get_level(1); });
\ob_start(function ($text) {
    return $text . \ob_get_level() . \count(\ob_list_handlers());
});
echo 'in handler ';
\ob_end_flush();
echo "\n";

show('reporting', \error_reporting());
show('reporting', \error_reporting(E_ALL & ~E_WARNING));
show('reporting', \error_reporting(null));
attempt('reporting type', function () { return \error_reporting('x'); });
\error_reporting(E_ALL);
show('extension', [\extension_loaded('Standard'), \extension_loaded('nope')]);
show('version', [\phpversion() === PHP_VERSION, \phpversion('nope')]);
attempt('extension type', function () { return \extension_loaded([]); });
attempt('named', function () { return \compact(var_name: 'level'); });
attempt('named handler', function () { return \set_error_handler(callback: null, error_levels: 1) instanceof \Closure; });
\restore_error_handler();
