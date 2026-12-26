<?php
// Objects of attributes: how their constructors get the arguments, and what
// PHP code sees while those run and when they fail.

function trace(array $frames): string
{
    return implode(' < ', array_map(static fn ($frame) => ($frame['class'] ?? '') . ($frame['type'] ?? '')
        . $frame['function'] . '(' . json_encode($frame['args'] ?? []) . ')@'
        . (isset($frame['file']) ? basename($frame['file']) . ':' . $frame['line'] : '-'), $frames));
}
function show(string $what, callable $make): void
{
    try {
        $value = $make();
        echo $what, ': ', is_object($value) ? get_class($value) . ' ' . json_encode(get_object_vars($value)) : var_export($value, true), "\n";
    } catch (Throwable $error) {
        for ($at = $error; $at; $at = $at->getPrevious()) {
            echo $what, ' threw ', get_class($at), ': ', $at->getMessage(), ' @', basename($at->getFile()), ':', $at->getLine(), "\n  ", trace($at->getTrace()), "\n";
        }
    }
}
/** @return list<ReflectionAttribute> */
function of(string $method): array { return (new ReflectionMethod('Subject', $method))->getAttributes(); }
function make(string $method, int $times = 2): void
{
    foreach (of($method) as $number => $attribute) {
        for ($i = 0; $i < $times; $i++) {
            show("$method#$number", $attribute->newInstance(...));
            show("$method#$number", fn () => $attribute->newInstance());
        }
    }
}
set_error_handler(static function (int $code, string $message, string $file, int $line): bool {
    echo "  [$code] $message @", basename($file), ":$line ", trace(array_slice(debug_backtrace(), 1)), "\n";
    return true;
});
spl_autoload_register(static function (string $class): void {
    echo "  autoload $class\n";
    if ($class === 'Late') {
        eval('#[Attribute(Attribute::TARGET_ALL)] class Late { public $seen; function __construct($a, $b = Later::ONE) { $this->seen = [$a, $b]; } }');
    } elseif ($class === 'Later') {
        eval('class Later { const ONE = 1; }');
    }
});

// The flags most classes have can be read without running code; these cannot.
const ALL = Attribute::TARGET_ALL | Attribute::IS_REPEATABLE;

