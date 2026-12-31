<?php
namespace App;

interface HasLimits { const LIMIT = 7; public function limit(int $n = self::LIMIT); }

class Base
{
    const EARLY = 'early';
    protected const HIDDEN = 'base hidden';
    private const SECRET = 'base secret';
    public const float RATIO = 1;
    const int|float EITHER = 1;
    const NEGATIVE = -3;
    const MASK = 1 | 4;
    const JOINED = 'a' . 'b';
    const FROM_OTHER = self::EARLY . '!';
    const LIST = ['x', 'y'];
    const NOTHING = null;
    const YES = true;
    #[\Deprecated('use EARLY')] const OLD = 'old';
    const COPY = \PHP_INT_SIZE;

    function read() { return [self::EARLY, static::EARLY, self::HIDDEN, self::SECRET, self::RATIO, self::EITHER,
        self::NEGATIVE, self::MASK, self::JOINED, self::FROM_OTHER, self::LIST, self::NOTHING, self::YES, self::COPY,
        Base::EARLY, \App\Base::SECRET, namespace\Base::NEGATIVE, SELF::LATE]; }
    function old() { return self::OLD; }
    function closure() { return function () { return self::EARLY; }; }
    function arrow() { return fn() => [self::EARLY, static::EARLY]; }
    function known($v) { return [in_array($v, [self::EARLY, self::JOINED], true), \in_array($v, [self::EARLY, self::JOINED]),
        in_array(self::EARLY, ['early', 'x'], true), \in_array($v, [self::NEGATIVE, self::MASK], true)]; }
    function pick($v) { return match ($v) { self::EARLY => 'E', self::JOINED, self::MASK => 'J', self::RATIO => 'R', default => 'none' }; }
    function pickOnly($v) { return match ($v) { self::EARLY => 'E', self::JOINED => 'J' }; }
    function pickTrue($n) { return match (true) { $n > self::MASK => 'more', $n === self::MASK => 'same', default => 'less' }; }
    function choose($v) { switch ($v) { case self::EARLY: return 1; case self::MASK: return 2; default: return 3; } }
    function undefinedMatch() { return match ($nothing) { self::EARLY => 1, self::JOINED => 2,
        self::MASK => 3,
        default => 'default' }; }
    function undefinedSwitch() { switch ($nothing) { case self::EARLY: return 1;
        case self::JOINED: return 2;
        case self::MASK: return 3; } return 'after'; }
    function order() { return $gone . self::EARLY . $gone2; }
    function compare() { return [$gone === self::EARLY, self::EARLY === $gone, $gone == self::MASK, self::MASK + $gone]; }
    function keys() { $a = [self::EARLY => 1, self::MASK => 2]; $a[self::EARLY]++; return [$a, isset($a[self::JOINED]), $a[self::MASK] ?? 0, self::LIST[1], self::EARLY[1]]; }
    function defaults($x = self::EARLY, $y = self::MASK + 1) { return [$x, $y]; }
    function interpolate() { return "v: {${'x'}}" . self::EARLY; }
    function reference() { $x = self::EARLY; $y = &$x; $y .= '?'; return [$x, self::EARLY]; }
    function dynamic($n) { return self::{$n}; }
    static function st() { static $s = self::EARLY; $s .= '+'; return $s; }
    function gen() { yield self::EARLY; yield self::MASK => self::JOINED; }
    function truth() { return [self::YES ? 1 : 2, self::NOTHING ?? 'null', !self::YES, self::YES && $this->none, (string) self::MASK, (int) '5' + self::MASK]; }
    function call() { return [strlen(self::EARLY), \strtoupper(self::EARLY), \sprintf('%s-%d', self::EARLY, self::MASK), \constant('self::EARLY')]; }
    function inner() { return new class { const EARLY = 'inner'; const DEEP = 'deep'; function r() { return [self::EARLY, self::DEEP, Base::EARLY]; } }; }
    function afterInner() { return self::JOINED; }
    public $none = 'n';
    public string $hook { get => self::EARLY . self::MASK; }
    const LATE = 'late';
}
class Child extends Base
{
    const EARLY = 'child early';
    protected const HIDDEN = 'child hidden';
    const MASK = 9;
    private const SECRET = 'child secret';
    function own() { return [self::EARLY, parent::EARLY, self::HIDDEN, parent::HIDDEN, self::JOINED, self::SECRET, Base::EARLY]; }
}
trait Reads { const FROM_TRAIT = 'trait'; function t() { return [self::FROM_TRAIT, self::NAME, static::NAME]; } }
class One { use Reads; const NAME = 'one'; function m() { return [self::NAME, self::FROM_TRAIT]; } }
class Two { use Reads; const NAME = 'two'; }
enum Suit: string { const Wild = self::Spades; const PLAIN = 'plain'; case Hearts = 'H'; case Spades = 'S';
    function r() { return [self::Hearts, self::Wild, self::PLAIN, self::Hearts->value]; }
    static function pick(self $s) { return match ($s) { self::Hearts => 'red', self::Spades => 'black' }; } }
