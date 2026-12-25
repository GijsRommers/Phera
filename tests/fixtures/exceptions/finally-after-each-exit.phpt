--TEST--
A finally body after a normal end, a throw, a return and a jump
--FILE--
<?php
// A `finally` body that runs after a normal end, a throw, a return and a jump.
function trace($text) { echo $text, ' '; return $text; }
function plain($mode) {
    $log = [];
    for ($i = 0; $i < 3; $i++) {
        try {
            $log[] = "try$i";
            if ($mode === 'break' && $i === 1) break;
            if ($mode === 'continue' && $i === 1) continue;
            if ($mode === 'return' && $i === 1) return implode(',', $log);
            if ($mode === 'throw' && $i === 1) throw new LogicException('thrown');
            if ($mode === 'caught' && $i === 1) throw new RuntimeException('caught');
        } catch (RuntimeException $e) {
            $log[] = $e->getMessage() . '@' . $e->getLine();
        } finally {
            $log[] = $i ? "finally$i" : 'first';
            static $calls = 0;
            $calls++;
            foreach (['a' => 1, 'b' => 2] as $key => $value) { if ($value === 2) { break; } $log[] = $key; }
            echo implode(',', $log), ' #', $calls, "\n";
        }
        $log[] = 'after';
    }
    return implode(',', $log);
}
foreach (['none', 'break', 'continue', 'return', 'throw', 'caught'] as $mode) {
    try { echo $mode, ': ', plain($mode), "\n"; } catch (LogicException $e) { echo get_class($e), ' ', $e->getMessage(), "\n"; }
}

echo "-- closures, functions and classes in the body\n";
function declares($throw) {
    try { if ($throw) throw new Exception('x'); }
    finally {
        $f = function ($x) use ($throw) { static $n = 0; return ++$n . $x . var_export($throw, true); };
        echo $f('a'), $f('b'), "\n";
        if (!function_exists('late')) { function late() { return __FUNCTION__ . __LINE__; } }
        if (!class_exists('Late', false)) { class Late { const X = __LINE__; } }
        echo late(), Late::X, "\n";
    }
}
declares(false);
try { declares(true); } catch (Exception $e) { echo $e->getMessage(), ' line ', $e->getLine(), "\n"; }

echo "-- errors in the body\n";
function fails($throw) {
    try { if ($throw) throw new Exception('first'); }
    finally { trace('body'); intdiv(1, 0); }
}
foreach ([false, true] as $throw) {
    try { fails($throw); }
    catch (Error $e) { echo get_class($e), ' ', $e->getLine(), ' previous ', $e->getPrevious() ? $e->getPrevious()->getMessage() : 'none', "\n", $e->getTraceAsString(), "\n"; }
}
function overrides($throw) {
    try { if ($throw) throw new Exception('lost'); } finally { return $throw ? 'returned' : 'normal'; }
}
echo overrides(false), overrides(true), "\n";

echo "-- nested\n";
function nested($throw) {
    try { try { echo 'a'; if ($throw) throw new Exception('n'); } finally { echo 'b'; try { echo 'c'; } finally { echo 'd'; } echo 'e'; } echo 'f'; }
    catch (Exception $e) { echo 'g'; }
    finally { echo 'h'; for ($i = 0; $i < 3; $i++) { if ($i === 1) continue; echo $i; } switch ($i) { case 3: echo 'three'; break; default: echo 'other'; } }
    echo "i\n";
}
nested(false); nested(true);

echo "-- jumps\n";
function jumps() {
    $i = 0;
    try { echo 'x'; }
    finally { again: echo ++$i; if ($i < 3) goto again; if ($i === 3) goto done; echo 'skipped'; done: echo 'done'; }
    echo "\n";
}
jumps();

echo "-- generators\n";
function values($throw) {
    try { yield 1; if ($throw) throw new Exception('g'); yield 2; }
    finally { echo '[finally]'; }
    yield 3;
}
function yields() { try { echo 'try '; } finally { $got = yield 'inside'; echo "got $got "; } yield 'after'; }
foreach (values(false) as $v) echo $v; echo "\n";
try { foreach (values(true) as $v) echo $v; } catch (Exception $e) { echo $e->getMessage(), "\n"; }
$g = yields(); echo $g->current(), ' ', $g->send('it'), "\n";
$g = values(false); $g->current(); unset($g); echo "\n";
$g = yields(); $g->current(); unset($g); echo "destroyed\n";

echo "-- order of release\n";
class Noisy { function __construct(public $n) {} function __destruct() { echo "~{$this->n} "; } }
function releases() {
    $a = new Noisy('a');
    try { $b = new Noisy('b'); $a = null; echo 'end '; } finally { $b = new Noisy('c'); echo 'finally '; unset($b); echo 'unset '; }
    echo "last ";
}
releases(); echo "\n";
echo "-- a trace from the body\n";
function traced() { try { echo ''; } finally { echo (new Exception)->getTraceAsString(), ' ', (new Exception)->getLine(), "\n"; undefined_function($missing); } }
try { traced(); } catch (Error $e) { echo $e->getMessage(), ' ', $e->getLine(), "\n"; }
--EXPECTF--
none: try0,first,a #1
try0,first,a,after,try1,finally1,a #2
try0,first,a,after,try1,finally1,a,after,try2,finally2,a #3
try0,first,a,after,try1,finally1,a,after,try2,finally2,a,after
break: try0,first,a #4
try0,first,a,after,try1,finally1,a #5
try0,first,a,after,try1,finally1,a
continue: try0,first,a #6
try0,first,a,after,try1,finally1,a #7
try0,first,a,after,try1,finally1,a,try2,finally2,a #8
try0,first,a,after,try1,finally1,a,try2,finally2,a,after
return: try0,first,a #9
try0,first,a,after,try1,finally1,a #10
try0,first,a,after,try1
throw: try0,first,a #11
try0,first,a,after,try1,finally1,a #12
LogicException thrown
caught: try0,first,a #13
try0,first,a,after,try1,caught@13,finally1,a #14
try0,first,a,after,try1,caught@13,finally1,a,after,try2,finally2,a #15
try0,first,a,after,try1,caught@13,finally1,a,after,try2,finally2,a,after
-- closures, functions and classes in the body
1afalse2bfalse
late3738
1atrue2btrue
late3738
x line 33
-- errors in the body
body DivisionByZeroError 48 previous none
#0 %s(48): intdiv(1, 0)
#1 %s(51): fails(false)
#2 {main}
body DivisionByZeroError 48 previous first
#0 %s(48): intdiv(1, 0)
#1 %s(51): fails(true)
#2 {main}
normalreturned
-- nested
abcdefh02threei
abcdegh02threei
-- jumps
x123done
-- generators
12[finally]3
1[finally]g
try inside got it after
[finally]
try destroyed
-- order of release
~a end ~b finally ~c unset last 
-- a trace from the body
#0 %s(100): traced()
#1 {main} 99
Call to undefined function undefined_function() 99
