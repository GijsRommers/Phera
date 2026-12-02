<?php
// Class constants through `self::`, `static::`, `parent::`, a named class,
// an interface, an object and a string, with late static binding,
// visibility, enums and errors.
interface Formats {
    const ATOM = 'Y-m-d\TH:i:sP';
    const ISO_FORMAT_REGEXP = '(O[YDHhms]|[Hh]{1,2}|LTS|LT|Do)';
}
abstract class Model implements Formats {
    const CREATED_AT = 'created_at';
    const UPDATED_AT = 'updated_at';
    protected const HIDDEN = 'model hidden';
    private const SECRET = 'model secret';
    const DERIVED = self::CREATED_AT . '/' . self::UPDATED_AT;
    public function createdAt() { return static::CREATED_AT; }
    public function own() { return self::CREATED_AT; }
    public function hidden() { return static::HIDDEN; }
    public function secret() { return self::SECRET; }
    public function viaStaticClass() { $class = static::class; return $class::CREATED_AT; }
    public function viaObject() { return $this::UPDATED_AT; }
    public function iso($input) { return preg_match('/^' . self::ISO_FORMAT_REGEXP . '/', $input); }
    public static function staticCreatedAt() { return static::CREATED_AT; }
    public function inClosure() { return (fn () => static::CREATED_AT . ' ' . self::CREATED_AT)(); }
}
class Post extends Model {
    const CREATED_AT = 'posted_at';
    protected const HIDDEN = 'post hidden';
    public function parentCreated() { return parent::CREATED_AT; }
}
class Comment extends Model {}
trait Named { public function traitConstant() { return self::NAME . ' ' . static::NAME; } }
class WithTrait { use Named; const NAME = 'with trait'; }
class SubWithTrait extends WithTrait { const NAME = 'sub with trait'; }
enum Unit: string {
    case Year = 'year';
    case Month = 'month';
    const DEFAULT = self::Month;
    public function toName(): string { return $this->value; }
    public static function fromYear(): self { return self::Year; }
}
enum Suit { case Hearts; case Spades; }

$models = [new Post, new Comment];
$seen = [];
for ($i = 0; $i < 3000; $i++) {
    $m = $models[$i % 2];
    $key = get_class($m);
    $seen[$key] = [$m->createdAt(), $m->own(), $m->hidden(), $m->secret(), $m->viaStaticClass(), $m->viaObject(),
        $m->iso('LTS x'), $m::staticCreatedAt(), $m->inClosure(), Model::DERIVED, Formats::ATOM, Post::ATOM];
    $u = $i % 3 ? Unit::Year : Unit::DEFAULT;
    $seen[$u->toName()] = [$u === Unit::fromYear(), Unit::Month->value, Suit::Spades->name, Suit::Hearts === Suit::Hearts];
}
var_export($seen); echo "\n";
echo (new Post)->parentCreated(), "\n";
echo (new WithTrait)->traitConstant(), "\n";
echo (new SubWithTrait)->traitConstant(), "\n";
$name = 'Post';
echo $name::CREATED_AT, ' ', constant('Post::CREATED_AT'), "\n";

foreach (['Model::HIDDEN', 'Model::SECRET', 'Model::MISSING', 'Missing::X', 'Unit::Week'] as $expression) {
    try {
        echo eval("return $expression;"), "\n";
    } catch (Error $e) {
        echo get_class($e), ': ', $e->getMessage(), "\n";
    }
}
for ($i = 0; $i < 3; $i++) {
    try { echo Post::SECRET, "\n"; } catch (Error $e) { echo $e->getMessage(), "\n"; }
    try { $n = 'Comment'; echo $n::HIDDEN, "\n"; } catch (Error $e) { echo $e->getMessage(), "\n"; }
}
// Constants with a value computed on first read, in a loop.
class Lazy { const A = self::B * 2; const B = 21; const LIST = [self::A, self::B]; }
$sum = 0;
for ($i = 0; $i < 1000; $i++) { $sum += Lazy::A + Lazy::LIST[1]; }
echo $sum, "\n";
