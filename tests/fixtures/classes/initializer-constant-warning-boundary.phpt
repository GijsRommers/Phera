--TEST--
A class constant is published after its own warning handler returns, before a later warning
--FILE--
<?php
const S = "x";
class C {
    const X = S[1];
    const Y = [self::X, S[2]];
}
$i = 0;
set_error_handler(function() use (&$i) { if (++$i === 2) throw new Exception; });
try { $a = C::Y; } catch (Exception $e) {}
$b = C::X;
echo $i, "\n";
restore_error_handler();

class Reentrant {
    const X = S[1];
    const Y = [self::X, S[2]];
}
$i = 0;
set_error_handler(function ($n, $s) use (&$i) {
    echo $s, "\n";
    if (++$i === 2) {
        echo "nested\n";
        $x = Reentrant::X;
        echo "done\n";
    }
});
$y = Reentrant::Y;
--EXPECT--
2
Uninitialized string offset 1
Uninitialized string offset 2
nested
done
