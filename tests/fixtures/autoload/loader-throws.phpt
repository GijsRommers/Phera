--TEST--
A loader that throws, before or after it has declared the class
--FILE--
<?php
function report(Throwable $e): void
{
    do {
        echo get_class($e), ' "', $e->getMessage(), '" ', $e->getLine(), ': ';
        foreach ($e->getTrace() as $frame) echo preg_replace('/:.*?(\d+)}/', ':$1}', $frame['function']), json_encode($frame['args'] ?? null), '@', $frame['line'] ?? '-', ' ';
        echo "\n";
    } while ($e = $e->getPrevious());
}
$mode = '';
spl_autoload_register(function ($name) use (&$mode) {
    echo "load $name\n";
    $guard = new Released($name);
    if (str_ends_with($mode, 'after')) eval("class $name { const C = 1; }");
    if ($mode !== 'quiet') throw new LogicException("no $name");
});
spl_autoload_register(function ($name) { echo "second loader $name\n"; });
class Released { function __construct(public $name) {} function __destruct() { echo "released $this->name\n"; } }
function attempt(callable $do): void
{
    try { echo 'value ', json_encode($do()), "\n"; } catch (Throwable $e) { report($e); } finally { echo "finally\n"; }
}
foreach (['before', 'after'] as $when) {
    $mode = $when;
    $n = $when === 'before' ? 1 : 2;
    echo "== $when\n";
    $name = "New$n"; attempt(fn () => new $name);
    $name = "Constant$n"; attempt(fn () => constant("$name::C"));
    attempt(function () use ($name) { return $name::C; });
    $name = "Exists$n"; attempt(fn () => class_exists($name));
    $name = "Call$n"; attempt(fn () => call_user_func("$name::f"));
    $name = "Callable$n"; attempt(fn () => is_callable([$name, 'f']));
}
echo "== declarations\n";
$mode = 'before';
attempt(function () { class Child extends NoParent {} });
attempt(function () { class Child extends NoParent {} });
attempt(function () { class Typed implements NoInterface {} });
attempt(function () { class Uses { use NoTrait; } });
$mode = 'quiet';
attempt(function () { class Child extends NoParent {} });
attempt(function () { class Typed implements NoInterface {} });
attempt(function () { class Uses { use NoTrait; } });
echo "== again\n";
$mode = 'before'; attempt(fn () => new Later);
$mode = 'quiet'; attempt(fn () => new Later);
$mode = 'after'; attempt(fn () => new Later);
attempt(fn () => new Later);
echo "== finally in the loader\n";
spl_autoload_register(function ($name) {
    try { throw new Exception("lost $name"); } finally { if ($name === 'Swallowed') { eval('class Swallowed {}'); return; } }
}, prepend: true);
$mode = 'quiet';
attempt(fn () => new Swallowed);
attempt(fn () => new Kept);
echo "== nested\n";
foreach (spl_autoload_functions() as $loader) spl_autoload_unregister($loader);
spl_autoload_register(function ($name) {
    if ($name === 'Deep3') throw new Exception('deep');
    $next = 'Deep' . ((int) substr($name, 4) + 1);
    try { new $next; } catch (Exception $e) { throw new RuntimeException("in $name", 0, $e); }
});
attempt(fn () => new Deep1);
--EXPECT--
== before
value load New1
released New1
LogicException "no New1" 15: {closure:11}["New1"]@27 {closure:27}[]@21 attempt[{}]@27 
finally
value load Constant1
released Constant1
LogicException "no Constant1" 15: {closure:11}["Constant1"]@- constant["Constant1::C"]@28 {closure:28}[]@21 attempt[{}]@28 
finally
value load Constant1
released Constant1
LogicException "no Constant1" 15: {closure:11}["Constant1"]@29 {closure:29}[]@21 attempt[{}]@29 
finally
value load Exists1
released Exists1
LogicException "no Exists1" 15: {closure:11}["Exists1"]@- class_exists["Exists1"]@30 {closure:30}[]@21 attempt[{}]@30 
finally
value load Call1
released Call1
TypeError "call_user_func(): Argument #1 ($callback) must be a valid callback, class "Call1" not found" 31: {closure:31}[]@21 attempt[{}]@31 
LogicException "no Call1" 15: {closure:11}["Call1"]@31 {closure:31}[]@21 attempt[{}]@31 
finally
value load Callable1
released Callable1
LogicException "no Callable1" 15: {closure:11}["Callable1"]@- is_callable[["Callable1","f"]]@32 {closure:32}[]@21 attempt[{}]@32 
finally
== after
value load New2
released New2
LogicException "no New2" 15: {closure:11}["New2"]@27 {closure:27}[]@21 attempt[{}]@27 
finally
value load Constant2
released Constant2
LogicException "no Constant2" 15: {closure:11}["Constant2"]@- constant["Constant2::C"]@28 {closure:28}[]@21 attempt[{}]@28 
finally
value 1
finally
value load Exists2
released Exists2
LogicException "no Exists2" 15: {closure:11}["Exists2"]@- class_exists["Exists2"]@30 {closure:30}[]@21 attempt[{}]@30 
finally
value load Call2
released Call2
TypeError "call_user_func(): Argument #1 ($callback) must be a valid callback, class "Call2" not found" 31: {closure:31}[]@21 attempt[{}]@31 
LogicException "no Call2" 15: {closure:11}["Call2"]@31 {closure:31}[]@21 attempt[{}]@31 
finally
value load Callable2
released Callable2
LogicException "no Callable2" 15: {closure:11}["Callable2"]@- is_callable[["Callable2","f"]]@32 {closure:32}[]@21 attempt[{}]@32 
finally
== declarations
value load NoParent
released NoParent
LogicException "no NoParent" 15: {closure:11}["NoParent"]@36 {closure:36}[]@21 attempt[{}]@36 
finally
value load NoParent
released NoParent
LogicException "no NoParent" 15: {closure:11}["NoParent"]@37 {closure:37}[]@21 attempt[{}]@37 
finally
value load NoInterface
released NoInterface
LogicException "no NoInterface" 15: {closure:11}["NoInterface"]@38 {closure:38}[]@21 attempt[{}]@38 
finally
value load NoTrait
released NoTrait
LogicException "no NoTrait" 15: {closure:11}["NoTrait"]@39 {closure:39}[]@21 attempt[{}]@39 
finally
value load NoParent
released NoParent
second loader NoParent
Error "Class "NoParent" not found" 41: {closure:41}[]@21 attempt[{}]@41 
finally
value load NoInterface
released NoInterface
second loader NoInterface
Error "Interface "NoInterface" not found" 42: {closure:42}[]@21 attempt[{}]@42 
finally
value load NoTrait
released NoTrait
second loader NoTrait
Error "Trait "NoTrait" not found" 43: {closure:43}[]@21 attempt[{}]@43 
finally
== again
value load Later
released Later
LogicException "no Later" 15: {closure:11}["Later"]@45 {closure:45}[]@21 attempt[{}]@45 
finally
value load Later
released Later
second loader Later
Error "Class "Later" not found" 46: {closure:46}[]@21 attempt[{}]@46 
finally
value load Later
released Later
LogicException "no Later" 15: {closure:11}["Later"]@47 {closure:47}[]@21 attempt[{}]@47 
finally
value {}
finally
== finally in the loader
value {}
finally
value Exception "lost Kept" 51: {closure:50}["Kept"]@55 {closure:55}[]@21 attempt[{}]@55 
finally
== nested
value RuntimeException "in Deep1" 61: {closure:58}["Deep1"]@63 {closure:63}[]@21 attempt[{}]@63 
RuntimeException "in Deep2" 61: {closure:58}["Deep2"]@61 {closure:58}["Deep1"]@63 {closure:63}[]@21 attempt[{}]@63 
Exception "deep" 59: {closure:58}["Deep3"]@61 {closure:58}["Deep2"]@61 {closure:58}["Deep1"]@63 {closure:63}[]@21 attempt[{}]@63 
finally