#[Attribute(Attribute::TARGET_ALL | Attribute::IS_REPEATABLE)]
class Route
{
    public string $seen = '';
    public ?array $made = null;
    private array $hidden = ['x'];
    public function __construct(
        public string|array $path = '/',
        private ?string $name = null,
        public array $requirements = [],
        public array $options = ['a' => 1],
        protected array $defaults = [],
        array|string $methods = [],
        public ?int $priority = null,
        public string $format = self::class . '!',
    ) {
        $this->seen = func_num_args() . ' ' . json_encode(func_get_args()) . ' ' . json_encode($methods);
        $this->made = [$this->name, $this->defaults, static::class, count(debug_backtrace())];
    }
}
#[Attribute(ALL)]
class Inherited extends Route { public int $extra = 5; }
#[Attribute(Attribute::TARGET_ALL | Attribute::IS_REPEATABLE)]
class Surplus { public $all; public function __construct($one = 'one') { $this->all = func_get_args(); } }
#[Attribute(Attribute::TARGET_ALL | Attribute::IS_REPEATABLE)]
class Variadic { public $all; public function __construct($one, ...$rest) { $this->all = [$one, $rest]; } }
#[Attribute(Attribute::TARGET_ALL | Attribute::IS_REPEATABLE)]
class Refers { public $all; public function __construct(&$one, $two = 2) { $one = [$one, 1]; $this->all = $one; } }
#[Attribute(Attribute::TARGET_ALL | Attribute::IS_REPEATABLE)]
class Floats { public $all; public function __construct(float $one, ?float $two = null, int|bool $three = 3) { $this->all = var_export([$one, $two, $three], true); } }
#[Attribute(Attribute::TARGET_ALL | Attribute::IS_REPEATABLE)]
class Stored { public function __construct(public string $path = '', public array $methods = []) {} }
#[Attribute(Attribute::TARGET_ALL | Attribute::IS_REPEATABLE)]
class NoConstructor { public $x = 1; }
#[Attribute(Attribute::TARGET_ALL | Attribute::IS_REPEATABLE)]
class Hidden { private function __construct() {} }
#[Attribute(Attribute::TARGET_ALL | Attribute::IS_REPEATABLE)]
class Guarded { protected function __construct(public $a = 1) { echo 'never'; } }
#[Attribute(ALL)]
class Returns { public $v = 1; public function __construct($a) { $this->v = $a; return; } }
#[Attribute(Attribute::TARGET_ALL | Attribute::IS_REPEATABLE)]
class Yields { public $v = 1; public function __construct($a) { $this->v = 2; yield $a; } }
#[Attribute(Attribute::TARGET_ALL | Attribute::IS_REPEATABLE)]
class Fails
{
    public function __construct(public $how, public $deep = 0)
    {
        if ($deep > 0) { new static($how, $deep - 1); }
        if ($how === 'throw') { throw new LogicException('from the constructor'); }
        if ($how === 'warn') { trigger_error('from the constructor', E_USER_WARNING); echo $undefined; }
        if ($how === 'type') { strlen([]); }
        if ($how === 'finally') { try { throw new LogicException('one'); } finally { throw new DomainException('two'); } }
        echo '  ', trace(debug_backtrace()), "\n";
    }
    public function __destruct() { echo "  destructed $this->how\n"; }
}
#[Attribute(Attribute::TARGET_ALL | Attribute::IS_REPEATABLE)]
class Defaults { public $v; public function __construct($a, $b = PHP_INT_SIZE * 2, $c = MISSING, $d = new Stored('d')) { $this->v = [$a, $b, $c, $d]; } }
#[Attribute(Attribute::TARGET_ALL | Attribute::IS_REPEATABLE)]
class Nested { public $v; public function __construct($a) { $this->v = array_map(fn ($it) => $it->newInstance(), of($a)); } }
#[Attribute(Attribute::TARGET_ALL | Attribute::IS_REPEATABLE)]
class Untemplated { public $own = Later::ONE . 'x'; public function __construct($a) { $this->own .= $a; } }
#[Attribute(Attribute::TARGET_ALL | Attribute::IS_REPEATABLE)]
readonly class Fixed { public int $twice; public function __construct(public int $once) { $this->twice = $once * 2; } }
#[Attribute(Attribute::TARGET_ALL | Attribute::IS_REPEATABLE)]
class Hooked { public string $name { set => strtoupper($value); } public function __construct(string $name) { $this->name = $name; } }
#[Attribute(Attribute::TARGET_ALL | Attribute::IS_REPEATABLE)]
class Keeps { public static array $all = []; public function __construct($a) { self::$all[] = $this; if ($a) { throw new LogicException('kept'); } } public function __destruct() { echo "  kept destructed\n"; } }
#[Attribute(ALL)]
class Drops { public function __construct($a) { $temporary = new Droppable($a); $temporary = null; $last = new Droppable("$a last"); } }
class Droppable { public function __construct(public $a) {} public function __destruct() { echo "  dropped $this->a ", trace(debug_backtrace()), "\n"; } }
#[Attribute(Attribute::TARGET_ALL | Attribute::IS_REPEATABLE)]
class Traced { public $line; public function __construct($a) { $this->line = basename((new Exception)->getTrace()[0]['file']) . ':' . (new Exception)->getTrace()[0]['line']; } }
abstract class Unfinished { public function __construct($a) {} }
#[Attribute(Attribute::TARGET_ALL | Attribute::IS_REPEATABLE)]
class Problem extends Exception { public $given; public function __construct($a) { $this->given = $a; } }
#[Attribute]
class Once { public $v; public function __construct($a) { $this->v = $a . 1; } }
#[Attribute(Attribute::TARGET_CLASS)]
class ForClasses { public $v; public function __construct($a) { $this->v = $a . 1; } }
#[Attribute(ALL)]
class SlowlyFails extends Fails {}
class Unmarked { public $v; public function __construct($a) { $this->v = $a . 1; } }

