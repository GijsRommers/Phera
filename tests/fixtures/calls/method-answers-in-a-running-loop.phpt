--TEST--
Methods that answer with a list, a constant, a builtin or an empty loop, from hot functions
--FILE--
<?php
// Small methods whose answer needs no frame, called from hot functions.
enum Level: int { case Low = 1; case High = 2; }
class Tag {
    const NAME = 'tag';
    const LIST = ['a', 'b'];
    const LEVEL = Level::Low;
    const SUM = self::PART * 2;
    const PART = 21;
    public function __construct(protected string $label = 'x', protected mixed $extra = 1.5, protected array $items = []) {}
    public function pair() { return [$this->label, 'round']; }
    public function triple(): array { return [$this->label, $this->extra, 7]; }
    public function name() { return static::NAME; }
    public function level(): Level { return static::LEVEL; }
    public function list(): array { return static::LIST; }
    public function sum(): int { return static::SUM; }
    public function wrong(): int { return static::NAME; }
    public function size(array $values): int { return count($values); }
    public function length(string $text) { return strlen($text); }
    public function typed($value): bool { return is_int($value); }
    public function kind($value) { return gettype($value); }
    public function each() { foreach ($this->items as $item) { echo $item, ' '; } }
    public function add($item): void { $this->items[] = $item; }
    public function &share() { return $this->label; }
}
class Child extends Tag { const NAME = 'child'; const LEVEL = Level::High; const PART = 4; const SUM = self::PART + 1; }
class Hidden extends Tag { private const SECRET = 5; public function secret() { return static::SECRET; } }
class Deeper extends Hidden { private const SECRET = 6; }
class Late { public string $value; public function get() { return [$this->value, 1]; } }
class Noisy extends Tag { public function __destruct() { echo '~', $this->label, ' '; } }

function answers(Tag $tag, int $rounds): array {
    $out = [];
    for ($i = 0; $i < $rounds; $i++) {
        $pair = $tag->pair();
        $pair[] = $i;
        $triple = $tag->triple();
        $out = [$pair, $triple, $tag->name(), $tag->level(), $tag->list(), $tag->sum(),
            $tag->size($pair), $tag->size([]), $tag->length('abc'), $tag->typed($i), $tag->typed('1'),
            $tag->kind($i), $tag->kind(null), $tag->kind(1.5), $tag->kind(true), $tag->kind($tag), $tag->each()];
    }
    return $out;
}
foreach ([new Tag, new Child('c', Level::Low), new Tag('n', null), new Child('o', new ArrayObject)] as $tag) {
    echo json_encode(answers($tag, 500)), "\n";
}

function attempt(string $what, callable $call): void {
    for ($i = 0; $i < 300; $i++) {
        try {
            $answer = json_encode($call($i));
        } catch (Error $error) {
            $answer = get_class($error) . ': ' . str_replace(__FILE__, "FILE", $error->getMessage()) . ' line ' . $error->getLine() . ' trace ' . count($error->getTrace());
        }
        if ($i === 0 || $answer !== $last) {
            echo "$what $i $answer\n";
        }
        $last = $answer;
    }
}
$tag = new Tag;
$late = new Late;
attempt('type', fn($i) => $tag->wrong());
attempt('uninitialized', function ($i) use ($late) { if ($i === 200) { $late->value = 'set'; } return $late->get(); });
attempt('coerced', fn($i) => $tag->length($i < 200 ? 12345 : 'ab'));
attempt('null', fn($i) => $tag->size($i < 200 ? [1, 2] : null));
attempt('private', fn($i) => ($i < 200 ? new Hidden : new Deeper)->secret());
attempt('other class', fn($i) => ($i % 100 < 50 ? new Tag : new Child)->name());

// A reference in the property, and as the argument.
function referenced(Tag $tag): void {
    for ($i = 0; $i < 300; $i++) {
        if ($i === 150) { $alias = &$tag->share(); $alias = 'changed'; }
        $values = [1, 2, 3];
        $view = &$values;
        $pair = $tag->pair();
        $size = $tag->size($values);
        $view[] = 4;
    }
    echo json_encode([$pair, $size, $tag->size($values)]), "\n";
}
referenced(new Tag);

// The loop starts to visit elements.
function grows(Tag $tag): void {
    for ($i = 0; $i < 300; $i++) {
        if ($i === 297) { $tag->add('one'); }
        $tag->each();
    }
    echo "\n";
}
grows(new Tag);

// What an answer replaces, and a receiver nobody else holds, go at once.
function released(int $rounds): void {
    for ($i = 0; $i < $rounds; $i++) {
        $old = new Noisy("old$i");
        $old = (new Noisy("temporary$i"))->pair();
        (new Noisy("unused$i"))->name();
        echo (new Noisy("argument$i"))->kind(new Noisy("inner$i")), ' ', $old[0], "\n";
    }
}
released(2);
ob_start();
released(300);
echo md5(ob_get_clean()), "\n";
--EXPECT--
[["x","round",499],["x",1.5,7],"tag",1,["a","b"],42,3,0,3,true,false,"integer","NULL","double","boolean","object",null]
[["c","round",499],["c",1,7],"child",2,["a","b"],5,3,0,3,true,false,"integer","NULL","double","boolean","object",null]
[["n","round",499],["n",null,7],"tag",1,["a","b"],42,3,0,3,true,false,"integer","NULL","double","boolean","object",null]
[["o","round",499],["o",{},7],"child",2,["a","b"],5,3,0,3,true,false,"integer","NULL","double","boolean","object",null]
type 0 TypeError: Tag::wrong(): Return value must be of type int, string returned line 17 trace 3
uninitialized 0 Error: Typed property Late::$value must not be accessed before initialization line 29 trace 3
uninitialized 200 ["set",1]
coerced 0 5
coerced 200 2
null 0 2
null 200 TypeError: Tag::size(): Argument #1 ($values) must be of type array, null given, called in FILE on line 66 line 18 trace 3
private 0 5
private 200 Error: Cannot access private constant Deeper::SECRET line 27 trace 3
other class 0 "tag"
other class 50 "child"
other class 100 "tag"
other class 150 "child"
other class 200 "tag"
other class 250 "child"
[["changed","round"],3,4]
one one one 
~temporary0 ~old0 ~unused0 ~inner0 ~argument0 object temporary0
~temporary1 ~old1 ~unused1 ~inner1 ~argument1 object temporary1
5abc52d3a4c2235a8b15d694f4ea8395
