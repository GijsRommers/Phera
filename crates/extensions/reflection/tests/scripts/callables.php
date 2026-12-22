<?php
interface QueryRoot {}
interface QueryChild extends QueryRoot {}
class QueryBase implements QueryChild {
    public static function identify($arg) { return [static::class, $arg]; }
    private function hidden() { return 'hidden'; }
    public function callback() { return Closure::fromCallable([$this, 'hidden']); }
    public function value(&$number) { ++$number; }
}
class QueryDerived extends QueryBase {
    public function hidden() { return 'visible'; }
}
class_alias(QueryDerived::class, 'QueryAlias');
$o = new QueryDerived;
foreach (['QueryDerived', '\\queryalias', 'QUERYALIAS'] as $name) {
    $target = [$name, 'iDentify'];
    var_dump(class_exists($name), is_a($o, $name), is_subclass_of($o, $name),
        method_exists($name, 'IDENTIFY'), is_callable($target),
        is_callable($target, false, $written), $written);
    var_dump(Closure::fromCallable($target)(2), call_user_func($target, 3),
        call_user_func_array($target, ['arg' => 4]));
    $c = new ReflectionClass($name);
    foreach ($c->getMethods() as $m) {
        if ($m->name === 'identify') {
            var_dump($m->class, $m->invoke(null, 5), $m->invokeArgs(null, [6]));
        }
    }
    $m = $c->getMethod('IDENTIFY');
    $p = new ReflectionParameter($target, 'arg');
    var_dump($m->getParameters()[0] !== $m->getParameters()[0],
        $p->getName(), $p->getDeclaringClass()->getName(),
        $m->invoke(null, 7), $c->newInstanceWithoutConstructor()::class);
}
var_dump(class_parents($o), class_implements($o), $o->callback()(),
    Closure::fromCallable([$o, 'hidden'])());
$n = 0;
call_user_func_array([$o, 'value'], [&$n]);
var_dump($n);
$f = function () { static $count = 0; return [$this::class, ++$count]; };
$a = Closure::bind($f, $o);
$b = Closure::bind($f, $o);
var_dump($a(), $a(), $b());
spl_autoload_register(function ($class) {
    echo 'load ', $class, "\n";
    if ($class === 'ColdClass') {
        class ColdClass { public static function hit() { return 12; } }
    }
});
var_dump(is_callable(['MissingQueryClass', 'run']), is_callable(['ColdClass', 'hit']),
    Closure::fromCallable(['ColdClass', 'HIT'])());
class VisibleRecord {
    public function __construct(public int $x, public string $y) {}
}
$record = new VisibleRecord(1, 'a');
$public = get_object_vars($record);
$public['x']++;
var_dump($public, get_object_vars($record), key($public));
unset($record->y);
var_dump(get_object_vars($record));
class PartialRecord {
    public $y = 3;
    private $x = 2;
    public function inside() { return get_object_vars($this); }
}
$r = new PartialRecord;
var_dump(get_object_vars($r), $r->inside());
