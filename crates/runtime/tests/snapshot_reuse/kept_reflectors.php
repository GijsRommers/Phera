<?php
// n <= 9
#[Attribute(Attribute::TARGET_ALL)] class Mark { function __construct(public $v = 0) {} }
#[Mark(1)] class Post { const A = 1; #[Mark(2)] protected ?int $id = 1; public string $title = 't'; #[Mark(3)] function get(int $a = self::A, string ...$rest): ?string { return "$a{$this->title}"; } static function make() { return new static; } }
class Page extends Post { public $extra; protected ?int $id = 2; }
enum Suit: string { case Hearts = 'h'; case Spades = 's'; }
function plain($x = [1], &$y = null) { static $calls = 0; return ++$calls; }
class Reader { public $byName = []; function __construct(public ReflectionClass $class) { foreach ($class->getProperties() as $p) $this->byName[$p->name] = $p; } }
$post = new Post; $page = new Page; $closure = function () use ($post) { static $n = 0; return $post->title . ++$n; };
$reader = new Reader(new ReflectionClass('Page')); $id = new ReflectionProperty('Post', 'id');
$method = new ReflectionMethod('Post', 'get'); $parameter = $method->getParameters()[0]; $type = $method->getReturnType();
$function = new ReflectionFunction('plain'); $of = new ReflectionFunction($closure); $object = new ReflectionObject($page);
$attribute = (new ReflectionClass('Post'))->getAttributes()[0]; $constant = new ReflectionClassConstant('Post', 'A');
$enum = new ReflectionEnum('Suit'); $case = $enum->getCase('Spades'); $extension = new ReflectionExtension('standard');
$bound = new ReflectionMethod($page, 'get'); $call = (new ReflectionMethod('Post', 'get'))->getClosure($post);
$map = new WeakMap; $map[$id] = 'id'; $map[$reader->class] = 'class'; $weak = WeakReference::create($method);
Phera\snapshot();
$n = $_GET['n'];
switch ($n) {
    case 1: $id->setValue($post, 5); $reader->byName['title']->setValue($page, 'changed'); break;
    case 2: $id->__construct('Page', 'id'); $id->setValue($page, 6); break;                    // the same object describes another one
    case 3: $reader->class->__construct('ArrayObject'); $method->__construct('Page', 'make'); break;
    case 4: $function->invoke(); $of->invoke(); echo $of->getClosureThis() === null ? 'free ' : 'bound ', $of->isStatic() ? 's' : '-', "\n"; break;
    case 5: unset($reader->byName['id']); $kept = $reader->byName; $reader = new Reader(new ReflectionClass('Post')); break;
    case 6: $parameter->__construct('plain', 'x'); $function->__construct('strlen'); $type = null; break;
    case 7: try { clone $method; } catch (Throwable $e) { echo $e->getMessage(), "\n"; } break;
    case 8: $function->__construct($closure); $enum->__construct('Suit'); $attribute->newInstance()->v = 9; $weak->get()->invoke($post, 4); break;
    case 9: $post = null; $method = null; $page = null; $r = &$reader->class; $r = new ReflectionClass('Suit'); break;
}
echo $id->class, $id->getValue($id->class === 'Page' ? $page : new Post), ' ', ($id->getAttributes()[0] ?? null)?->newInstance()->v ?? "-", ' ', $map[$id] ?? 'gone', "\n";
echo $reader->class->getName(), ' ', implode(',', array_map(fn($p) => $p->class . '::' . $p->getName() . '#' . spl_object_id($p), $reader->byName)), ' ', count($map), "\n";
echo $method ? $method->class . '::' . $method->name . ' ' . count($method->getParameters()) : '-', ' ', $parameter->getName(), $parameter->getPosition(), ' ', $parameter->isDefaultValueAvailable() ? json_encode($parameter->getDefaultValue()) : '', ' ', $type, "\n";
echo $function->getName(), ' ', count($function->getParameters()), ' ', $function->isClosure() ? 'closure' : 'named', ' ', $of->invoke(), ' ', $weak->get() === $method ? 'same' : 'other', ' ', $call(3), "\n";
echo $object->hasProperty('extra') ? 'extra' : '', ' ', $attribute->getName(), json_encode($attribute->getArguments()), ' ', $constant->getValue(), ' ', count($enum->getCases()), $case->getValue()->value, ' ', $extension->getName(), ' ', $bound->class, "\n";
var_dump($id, $method, $reader->class, $type instanceof ReflectionNamedType);
