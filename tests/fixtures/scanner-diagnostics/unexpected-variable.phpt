--TEST--
A parse error names the token as PHP does, a variable too
--FILE--
<?php
foreach (['$a $b;', 'f() $b;', '$a = 1 $b = 2;', 'echo 1 $x;', '1 $a', '$a->$b $c;', 'return $a $b;'] as $code) {
    try {
        eval($code);
    } catch (ParseError $error) {
        echo $error->getMessage(), "\n";
    }
}
$codes = [
    'heredoc in double quotes' => "\$a <<<\"TEXT\"\nx\nTEXT;",
    'heredoc' => "\$a <<<TEXT\nx\nTEXT;",
    'nowdoc' => "\$a <<<'TEXT'\nx\nTEXT;",
    'long heredoc' => "\$a <<<\"" . str_repeat('T', 40) . "\"\nx\n" . str_repeat('T', 40) . ';',
    'double quotes' => '$a "text";',
    'single quotes' => "\$a 'text';",
    'binary' => '$a b"text";',
    'empty text' => '$a "";',
    'quotes in quotes' => '$a "\'text\'";',
    'two lines' => "\$a 'first\nsecond';",
    'long text' => '$a "' . str_repeat('t', 50) . '";',
    'long name' => '$a ' . str_repeat('n', 50) . ';',
    'float' => '$a 1.5;',
    'namespaced' => '$a N\\f();',
    'fully qualified' => '$a \\f();',
    'constant' => '$a null;',
    'constant in capitals' => '$a TRUE;',
    'constant after echo' => 'echo 1 False;',
    'keyword' => '$a WHILE;',
    'magic' => '$a __line__;',
    'brace' => '$a {',
    'bracket' => '$a ];',
    'end' => '$a',
    'open text' => '$a "x $b";',
    'echo heredoc' => "echo 1 <<<\"TEXT\"\nx\nTEXT;",
    'goto text' => 'goto "x";',
];
foreach ([31, 32, 33, 34] as $length) {
    $codes["variable of $length"] = '$a $' . str_repeat('v', $length - 1) . ';';
}
foreach ($codes as $name => $code) {
    try {
        eval($code);
        echo "$name: accepted\n";
    } catch (ParseError $error) {
        echo "$name: ", $error->getMessage(), "\n";
    }
    try {
        token_get_all("<?php $code", TOKEN_PARSE);
    } catch (ParseError $error) {
        echo "    ", $error->getMessage(), "\n";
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
heredoc in double quotes: syntax error, unexpected heredoc start "<<<"TEXT"
    syntax error, unexpected heredoc start "<<<"TEXT"
heredoc: syntax error, unexpected heredoc start "<<<TEXT"
    syntax error, unexpected heredoc start "<<<TEXT"
nowdoc: syntax error, unexpected heredoc start "<<<'TEXT"
    syntax error, unexpected heredoc start "<<<'TEXT"
long heredoc: syntax error, unexpected heredoc start "<<<"TTTTTTTTTTTTTTTTTTTTTTTTTT..."
    syntax error, unexpected heredoc start "<<<"TTTTTTTTTTTTTTTTTTTTTTTTTT..."
double quotes: syntax error, unexpected double-quoted string "text"
    syntax error, unexpected double-quoted string "text"
single quotes: syntax error, unexpected single-quoted string "text"
    syntax error, unexpected single-quoted string "text"
binary: syntax error, unexpected quoted string "b"text"
    syntax error, unexpected quoted string "b"text"
empty text: syntax error, unexpected double-quoted string ""
    syntax error, unexpected double-quoted string ""
quotes in quotes: syntax error, unexpected double-quoted string "'text'"
    syntax error, unexpected double-quoted string "'text'"
two lines: syntax error, unexpected single-quoted string "first"
    syntax error, unexpected single-quoted string "first"
long text: syntax error, unexpected double-quoted string "tttttttttttttttttttttttttttttt..."
    syntax error, unexpected double-quoted string "tttttttttttttttttttttttttttttt..."
long name: syntax error, unexpected identifier "nnnnnnnnnnnnnnnnnnnnnnnnnnnnnn..."
    syntax error, unexpected identifier "nnnnnnnnnnnnnnnnnnnnnnnnnnnnnn..."
float: syntax error, unexpected floating-point number "1.5"
    syntax error, unexpected floating-point number "1.5"
namespaced: syntax error, unexpected namespaced name "N\f"
    syntax error, unexpected namespaced name "N\f"
fully qualified: syntax error, unexpected fully qualified name "\f"
    syntax error, unexpected fully qualified name "\f"
constant: syntax error, unexpected identifier "null"
    syntax error, unexpected identifier "null"
constant in capitals: syntax error, unexpected identifier "TRUE"
    syntax error, unexpected identifier "TRUE"
constant after echo: syntax error, unexpected identifier "False", expecting "," or ";"
    syntax error, unexpected identifier "False", expecting "," or ";"
keyword: syntax error, unexpected token "while"
    syntax error, unexpected token "while"
magic: syntax error, unexpected token "__LINE__"
    syntax error, unexpected token "__LINE__"
brace: syntax error, unexpected token "{"
    syntax error, unexpected token "{"
bracket: Unmatched ']'
    Unmatched ']'
end: syntax error, unexpected end of file
    syntax error, unexpected end of file
open text: syntax error, unexpected double-quote mark
    syntax error, unexpected double-quote mark
echo heredoc: syntax error, unexpected heredoc start "<<<"TEXT", expecting "," or ";"
    syntax error, unexpected heredoc start "<<<"TEXT", expecting "," or ";"
goto text: syntax error, unexpected double-quoted string "x", expecting identifier
    syntax error, unexpected double-quoted string "x", expecting identifier
variable of 31: syntax error, unexpected variable "$vvvvvvvvvvvvvvvvvvvvvvvvvvvvvv"
    syntax error, unexpected variable "$vvvvvvvvvvvvvvvvvvvvvvvvvvvvvv"
variable of 32: syntax error, unexpected variable "$vvvvvvvvvvvvvvvvvvvvvvvvvvvvvvv"
    syntax error, unexpected variable "$vvvvvvvvvvvvvvvvvvvvvvvvvvvvvvv"
variable of 33: syntax error, unexpected variable "$vvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvv"
    syntax error, unexpected variable "$vvvvvvvvvvvvvvvvvvvvvvvvvvvvvvvv"
variable of 34: syntax error, unexpected variable "$vvvvvvvvvvvvvvvvvvvvvvvvvvvvv..."
    syntax error, unexpected variable "$vvvvvvvvvvvvvvvvvvvvvvvvvvvvv..."
