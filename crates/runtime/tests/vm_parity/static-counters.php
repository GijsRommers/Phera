<?php
// `++`, `--` and `op=` of a whole static property, and what they may not do:
// break the type, write past the scope, or lose a reference.

namespace Counters;

class Base
{
    protected static int $made = 0;
    public static ?int $maybe = null;
    public static float $sum = 0.5;
    public static string $text = 'a';
    public static $any = 'az';
    public static int|string $either = 5;
    public static int $top = PHP_INT_MAX;
    public private(set) static int $guarded = 1;
    public static array $list = [1];
    public static int $unset;
    private static int $own = 10;

    public function __construct(string $label = '') { static::$made++; }
    public static function made(): int { return static::$made; }
    public static function guard(): int { return ++static::$guarded; }
    public static function own(): int { return static::$own += 2; }
    public static function late(int $by): array
    {
        return [static::$made += $by, static::$made--, --static::$made, static::$made];
    }
}
class Child extends Base
{
    protected static int $made = 100;
    public function __construct() { parent::__construct('child'); }
    public function wider(): static { return new static(); }
}
class Same extends Base {}

function attempt(string $name, \Closure $run): void
{
    try {
        echo $name, ': ', json_encode($run()), "\n";
    } catch (\Throwable $error) {
        echo $name, ': ', $error::class, ': ', $error->getMessage(), ', line ', $error->getLine(), "\n";
    }
}
set_error_handler(function (int $level, string $message): bool {
    echo "[$message] ";
    return true;
});

for ($round = 0; $round < 3; $round++) {
    new Base; new Child; new Same; (new Child)->wider();
    attempt('made', fn() => [Base::made(), Child::made(), Same::made()]);
    attempt('late', fn() => [Base::late(5), Child::late(7), Same::late(-1)]);
    attempt('null', fn() => [Base::$maybe++, Base::$maybe, Base::$maybe--]);
    attempt('float', fn() => [Base::$sum++, Base::$sum += 2, Base::$sum *= 1.5]);
    attempt('int sum', fn() => Base::$top += 1);
    attempt('int step', fn() => Base::$top++);
    attempt('int kept', fn() => Base::$top);
    attempt('text', fn() => [Base::$text .= 'b', Base::$text .= 7]);
    attempt('text sum', fn() => Base::$text += 1);
    attempt('any', fn() => [Base::$any++, Base::$any, Base::$any .= '!']);
    attempt('either', fn() => [Base::$either++, Base::$either .= 'x', Base::$either = 5]);
    attempt('guarded', fn() => Base::$guarded++);
    attempt('guarded op', fn() => Base::$guarded += 1);
    attempt('guard', fn() => Base::guard());
    attempt('list', fn() => Base::$list += [4 => 2]);
    attempt('list step', fn() => Base::$list++);
    attempt('unset', fn() => Base::$unset++);
    attempt('unset op', fn() => Base::$unset += 1);
    attempt('missing', fn() => Base::$nothing++);
    attempt('protected', fn() => Base::$made++);
    attempt('own', fn() => [Base::own(), Child::own()]);
    attempt('zero', fn() => Child::$either %= 0);
}

// Shared with a variable, the property still has its type.
$alias = &Base::$either;
attempt('alias', function () use (&$alias) { Base::$either++; return [$alias, $alias .= 'y', Base::$either]; });
$typed = &Base::$sum;
attempt('typed', function () use (&$typed) { Base::$sum++; $typed += 1; return [$typed, Base::$sum]; });
unset($alias, $typed);
attempt('after', fn() => [Base::$sum++, Base::$sum, Base::$either .= 'z']);
