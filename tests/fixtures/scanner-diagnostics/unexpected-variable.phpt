--TEST--
A parse error names a variable
--FILE--
<?php
foreach (['$a $b;', 'f() $b;', '$a = 1 $b = 2;', 'echo 1 $x;', '1 $a', '$a->$b $c;', 'return $a $b;'] as $code) {
    try {
        eval($code);
    } catch (ParseError $error) {
        echo $error->getMessage(), "\n";
    }
}
--EXPECT--
syntax error, unexpected variable "$b"
syntax error, unexpected variable "$b"
syntax error, unexpected variable "$b"
syntax error, unexpected variable "$x", expecting "," or ";"
syntax error, unexpected variable "$a"
syntax error, unexpected variable "$c"
syntax error, unexpected variable "$b", expecting ";"
