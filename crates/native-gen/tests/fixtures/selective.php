<?php
declare(strict_types=1);
namespace Shadow {
    function strlen(string $s): int { return 73; }
    function check(): int { return strlen("short"); }
}
namespace {
    final class Guard {
        function __destruct() { echo "drop\n"; }
        function __get($key) { return $key; }
        function __call($method, $args) { return [$method, $args]; }
    }
    function chain(int $i) { return (($i + 1) * 2) - 1; }
    function scale(float $x): float { return ($x * 3) + 2; }
    function leaf($x) { return [array_column(debug_backtrace(DEBUG_BACKTRACE_IGNORE_ARGS), 'function'), $x]; }
    function bridge($callback, ...$args) { return $callback(...$args); }
    function fail(): void { $g = new Guard; throw new RuntimeException("caught"); }
    function test(): void {
        $a = [1,2,3]; $b = $a;
        foreach ($a as $k => $v) { $a[] = $v; unset($a[$k]); }
        foreach (['x'=>1, 'y'=>2] as $k => $v) {
            try { if ($v === 1) fail(); echo $k; }
            catch (RuntimeException $e) { echo $e->getMessage(); }
            finally { echo "f\n"; }
        }
        var_dump($a,$b,Shadow\check(),chain(4),chain(PHP_INT_MAX),scale(-1.25));
        foreach (["éあ", "\xffabc"] as $s) {
            var_dump(mb_strlen($s, "UTF-8"), bin2hex(mb_substr($s,0,1,"UTF-8")));
        }
        set_error_handler(function ($n, $msg) { echo "warning ", chain(2), "\n"; return true; });
        var_dump(preg_match('/(a+)/','zaa',$matches),$matches);
        var_dump(preg_match('/[/','zaa',$matches),$matches);
        restore_error_handler();
        $g = new Guard;
        $greeting = 'hello';
        var_dump($greeting === 'hello');
        var_dump($g->foo,$g->bar(1),bridge('leaf', 5));
    }
    test();
}
namespace LocalCalls {
    function probe(string $s, int $i) {
        $part = mb_substr($s, $i, 1);
        $matches = [];
        $alias =& $matches;
        for ($j = 0; $j < 2; ++$j) {
            var_dump(preg_match('/(.)/u', $part, $matches), $alias);
        }
        set_error_handler(function ($n, $msg) use (&$alias) {
            $alias = ['handler'];
            echo 'warning ', debug_backtrace(DEBUG_BACKTRACE_IGNORE_ARGS)[1]['function'], "\n";
            return true;
        });
        var_dump(preg_match('/[/', $part, $matches), $alias);
        restore_error_handler();
        try { var_dump(mb_substr($s, 0, 1, 'not-an-encoding')); }
        catch (\ValueError $err) { echo $err->getMessage(), "\n"; }
        return $part;
    }
    function before($s) { return mb_strlen($s); }
    function after($s) { return mb_strlen($s); }
    var_dump(probe("aé", 1), before("aé"));
    eval('namespace LocalCalls; function mb_strlen($s) { return 73; }');
    var_dump(before("aé"), after("aé"));
}
