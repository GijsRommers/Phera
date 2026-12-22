<?php
// Constants of classes that stand for a literal.

interface Limits
{
    const int MOST = 9;
    const WORD = 'interface text';
}
trait Tagged
{
    const TAG = 'tag of a trait';
    private const HIDDEN = 7;
    public function tag(): string
    {
        return self::TAG . self::HIDDEN . static::TAG;
    }
}
abstract class Base implements Limits
{
    const KIND = 'b';
    protected const STEP = 3;
    private const OWN = 'own of Base';
    const LIST = ['a' => 1, 'long key' => 'long text', 'none' => []];
    const float RATIO = 2;
    const BOTH = self::STEP | 4;
    const NOTHING = null;
    const HUGE = 0x7fffffffffff_ffff;

    public function own(): string
    {
        return self::OWN . self::KIND . static::KIND . self::WORD;
    }
    public function sum(int $rounds): int
    {
        $sum = 0;
        for ($i = 0; $i < $rounds; $i++) {
            $sum += match ($i % 4) {
                Kinds::ONE => self::STEP,
                Kinds::TWO => self::MOST,
                Kinds::THREE => self::BOTH,
                default => 1,
            };
        }
        return $sum;
    }
}
final class Leaf extends Base
{
    use Tagged;
    const KIND = 'leaf kind';
    const OWN = 'own of Leaf';
    public function all(string $key): array
    {
        return [
            parent::KIND, self::KIND, static::OWN, self::LIST[$key] ?? self::NOTHING,
            self::RATIO, Base::RATIO, self::HUGE, Limits::WORD, count(Leaf::LIST),
        ];
    }
}
class Other extends Base
{
    const STEP = 100;
    #[Deprecated]
    const OLD = 5;
    public function mixed(): string
    {
        return self::STEP . static::STEP . parent::STEP . self::KIND . self::OLD;
    }
}
class Further extends Other
{
    const STEP = 1000;
}
enum Suit: string
{
    const WILD = self::Hearts;
    const COUNT = 2;
    case Hearts = 'h';
    case Spades = 's';
    public function text(): string
    {
        return self::COUNT . $this->value . self::Spades->value . self::WILD->name;
    }
}
function reach(int $which): mixed
{
    return match ($which) {
        0 => Late::VALUE,
        1 => Base::OWN,
        2 => Base::STEP,
        3 => Tagged::TAG,
        4 => Base::KIND === 'b' ? 'same' : 'other',
        5 => Later::NAME,
        default => Suit::Hearts->text(),
    };
}

spl_autoload_register(function (string $class): void {
    echo "[load $class]";
    if ($class === 'Late') {
        eval('class Late { const VALUE = "late " . "value"; }');
    }
    if ($class === 'Later') {
        eval("class Later { const NAME = 5; }");
    }
});
set_error_handler(function (int $level, string $message): bool {
    echo "[$level $message]";
    return true;
});

final class Kinds
{
    const ONE = 1;
    const TWO = 2;
    const THREE = 3;
}

for ($i = 0; $i < 5; $i++) {
    $leaf = new Leaf();
    echo json_encode($leaf->all($i % 2 ? 'long key' : 'missing')), $leaf->tag(), $leaf->own(), "\n";
    echo $leaf->sum(50), ' ', (new Other())->mixed(), (new Further())->mixed(), "\n";
    foreach ([0, 1, 2, 3, 4, 5, 6] as $which) {
        try {
            var_dump(reach($which));
        } catch (Error $e) {
            echo get_class($e), ': ', $e->getMessage(), "\n";
        }
    }
}
