<?php
// `self` and `parent` in the type of a constant are those of the class that
// declares it, wherever the constant is read.

namespace Typed;

interface Shape { const ?self NONE = null; }
enum State: string implements Shape
{
    case Open = 'open';
    case Paid = 'paid';
    const self START = self::Open;
    const State NAMED = self::Paid;
    const Shape WIDE = self::Paid;
    const \UnitEnum|string UNION = self::Open;
    const ?self MAYBE = self::Paid;

    public static function start(): self { return self::START; }
    public static function other(): mixed { return Read::WRONG; }
}
class Base
{
    const State FIRST = State::START;
    const self|State OTHER = State::Paid;
    public function first(): State { return static::FIRST; }
}
class Child extends Base
{
    const State FIRST = State::Paid;
    const parent|State UP = State::Open;
}
trait Has { const State FROM_TRAIT = State::START; const self|State OWN = State::Paid; }
final class User { use Has; }

var_dump(State::START, State::NAMED, State::WIDE, State::UNION, State::MAYBE, State::NONE, State::start());
var_dump(Base::FIRST, Base::OTHER, Child::FIRST, Child::UP, new Child()->first(), User::FROM_TRAIT, User::OWN);
$name = 'START';
var_dump(State::{$name}, constant(State::class . '::START'));
enum Other { case One; const self WRONG = State::Open; const State ALSO = self::One; }
class Read { const self WRONG = State::Open; const iterable|self LIST = [1]; const object ANY = State::Open; }
class Plain { const self WRONG = State::Open; }
foreach ([fn() => Other::WRONG, fn() => Other::ALSO, fn() => Plain::WRONG, fn() => Other::WRONG, State::other(...), fn() => Read::LIST, fn() => Read::ANY] as $read) {
    try {
        var_dump($read());
    } catch (\TypeError $error) {
        echo $error->getMessage(), "\n";
    }
}
