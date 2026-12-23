--TEST--
Shutdown functions are called by no code and freed last
--FILE--
<?php
// PHP calls a shutdown function from no code at all, and frees it, with its
// arguments, only after the destructors of the globals.
class D
{
    public function __construct(private string $name) {}
    public function show() { debug_print_backtrace(); }
    public function __destruct()
    {
        echo "free $this->name\n";
        debug_print_backtrace();
    }
}
function trace()
{
    try {
        throw new Exception('caught');
    } catch (Exception $exception) {
        echo $exception->getTraceAsString(), "\n";
    }
}
function named(...$arguments)
{
    trace();
    debug_print_backtrace();
    $local = new D('local');
}
register_shutdown_function('named', 1, [2], new D('argument'));
register_shutdown_function([new D('callee'), 'show']);
register_shutdown_function('trace');
register_shutdown_function('array_map', fn ($x) => trace(), [1]);
register_shutdown_function(function () {
    register_shutdown_function(function () {
        echo "registered last\n";
        (function () { throw new Exception('uncaught'); })();
    });
});
$global = new D('global');
echo "end\n";
--EXPECTF--
end
#0 %s(24): trace()
#1 [internal function]: named(1, Array, Object(D))
#2 {main}
#0 [internal function]: named(1, Array, Object(D))
free local
#0 [internal function]: D->__destruct()
#0 [internal function]: D->show()
#0 [internal function]: trace()
#1 {main}
#0 %s(31): trace()
#1 [internal function]: {closure:%s:31}(1)
#2 [internal function]: array_map(Object(Closure), Array)
#3 {main}
registered last

Fatal error: Uncaught Exception: uncaught in %s:35
Stack trace:
#0 %s(35): {closure:{closure:{closure:%s:32}:33}:35}()
#1 [internal function]: {closure:{closure:%s:32}:33}()
#2 {main}
  thrown in %s on line 35
free global
#0 [internal function]: D->__destruct()
free argument
#0 [internal function]: D->__destruct()
free callee
#0 [internal function]: D->__destruct()