class Limits implements HasLimits { function limit(int $n = self::LIMIT) { return [$n, self::LIMIT, HasLimits::LIMIT]; } }
class Wrong { const A = 1; private const P = 'p';
    function missing() {
        return self::A

            + self::MISSING;
    }
    static function reach() { return [self::P, Wrong::P]; }
    function other() { return Secret::HID; }
    function named() { function named_inner() { return Wrong::A; } return named_inner(); }
}
class Secret { private const HID = 1; }

set_error_handler(function ($n, $m, $f, $l) { echo "  [$n] $m @$l\n"; return true; });
$b = new Base; $c = new Child;
foreach ([$b, $c] as $o) {
    var_dump($o->read(), ($o->closure())(), ($o->arrow())(), $o->defaults(), $o->hook, $o->reference(), Base::st(), iterator_to_array($o->gen()));
    foreach (['early', 'child early', 'ab', 5, -3, 1.0, 1, null, '5'] as $v) echo json_encode([$v, $o->known($v), $o->pick($v), $o->choose($v), $o->pickTrue($v)]), "\n";
    var_dump($o->undefinedMatch(), $o->undefinedSwitch(), $o->order(), $o->compare(), $o->keys(), $o->truth(), $o->call(), $o->inner()->r(), $o->afterInner(), $o->dynamic('MASK'), $o->old());
}
var_dump($c->own(), \Closure::bind(function () { return self::EARLY; }, null, Child::class)(), \Closure::bind($b->closure(), $c, Child::class)());
var_dump((new One)->t(), (new Two)->t(), (new One)->m(), Suit::Hearts->r(), Suit::pick(Suit::Spades), (new Limits)->limit(), Wrong::reach());
foreach ([fn() => $b->pickOnly('none'), fn() => (new Wrong)->missing(), fn() => (new Wrong)->other(), fn() => (new Wrong)->named(), fn() => Wrong::P, fn() => $b->dynamic('NOPE')] as $f)
    try { var_dump($f()); } catch (\Throwable $e) { echo get_class($e), ': ', $e->getMessage(), ' @', $e->getLine(), "\n"; }
$r = new \ReflectionClass(Base::class);
foreach ($r->getReflectionConstants() as $k) echo $k->getName(), ' ', implode(' ', \Reflection::getModifierNames($k->getModifiers())), ' ', $k->getType() ?? '-', ' ', json_encode($k->isDeprecated() ? 'deprecated' : $k->getValue()), "\n";
foreach ((new \ReflectionMethod(Base::class, 'defaults'))->getParameters() as $p) echo $p->getName(), ' ', var_export($p->isDefaultValueConstant(), true), ' ', $p->isDefaultValueConstant() ? $p->getDefaultValueConstantName() : '-', ' ', json_encode($p->getDefaultValue()), "\n";