class Subject
{
    const NAME = 'constant';
    #[Route]
    #[Route('/a')]
    #[Route('/a', methods: ['GET'])]
    #[Route(methods: 'POST', path: '/b')]
    #[Route('/c', 'name', [], [], [], [], 1, 'last')]
    #[Route(format: 'only')]
    #[Route(name: self::NAME, priority: 5)]
    #[Inherited('/a', defaults: ['x' => [1, 2.5, null]])]
    function routes() {}
    #[Route('/a', path: '/b')]
    #[Route(unknown: 1)]
    #[Route(5, 6)]
    #[Route(null)]
    #[Route('/a', requirements: 'none')]
    #[Route('/a', priority: '7')]
    function wrong() {}
    #[Surplus(1, 2, 3)]
    #[Surplus]
    #[Variadic(1, 2, x: 3)]
    #[Variadic(1)]
    #[Variadic]
    #[Refers(1)]
    #[Floats(1)]
    #[Floats(1.5, 2, true)]
    #[Floats('1', three: 0.0)]
    #[Stored('/a')]
    #[Stored('/a', ['x'])]
    #[Stored(methods: ['x'])]
    #[NoConstructor]
    #[NoConstructor(1, 2)]
    #[Returns('r')]
    #[Yields('y')]
    #[Fixed(4)]
    #[Hooked('low')]
    #[Untemplated('u')]
    #[Traced(1)]
    function kinds() {}
    #[Hidden]
    #[Guarded(1)]
    #[Fails]
    #[Fails('nothing')]
    #[Fails('throw')]
    #[Fails('throw', 1)]
    #[Fails('warn')]
    #[Fails('type', deep: 1)]
    #[Fails('finally')]
    #[SlowlyFails('throw')]
    #[SlowlyFails('type', deep: 1)]
    #[Defaults(1)]
    #[Defaults(1, c: 3)]
    #[Defaults(b: 2)]
    #[Unfinished(1)]
    #[Problem(1)]
    #[Unmarked(1)]
    #[Missing(1)]
    #[ForClasses(1)]
    #[Verb(1)]
    #[Shared(1)]
    #[Suit(1)]
    function failing() {}
    #[Once(1)]
    #[Once(2)]
    function repeated() {}
    #[Once(1)]
    function once() {}
    #[Nested('routes')]
    #[Nested('repeated')]
    #[Nested('once')]
    function nested() {}
    #[Keeps(0)]
    #[Keeps(1)]
    function kept() {}
    #[Drops('d')]
    function drops() {}
    #[Late('late')]
    function late() {}
    #[Waits('w')]
    function waits() {}
    #[Leaves('l')]
    function leaves() {}
}
interface Verb {}
trait Shared {}
enum Suit { case Hearts; }
#[Attribute(Attribute::TARGET_ALL | Attribute::IS_REPEATABLE)]
class Waits { public $got; public function __construct($a) { $this->got = [$a, Fiber::suspend('waiting')]; } }
#[Attribute(Attribute::TARGET_ALL | Attribute::IS_REPEATABLE)]
class Leaves { public function __construct($a) { echo "leaving\n"; exit; } public function __destruct() { echo "never destructed\n"; } }

foreach (['routes', 'wrong', 'kinds', 'failing', 'repeated', 'once', 'nested', 'kept', 'drops', 'late'] as $method) {
    echo "== $method\n";
    make($method);
}
echo "== calls\n";
$route = of('routes')[2];
show('too many', fn () => $route->newInstance(1));
show('named', fn () => $route->newInstance(x: 1));
show('array_map', fn () => array_map(fn ($it) => $it->newInstance()->seen, of('routes')));
show('call_user_func', fn () => call_user_func([$route, 'newInstance']));
show('first class', fn () => ($route->newInstance(...))());
show('distinct', fn () => $route->newInstance() === $route->newInstance());
show('unused', function () use ($route) { $route->newInstance(); return 'unused'; });
show('chained', fn () => $route->newInstance()->requirements);
show('argument', fn () => json_encode([$route->newInstance()->path, of('kinds')[14]->newInstance()]));
$generator = (function () use ($route) { yield $route->newInstance(); yield of('failing')[4]->newInstance(); })();
show('generator', fn () => $generator->current());
show('generator', fn () => $generator->next());
echo "== fiber\n";
$fiber = new Fiber(fn () => of('waits')[0]->newInstance());
echo $fiber->start(), "\n";
$fiber->resume('resumed');
show('fiber', $fiber->getReturn(...));
$fiber = new Fiber(fn () => of('waits')[0]->newInstance());
$fiber->start();
show('thrown into', fn () => $fiber->throw(new DomainException('into the constructor')));
$fiber = new Fiber(fn () => of('waits')[0]->newInstance());
$fiber->start();
unset($fiber);
echo "== recursion\n";
#[Attribute(Attribute::TARGET_ALL | Attribute::IS_REPEATABLE)]
class Deep { public static int $depth = 0; public function __construct($a) { if (++self::$depth < 100) { (new ReflectionMethod('Deep', 'again'))->getAttributes()[0]->newInstance(); } } #[Deep(1)] function again() {} }
(new ReflectionMethod('Deep', 'again'))->getAttributes()[0]->newInstance();
echo Deep::$depth, "\n";
Keeps::$all = [];
echo "== exit\n";
of('leaves')[0]->newInstance();
echo "not reached\n";
