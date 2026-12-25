--TEST--
Reflection objects made inside the callbacks of array built-ins
--FILE--
<?php
// Reflection objects made inside the callbacks of array built-ins.
class Plain { public function __construct(public int $n = 7) {} }
class Loud { public function __construct(public string $s = 'x') { echo "+$s "; } public function __destruct() { echo "-{$this->s} "; } }
class Thrower { public function __construct() { throw new LogicException('no'); } }
#[Attribute] class Tag { public function __construct(public string $name) {} public function __destruct() { echo "~{$this->name} "; } }
#[Tag('one')] class A {}
#[Tag('two')] class B {}

$classes = ['Plain', 'Loud', 'Plain', 'Loud'];
foreach ([1, 2, 3] as $round) {
    $made = array_map(fn($c) => (new ReflectionClass($c))->newInstance(), $classes);
    echo implode(',', array_map(fn($o) => get_class($o), $made)), "\n";
    array_walk($made, function (&$o, $k) { if ($k % 2) { $o = null; } });
    echo "\n";
    echo count(array_filter($classes, fn($c) => (new ReflectionClass($c))->newInstanceArgs([$c === 'Loud' ? 'q' : 3]) instanceof Loud || false)) , "\n";
}
echo implode(',', array_map(fn($c) => (new ReflectionClass($c))->getAttributes()[0]->newInstance()->name, ['A', 'B', 'A'])), "\n";
usort($classes, fn($a, $b) => strcmp((new ReflectionClass($a))->getName(), (new ReflectionClass($b))->getShortName()));
echo implode(',', $classes), "\n";
echo array_reduce($classes, fn($s, $c) => $s . count((new ReflectionClass($c))->getConstructor()->getParameters()), ''), "\n";
try {
    array_map(function ($c) { return (new ReflectionClass($c))->newInstance(); }, ['Loud', 'Thrower', 'Loud']);
} catch (LogicException $e) {
    echo $e->getMessage(), "\n", preg_replace('~/\S*\.php~', 'FILE', $e->getTraceAsString()), "\n";
}
try {
    array_map(fn($c) => new ReflectionClass($c), ['Plain', 'Missing']);
} catch (ReflectionException $e) {
    echo $e->getMessage(), "\n", preg_replace('~/\S*\.php~', 'FILE', $e->getTraceAsString()), "\n";
}
function gen() { foreach (['Loud', 'Plain'] as $c) { yield (new ReflectionClass($c))->newInstance(); } }
foreach (gen() as $o) { echo get_class($o), ' '; }
unset($o);
echo "\nend\n";
--EXPECT--
+x +x Plain,Loud,Plain,Loud
-x -x 
+q -q +q -q 2
+x +x Plain,Loud,Plain,Loud
-x -x 
+q -q +q -q 2
+x +x Plain,Loud,Plain,Loud
-x -x 
+q -q +q -q 2
~one ~two ~one one,two,one
Loud,Loud,Plain,Plain
1111
+x -x no
#0 [internal function]: Thrower->__construct()
#1 FILE(23): ReflectionClass->newInstance()
#2 [internal function]: {closure:FILE:23}('Thrower')
#3 FILE(23): array_map(Object(Closure), Array)
#4 {main}
Class "Missing" does not exist
#0 FILE(28): ReflectionClass->__construct('Missing')
#1 [internal function]: {closure:FILE:28}('Missing')
#2 FILE(28): array_map(Object(Closure), Array)
#3 {main}
+x Loud -x Plain 
end
