<?php
// The arguments of attributes and the defaults of parameters, read by
// requests that each declare something else. MODE is a, b or c.

namespace App;

use Attribute;
use Other\Aliased as Short;

$mode = $_GET['mode'] ?? getenv('MODE') ?: 'a';

// What the expressions refer to differs in each request.
define('App\MODE', "mode-$mode");
if ($mode === 'a') {
    class Limits { const MAX = 10; public const KIND = 'first'; }
} elseif ($mode === 'b') {
    class Limits { const MAX = 20.5; public const KIND = [1, 2]; }
} else {
    class Limits { private const MAX = 30; #[\Deprecated('old')] public const KIND = 'third'; }
}

#[Attribute(Attribute::TARGET_ALL | Attribute::IS_REPEATABLE)]
final class Info
{
    public array $given;
    public function __construct(mixed ...$given) { $this->given = $given; }
}

enum Level: string { case Low = 'low'; case High = 'high'; const Top = self::High; }

class Options { public int $seen = 0; public function __construct(public mixed $name = null) {} }

trait Labelled
{
    #[Info(self::NAME, scope: self::class, line: __LINE__, in: __CLASS__, trait: __TRAIT__)]
    public function label(string $prefix = self::NAME . '!', $class = __CLASS__) {}
}
class First { const NAME = 'one'; use Labelled; }
class Second { const NAME = 'two'; use Labelled; }

class Subject
{
    private const SECRET = 'private';

    #[Info(self::SECRET, Level::Top, Level::High->value, namespace: __NAMESPACE__)]
    public $plain;

    #[Info(new Options(name: Short::class), [Level::Low, 'k' => MODE], 1 + 2 * 3)]
    public function objects() {}

    #[Info(static function (int $by) { static $total = 0; return $total += $by; })]
    public function closure() {}

    #[Info(strtoupper(...), \strrev(...))]
    public function callables() {}

    #[Info(Limits::MAX)]
    #[Info(Limits::KIND)]
    public function varying() {}

    #[Info(MISSING)]
    public function missing() {}

    #[Info(Limits::NOTHING)]
    public function noConstant() {}

    public function defaults(
        $level = Level::Low,
        $made = new Options('default'),
        $mode = MODE,
        $file = __FUNCTION__ . ':' . __LINE__,
        $limit = Limits::MAX,
    ) {}
}

set_error_handler(function ($number, $message, $file, $line) {
    echo "  handler: $message at ", basename($file), ":$line\n";
    return true;
});

function show(string $title, callable $read): void
{
    echo "$title\n";
    try {
        print_r($read());
        echo "\n";
    } catch (\Throwable $error) {
        echo '  ', $error::class, ': ', $error->getMessage(), "\n";
    }
}

function attributes(string $class, string $method): array
{
    return (new \ReflectionMethod($class, $method))->getAttributes(Info::class);
}

// The trait's one expression, read for the two classes in either order.
$classes = $mode === 'b' ? [Second::class, First::class] : [First::class, Second::class];
foreach ($classes as $class) {
    show("label of $class", fn() => attributes($class, 'label')[0]->getArguments());
    foreach ([0, 1] as $position) {
        show("default $position of $class", fn() => (new \ReflectionParameter([$class, 'label'], $position))->getDefaultValue());
    }
}

show('plain', fn() => (new \ReflectionProperty(Subject::class, 'plain'))->getAttributes()[0]->newInstance());
foreach ([1, 2] as $round) {
    show("objects $round", function () {
        $info = attributes(Subject::class, 'objects')[0]->newInstance();
        $info->given[0]->seen++;
        return $info;
    });
    show("closure $round", function () {
        [$add] = attributes(Subject::class, 'closure')[0]->getArguments();
        [$again] = attributes(Subject::class, 'closure')[0]->getArguments();
        return [$add(2), $add(3), $again(10), (string) (new \ReflectionFunction($add))->getStartLine()];
    });
    show("callables $round", fn() => array_map(fn($call) => $call('abc'), attributes(Subject::class, 'callables')[0]->getArguments()));
    foreach ([0, 1] as $position) {
        show("varying $position $round", fn() => attributes(Subject::class, 'varying')[$position]->getArguments());
    }
    show("missing $round", fn() => attributes(Subject::class, 'missing')[0]->getArguments());
    show("no constant $round", fn() => attributes(Subject::class, 'noConstant')[0]->newInstance());
    if ($mode === 'b') {
        define('App\MISSING', 'now there');
    }
}
show('default of the trait', fn() => (new \ReflectionParameter([Labelled::class, 'label'], 1))->getDefaultValue());
foreach ((new \ReflectionMethod(Subject::class, 'defaults'))->getParameters() as $parameter) {
    show('default ' . $parameter->getName(), fn() => $parameter->getDefaultValue());
}

// Arguments made of literals and class constants need no code of their own,
// except where PHP code sees that they are evaluated.
interface Method { const GET = 'GET'; const POST = 'POST'; const float RATIO = 1; }
trait Hidden { const NAME = 'hidden'; }
#[Attribute(Attribute::TARGET_METHOD | Attribute::TARGET_CLASS)]
class Route
{
    public string $text = '';
    public function __construct(public array $methods = [], public int $flags = 0, mixed $more = null)
    {
        $this->methods[] = 'added';
        $this->text = json_encode($more, JSON_PRESERVE_ZERO_FRACTION);
    }
}
#[Attribute(Attribute::TARGET_PROPERTY | Limits::MAX)]
class Flagged {}
#[Attribute([1, 2])]
class Listed {}

class Values
{
    #[Route(['GET', Method::POST], more: ['a' => ['b' => [-1, 1.5, null, true, '7' => Method::GET, 'x']], 3 => [], 'last'])]
    public function lists() {}

    #[Route(flags: Attribute::TARGET_CLASS | 64 | Attribute::IS_REPEATABLE, methods: ['only' => 'x'], more: Method::RATIO)]
    public function flags() {}

    #[Route([Limits::KIND, 'and' => [Limits::KIND]], more: 'a' | 'b')]
    public function varying() {}

    #[Route([Method::GET], 1 | Limits::MAX)]
    public function sum() {}

    #[Route([Hidden::NAME])]
    public function ofTrait() {}

    #[Route([Later::ONE, Later::TWO, Later::ONE])]
    public function loaded() {}

    #[Route([Level::Low, Level::Top, Limits::NOTHING])]
    public function cases() {}

    #[Flagged]
    #[Listed]
    #[Route([9223372036854775807 => 'x', 'y'])]
    public function wrong() {}

    public function defaults($list = ['GET', Method::POST], $flags = Attribute::TARGET_CLASS | 4, $kinds = [Limits::KIND]) {}
}
spl_autoload_register(function ($class) {
    echo "  load $class\n";
    if ($class === 'App\Later') {
        eval('namespace App; class Later { const ONE = 1; const TWO = self::ONE + 1; }');
    }
});

foreach ([1, 2] as $round) {
    foreach (['lists', 'flags', 'varying', 'sum', 'ofTrait', 'loaded', 'cases', 'wrong'] as $name) {
        foreach ((new \ReflectionMethod(Values::class, $name))->getAttributes() as $attribute) {
            $title = "$name {$attribute->getName()} $round";
            show("$title arguments", function () use ($attribute) {
                $arguments = $attribute->getArguments();
                $arguments[0][] = 'changed';
                return $attribute->getArguments();
            });
            show("$title instance", fn() => $attribute->newInstance());
        }
    }
    foreach ((new \ReflectionMethod(Values::class, 'defaults'))->getParameters() as $parameter) {
        show('default ' . $parameter->getName(), fn() => $parameter->getDefaultValue());
    }
}
