--TEST--
An exception made below include, require and eval has their entries in its trace
--INI--
zend.exception_ignore_args=0
zend.exception_string_param_max_len=1000
--FILE--
<?php
class Loader {
    function load(string $file, #[SensitiveParameter] $secret = 's') { return require $file; }
    static function once(string $file) { return include_once $file; }
    function __invoke($file) { return (function () use ($file) { return require_once $file; })(); }
}
function shorten(string $text): string { return str_replace([__FILE__, __DIR__], ['main', ''], $text); }
function show(Throwable $error, string $label): void {
    $text = $error->getTraceAsString();
    echo "== $label\n", shorten($text), "\n";
    foreach ($error->getTrace() as $entry) {
        echo ' ', implode(',', array_keys($entry)), ' ';
        echo shorten(json_encode(array_values($entry), JSON_UNESCAPED_SLASHES)), "\n";
    }
    // The text is the same once the array exists.
    if ($error->getTraceAsString() !== $text) echo "another text\n";
}
function fail($argument) { return new RuntimeException('made'); }
function divide($by) { return 1 % $by; }
$dir = __DIR__ . '/trace_over_includes';
$loader = new Loader;
$kinds = [
    'called in a file' => fn() => $loader->load("$dir/call.inc", "hidden"),
    'made in a file' => fn() => $loader->load("$dir/made.inc"),
    'made in a file that a file includes' => fn() => $loader->load("$dir/nested.inc"),
    'include_once' => fn() => Loader::once("$dir/once.inc"),
    'require_once in a closure' => fn() => $loader("$dir/once2.inc"),
    'eval' => fn() => eval('return fail(1);'),
    'made in eval' => fn() => eval('return new LogicException("e");'),
    'eval in a file' => fn() => $loader->load("$dir/eval.inc"),
    'a file in eval' => fn() => eval('return include $GLOBALS["dir"] . "/call.inc";'),
    'an error of the engine' => fn() => $loader->load("$dir/divide.inc"),
    'below a built-in' => fn() => array_map(fn($file) => include $file, ["$dir/call.inc"])[0],
];
foreach ([0, 1] as $ignore) {
    ini_set('zend.exception_ignore_args', $ignore);
    foreach ($kinds as $label => $kind) {
        if ($ignore && str_contains($label, '_once')) continue;
        show($kind(), "$label, " . ($ignore ? 'no arguments' : 'arguments'));
    }
}
ini_set('zend.exception_ignore_args', 0);
show(include "$dir/call.inc", 'from the main file');
echo shorten($loader->load("$dir/nested.inc")), "\n";
$loader->load("$dir/uncaught.inc");
--EXPECTF--
== called in a file, arguments
#0 /trace_over_includes/call.inc(2): fail(Array)
#1 main(3): require('/trace_over_includes/call.inc')
#2 main(23): Loader->load('/trace_over_includes/call.inc', Object(SensitiveParameterValue))
#3 main(39): {closure:main:23}()
#4 {main}
 file,line,function,args ["/trace_over_includes/call.inc",2,"fail",[[1,2]]]
 file,line,args,function ["main",3,["/trace_over_includes/call.inc"],"require"]
 file,line,function,class,type,args ["main",23,"load","Loader","->",["/trace_over_includes/call.inc",{}]]
 file,line,function,args ["main",39,"{closure:main:23}",[]]
== made in a file, arguments
#0 main(3): require()
#1 main(24): Loader->load('/trace_over_includes/made.inc')
#2 main(39): {closure:main:24}()
#3 {main}
 file,line,function ["main",3,"require"]
 file,line,function,class,type,args ["main",24,"load","Loader","->",["/trace_over_includes/made.inc"]]
 file,line,function,args ["main",39,"{closure:main:24}",[]]
== made in a file that a file includes, arguments
#0 /trace_over_includes/nested.inc(2): include()
#1 main(3): require('/trace_over_includes/nested.inc')
#2 main(25): Loader->load('/trace_over_includes/nested.inc')
#3 main(39): {closure:main:25}()
#4 {main}
 file,line,function ["/trace_over_includes/nested.inc",2,"include"]
 file,line,args,function ["main",3,["/trace_over_includes/nested.inc"],"require"]
 file,line,function,class,type,args ["main",25,"load","Loader","->",["/trace_over_includes/nested.inc"]]
 file,line,function,args ["main",39,"{closure:main:25}",[]]
== include_once, arguments
#0 /trace_over_includes/once.inc(2): fail(Array)
#1 main(4): include_once('/trace_over_includes/once.inc')
#2 main(26): Loader::once('/trace_over_includes/once.inc')
#3 main(39): {closure:main:26}()
#4 {main}
 file,line,function,args ["/trace_over_includes/once.inc",2,"fail",[[1,2]]]
 file,line,args,function ["main",4,["/trace_over_includes/once.inc"],"include_once"]
 file,line,function,class,type,args ["main",26,"once","Loader","::",["/trace_over_includes/once.inc"]]
 file,line,function,args ["main",39,"{closure:main:26}",[]]
== require_once in a closure, arguments
#0 /trace_over_includes/once2.inc(3): Made::here(1, named: 'x')
#1 main(5): require_once('/trace_over_includes/once2.inc')
#2 main(5): Loader->{closure:Loader::__invoke():5}()
#3 main(27): Loader->__invoke('/trace_over_includes/once2.inc')
#4 main(39): {closure:main:27}()
#5 {main}
 file,line,function,class,type,args ["/trace_over_includes/once2.inc",3,"here","Made","::",{"0":1,"named":"x"}]
 file,line,args,function ["main",5,["/trace_over_includes/once2.inc"],"require_once"]
 file,line,function,class,type,args ["main",5,"{closure:Loader::__invoke():5}","Loader","->",[]]
 file,line,function,class,type,args ["main",27,"__invoke","Loader","->",["/trace_over_includes/once2.inc"]]
 file,line,function,args ["main",39,"{closure:main:27}",[]]
== eval, arguments
#0 main(28) : eval()'d code(1): fail(1)
#1 main(28): eval()
#2 main(39): {closure:main:28}()
#3 {main}
 file,line,function,args ["main(28) : eval()'d code",1,"fail",[1]]
 file,line,function ["main",28,"eval"]
 file,line,function,args ["main",39,"{closure:main:28}",[]]
== made in eval, arguments
#0 main(29): eval()
#1 main(39): {closure:main:29}()
#2 {main}
 file,line,function ["main",29,"eval"]
 file,line,function,args ["main",39,"{closure:main:29}",[]]
== eval in a file, arguments
#0 /trace_over_includes/eval.inc(2) : eval()'d code(1): fail(2)
#1 /trace_over_includes/eval.inc(2): eval()
#2 main(3): require('/trace_over_includes/eval.inc')
#3 main(30): Loader->load('/trace_over_includes/eval.inc')
#4 main(39): {closure:main:30}()
#5 {main}
 file,line,function,args ["/trace_over_includes/eval.inc(2) : eval()'d code",1,"fail",[2]]
 file,line,function ["/trace_over_includes/eval.inc",2,"eval"]
 file,line,args,function ["main",3,["/trace_over_includes/eval.inc"],"require"]
 file,line,function,class,type,args ["main",30,"load","Loader","->",["/trace_over_includes/eval.inc"]]
 file,line,function,args ["main",39,"{closure:main:30}",[]]
== a file in eval, arguments
#0 /trace_over_includes/call.inc(2): fail(Array)
#1 main(31) : eval()'d code(1): include('/trace_over_includes/call.inc')
#2 main(31): eval()
#3 main(39): {closure:main:31}()
#4 {main}
 file,line,function,args ["/trace_over_includes/call.inc",2,"fail",[[1,2]]]
 file,line,args,function ["main(31) : eval()'d code",1,["/trace_over_includes/call.inc"],"include"]
 file,line,function ["main",31,"eval"]
 file,line,function,args ["main",39,"{closure:main:31}",[]]
== an error of the engine, arguments
#0 /trace_over_includes/divide.inc(3): divide(0)
#1 main(3): require('/trace_over_includes/divide.inc')
#2 main(32): Loader->load('/trace_over_includes/divide.inc')
#3 main(39): {closure:main:32}()
#4 {main}
 file,line,function,args ["/trace_over_includes/divide.inc",3,"divide",[0]]
 file,line,args,function ["main",3,["/trace_over_includes/divide.inc"],"require"]
 file,line,function,class,type,args ["main",32,"load","Loader","->",["/trace_over_includes/divide.inc"]]
 file,line,function,args ["main",39,"{closure:main:32}",[]]
== below a built-in, arguments
#0 /trace_over_includes/call.inc(2): fail(Array)
#1 main(33): include('/trace_over_includes/call.inc')
#2 [internal function]: {closure:{closure:main:33}:33}('/trace_over_includes/call.inc')
#3 main(33): array_map(Object(Closure), Array)
#4 main(39): {closure:main:33}()
#5 {main}
 file,line,function,args ["/trace_over_includes/call.inc",2,"fail",[[1,2]]]
 file,line,args,function ["main",33,["/trace_over_includes/call.inc"],"include"]
 function,args ["{closure:{closure:main:33}:33}",["/trace_over_includes/call.inc"]]
 file,line,function,args ["main",33,"array_map",[{},["/trace_over_includes/call.inc"]]]
 file,line,function,args ["main",39,"{closure:main:33}",[]]
== called in a file, no arguments
#0 /trace_over_includes/call.inc(2): fail()
#1 main(3): require('/trace_over_includes/call.inc')
#2 main(23): Loader->load()
#3 main(39): {closure:main:23}()
#4 {main}
 file,line,function ["/trace_over_includes/call.inc",2,"fail"]
 file,line,args,function ["main",3,["/trace_over_includes/call.inc"],"require"]
 file,line,function,class,type ["main",23,"load","Loader","->"]
 file,line,function ["main",39,"{closure:main:23}"]
== made in a file, no arguments
#0 main(3): require()
#1 main(24): Loader->load()
#2 main(39): {closure:main:24}()
#3 {main}
 file,line,function ["main",3,"require"]
 file,line,function,class,type ["main",24,"load","Loader","->"]
 file,line,function ["main",39,"{closure:main:24}"]
== made in a file that a file includes, no arguments
#0 /trace_over_includes/nested.inc(2): include()
#1 main(3): require('/trace_over_includes/nested.inc')
#2 main(25): Loader->load()
#3 main(39): {closure:main:25}()
#4 {main}
 file,line,function ["/trace_over_includes/nested.inc",2,"include"]
 file,line,args,function ["main",3,["/trace_over_includes/nested.inc"],"require"]
 file,line,function,class,type ["main",25,"load","Loader","->"]
 file,line,function ["main",39,"{closure:main:25}"]
== eval, no arguments
#0 main(28) : eval()'d code(1): fail()
#1 main(28): eval()
#2 main(39): {closure:main:28}()
#3 {main}
 file,line,function ["main(28) : eval()'d code",1,"fail"]
 file,line,function ["main",28,"eval"]
 file,line,function ["main",39,"{closure:main:28}"]
== made in eval, no arguments
#0 main(29): eval()
#1 main(39): {closure:main:29}()
#2 {main}
 file,line,function ["main",29,"eval"]
 file,line,function ["main",39,"{closure:main:29}"]
== eval in a file, no arguments
#0 /trace_over_includes/eval.inc(2) : eval()'d code(1): fail()
#1 /trace_over_includes/eval.inc(2): eval()
#2 main(3): require('/trace_over_includes/eval.inc')
#3 main(30): Loader->load()
#4 main(39): {closure:main:30}()
#5 {main}
 file,line,function ["/trace_over_includes/eval.inc(2) : eval()'d code",1,"fail"]
 file,line,function ["/trace_over_includes/eval.inc",2,"eval"]
 file,line,args,function ["main",3,["/trace_over_includes/eval.inc"],"require"]
 file,line,function,class,type ["main",30,"load","Loader","->"]
 file,line,function ["main",39,"{closure:main:30}"]
== a file in eval, no arguments
#0 /trace_over_includes/call.inc(2): fail()
#1 main(31) : eval()'d code(1): include('/trace_over_includes/call.inc')
#2 main(31): eval()
#3 main(39): {closure:main:31}()
#4 {main}
 file,line,function ["/trace_over_includes/call.inc",2,"fail"]
 file,line,args,function ["main(31) : eval()'d code",1,["/trace_over_includes/call.inc"],"include"]
 file,line,function ["main",31,"eval"]
 file,line,function ["main",39,"{closure:main:31}"]
== an error of the engine, no arguments
#0 /trace_over_includes/divide.inc(3): divide()
#1 main(3): require('/trace_over_includes/divide.inc')
#2 main(32): Loader->load()
#3 main(39): {closure:main:32}()
#4 {main}
 file,line,function ["/trace_over_includes/divide.inc",3,"divide"]
 file,line,args,function ["main",3,["/trace_over_includes/divide.inc"],"require"]
 file,line,function,class,type ["main",32,"load","Loader","->"]
 file,line,function ["main",39,"{closure:main:32}"]
== below a built-in, no arguments
#0 /trace_over_includes/call.inc(2): fail()
#1 main(33): include('/trace_over_includes/call.inc')
#2 [internal function]: {closure:{closure:main:33}:33}()
#3 main(33): array_map()
#4 main(39): {closure:main:33}()
#5 {main}
 file,line,function ["/trace_over_includes/call.inc",2,"fail"]
 file,line,args,function ["main",33,["/trace_over_includes/call.inc"],"include"]
 function ["{closure:{closure:main:33}:33}"]
 file,line,function ["main",33,"array_map"]
 file,line,function ["main",39,"{closure:main:33}"]
== from the main file
#0 /trace_over_includes/call.inc(2): fail(Array)
#1 main(43): include('/trace_over_includes/call.inc')
#2 {main}
 file,line,function,args ["/trace_over_includes/call.inc",2,"fail",[[1,2]]]
 file,line,args,function ["main",43,["/trace_over_includes/call.inc"],"include"]
RuntimeException: made in /trace_over_includes/made.inc:3
Stack trace:
#0 /trace_over_includes/nested.inc(2): include()
#1 main(3): require('/trace_over_includes/nested.inc')
#2 main(44): Loader->load('/trace_over_includes/nested.inc')
#3 {main}

Fatal error: Uncaught RuntimeException: made in %s/trace_over_includes.php:18
Stack trace:
#0 %s/trace_over_includes/uncaught.inc(2): fail('end')
#1 %s/trace_over_includes/uncaught.inc(3): last()
#2 %s/trace_over_includes.php(3): require('%s/trace_over_includes/uncaught.inc')
#3 %s/trace_over_includes.php(45): Loader->load('%s/trace_over_includes/uncaught.inc')
#4 {main}
  thrown in %s/trace_over_includes.php on line 18
