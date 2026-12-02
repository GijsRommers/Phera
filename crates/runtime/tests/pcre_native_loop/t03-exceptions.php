<?php
// A callback, or a __toString() it asks for, that throws.
class Boom
{
    public function __toString(): string
    {
        throw new Exception('boom');
    }
}

function thrower($m)
{
    if ($m[0] == 2) {
        throw new RuntimeException('two');
    }
    return 'n';
}

class Throws
{
    public static function cb($m)
    {
        return thrower($m);
    }
}

function report(Throwable $e, $count, bool $trace = true)
{
    echo get_class($e), ': ', $e->getMessage(), ' count=', var_export($count, true),
        ' error=', preg_last_error(), "\n", $trace ? $e->getTraceAsString() . "\n" : '';
}

for ($round = 0; $round < 2; $round++) {
    echo "round $round\n";
    $count = null;
    try {
        preg_replace_callback('/\d/', 'thrower', ['a1b2c3', 'd4', 'e', 'f5'], -1, $count);
    } catch (RuntimeException $e) {
        report($e, $count);
    }
    $count = null;
    try {
        preg_replace_callback('/\d/', 'thrower', ['a1b2c3', 'e'], -1, $count);
    } catch (RuntimeException $e) {
        report($e, $count);
    }
    $count = null;
    try {
        preg_replace_callback('/\d/', fn ($m) => throw new LogicException('x'), 'a1b2', -1, $count);
    } catch (LogicException $e) {
        report($e, $count);
    }
    $count = null;
    try {
        preg_replace_callback(['/\d/', '/(/'], fn ($m) => throw new LogicException('y'), ['a1', 'b2'], -1, $count);
    } catch (LogicException $e) {
        report($e, $count);
    }
    $count = null;
    try {
        preg_replace_callback('/\d/', fn ($m) => new Boom(), ['a1b2', 'c3'], -1, $count);
    } catch (Exception $e) {
        report($e, $count);
    }
    $count = null;
    try {
        preg_replace_callback('/\d/', fn ($m) => new stdClass(), 'a1b2', -1, $count);
    } catch (Error $e) {
        report($e, $count);
    }
    $count = null;
    try {
        preg_replace_callback_array(
            ['/a/' => fn ($m) => 'b', '/b/' => function ($m) { throw new LogicException('L'); }],
            ['ab', 'c'],
            -1,
            $count,
        );
    } catch (LogicException $e) {
        report($e, $count);
    }
    // The same through the async path: a 'Class::method' string, a
    // by-reference parameter. (Its traces leave out the built-in, as they
    // did before: an async call into PHP does not put it there yet.)
    $count = null;
    try {
        preg_replace_callback('/\d/', 'Throws::cb', ['a1b2c3', 'd4', 'e', 'f5'], -1, $count);
    } catch (RuntimeException $e) {
        report($e, $count, false);
    }
    $count = null;
    try {
        preg_replace_callback('/\d/', function (&$m) { return thrower($m); }, ['a1b2c3', 'd4'], -1, $count);
    } catch (RuntimeException $e) {
        report($e, $count, false);
    }
    $count = null;
    try {
        preg_replace_callback_array(['/a/' => 'Throws::cb', '/\d/' => 'Throws::cb'], ['a1b2', 'c'], -1, $count);
    } catch (RuntimeException $e) {
        report($e, $count, false);
    }
    // Caught inside the callback: the call goes on.
    echo preg_replace_callback('/\d/', function ($m) {
        try {
            throw new Exception('inner');
        } catch (Exception $e) {
            return $e->getMessage();
        }
    }, 'a1'), "\n";
    // A callback whose exception is caught by an outer callback.
    echo preg_replace_callback('/\w+/', function ($m) {
        try {
            return preg_replace_callback('/./', fn ($n) => throw new Exception("in $n[0]"), $m[0]);
        } catch (Exception $e) {
            return $e->getMessage();
        }
    }, 'ab cd'), "\n";
}
try {
    preg_replace_callback('/\d/', fn ($m) => throw new DomainException('uncaught'), 'a1');
} finally {
    echo "finally\n";
}
