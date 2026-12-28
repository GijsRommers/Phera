--TEST--
Repeated parameter reflection preserves trait, enum and closure metadata, filter autoload and selector errors
--FILE--
<?php
#[Attribute(Attribute::TARGET_PARAMETER | Attribute::IS_REPEATABLE)]
class Hint {
    public function __construct(public string $label) {}
}
trait Handles {
    protected function handle(#[Hint('first'), Hint('second')] string $token) {}
}
class Handler {
    use Handles;
    public function __construct(private int $id) {}
}
class ChildHandler extends Handler {}
enum State {
    case Ready;
    public function choose(#[Hint('enum')] int $index) {}
}
function resolve(#[Hint('named')] int $count) {}

function inspectParameter($target, $arg) {
    $p = new ReflectionParameter($target, $arg);
    $attrs = $p->getAttributes('hInT');
    echo $p->name, '/', $p->getName(), ' ', $p->getPosition(), ' ';
    foreach ($attrs as $a) {
        echo $a->newInstance()->label, ' ';
    }
    echo count($p->getAttributes(Hint::class, ReflectionAttribute::IS_INSTANCEOF)), "\n";
    if ($attrs) {
        var_dump($attrs[0] !== $p->getAttributes()[0]);
    }
}
foreach ([0, 1] as $i) {
    inspectParameter([ChildHandler::class, 'HANDLE'], $i ? 'token' : 0);
    inspectParameter([new ChildHandler(1), '__construct'], 'id');
    inspectParameter([State::Ready, 'choose'], 0);
    inspectParameter('reSolve', 'count');
}
$closure = function (#[Hint('closure')] $item) {};
inspectParameter($closure, 0);
inspectParameter([$closure, '__invoke'], 'item');
foreach ([-1, 1, 'Token'] as $invalid) {
    try {
        inspectParameter([ChildHandler::class, 'handle'], $invalid);
    } catch (Throwable $e) {
        echo $e->getMessage(), "\n";
    }
}

interface Marker {}
class BaseHint implements Marker {}
#[Attribute] class SpecialHint extends BaseHint {}
function marked(#[SpecialHint, LateHint] $argument) {}
spl_autoload_register(function ($name) {
    echo 'loading ', $name, "\n";
    if ($name === 'LateHint') {
        #[Attribute] class LateHint extends BaseHint {}
    }
});
$param = new ReflectionParameter('marked', 0);
foreach ([Marker::class, BaseHint::class, Marker::class, BaseHint::class] as $filter) {
    $items = $param->getAttributes($filter, ReflectionAttribute::IS_INSTANCEOF);
    foreach ($items as $item) {
        echo $item->getName(), '|';
    }
    echo "\n";
}
--EXPECT--
token/token 0 first second 2
bool(true)
id/id 0 0
index/index 0 enum 1
bool(true)
count/count 0 named 1
bool(true)
token/token 0 first second 2
bool(true)
id/id 0 0
index/index 0 enum 1
bool(true)
count/count 0 named 1
bool(true)
item/item 0 closure 1
bool(true)
item/item 0 closure 1
bool(true)
ReflectionParameter::__construct(): Argument #2 ($param) must be greater than or equal to 0
The parameter specified by its offset could not be found
The parameter specified by its name could not be found
loading LateHint
SpecialHint|LateHint|
SpecialHint|LateHint|
SpecialHint|LateHint|
SpecialHint|LateHint|
