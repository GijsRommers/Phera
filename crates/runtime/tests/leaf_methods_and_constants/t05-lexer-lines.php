<?php
// Scanner messages whose line numbers the lexer works out only when there
// is something to report.
$sources = [
    "if (1) {\n\n  echo 1;\n)",
    "\$a = [1,\n2,\n3);",
    "echo 1;\n}\n",
    "echo (1\n\n",
    "\$x = \"a\n\\400\";\nreturn \$x;",
    "return (integer) \"5\"\n;",
    "return 1;",
];
foreach ($sources as $source) {
    try {
        var_dump(eval($source));
    } catch (ParseError $e) {
        echo get_class($e), ': ', $e->getMessage(), ' on line ', $e->getLine(), "\n";
    }
}
foreach (token_get_all("<?php\n\$s = \"\\400\";\n(1];\n") as $token) {
    echo is_array($token) ? token_name($token[0]) . '@' . $token[2] : $token, ' ';
}
echo "\n";
