--TEST--
__call and __callStatic receive the method name as written, through every way of calling
--FILE--
<?php
class F {
    public static function __callStatic($name, $args) { return "static:$name(" . implode(',', $args) . ')'; }
    public function __call($name, $args) {
        if ($name === 'fail') { throw new LogicException('fail in __call'); }
        return "inst:$name(" . json_encode($args) . ')';
    }
}
class G extends F {
    public function viaParent() { return parent::missing(1, 2); }
    public static function viaStatic() { return static::other(3); }
}
echo F::foo(1, 2), "\n", F::x(), "\n", F::{''}(), "\n";
$f = new F;
echo $f->bar(1, b: 2), "\n", $f->y(), "\n";
echo (new G)->viaParent(), "\n", G::viaStatic(), "\n";
echo call_user_func([$f, 'cuf'], 5), "\n", call_user_func('F::cufs', 6), "\n", call_user_func([F::class, 'z']), "\n";
$c = $f->firstClass(...); echo $c(7), "\n";
$s = F::firstStatic(...); echo $s(8), "\n";
$m = 'dyn'; echo $f->$m(9), ' ', F::$m(10), "\n";
try { $f->fail(); } catch (LogicException $e) {
    foreach ($e->getTrace() as $frame) { echo ($frame['class'] ?? ''), ($frame['type'] ?? ''), $frame['function'], "\n"; }
}
$r = new ReflectionFunction(Closure::fromCallable([$f, 'refl'])); echo $r->getName(), "\n";
var_dump(is_callable([$f, 'anything']), is_callable('F::anything'));
echo str_repeat('=', 3), F::{"long_" . str_repeat('n', 200)}(), "\n";
--EXPECT--
static:foo(1,2)
static:x()
static:()
inst:bar({"0":1,"b":2})
inst:y([])
inst:missing([1,2])
static:other(3)
inst:cuf([5])
static:cufs(6)
static:z()
inst:firstClass([7])
static:firstStatic(8)
inst:dyn([9]) static:dyn(10)
F->__call
refl
bool(true)
bool(true)
===static:long_nnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnn()
