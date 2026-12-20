--TEST--
Discarded local compound assignment preserves aliases, warnings and cleanup in try/finally
--FILE--
<?php
set_error_handler(function ($severity, $message) { echo $message, "\n"; });
class Part {
    function __toString(): string { echo "cast\n"; return "!"; }
    function __destruct() { echo "drop\n"; }
}
function update(&$s) {
    $alias =& $s;
    $copy = $s;
    try {
        $s .= new Part();
        $saved = ($s .= "?");
        $alias .= ".";
        $a = ['k' => [1]];
        $b = $a;
        $a += ['v' => 3];
        $a['k'][0] += 2;
        $undefined += 2;
        echo "$saved $copy $undefined ", json_encode([$a, $b]), "\n";
        $s /= 0;
    } catch (Throwable $e) {
        echo $e->getMessage(), "\n";
    } finally { echo "finally:$alias\n"; }
}
$text = "ok";
update($text);
echo "end:$text\n";
--EXPECT--
cast
drop
Undefined variable $undefined
ok!? ok 2 [{"k":[3],"v":3},{"k":[1]}]
Unsupported operand types: string / int
finally:ok!?.
end:ok!?.
