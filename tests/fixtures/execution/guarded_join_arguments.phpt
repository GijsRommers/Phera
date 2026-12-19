--TEST--
Computed native string arguments preserve autoload, aliases, exceptions and warning reentry
--FILE--
<?php
namespace JoinArguments;

spl_autoload_register(function ($name) {
    echo "load $name\n";
    class Rules {
        const PATTERN = '([a-z]+)';
        const BAD = '(';
        const EMPTY = '';
        const NUMBER = 123;
        private const SECRET = 'hidden';
    }
});

function matchText(string $s, &$out) {
    try {
        if (preg_match('/^' . Rules::PATTERN . '$/', $s, $out)) {
            return (string)$s;
        }
        return '-';
    } catch (\Throwable $e) {
        echo $e->getMessage(), "\n";
        throw $e;
    }
}

function checkStrings() {
    echo strlen('<' . Rules::PATTERN . '>'), ' ',
         bin2hex("\0" . Rules::EMPTY . 'x'), ' ',
         strtoupper('n' . Rules::NUMBER . '!'), "\n";
    try {
        echo strlen('a' . Rules::SECRET . 'b');
    } catch (\Error $e) {
        echo $e->getMessage(), "\n";
    }
}

$out = ['old'];
$alias =& $out;
foreach (['one', 'two', '3', 'four'] as $s) {
    echo matchText($s, $out), '/', $alias[0] ?? '-', "\n";
    checkStrings();
}
set_error_handler(function ($level, $message) {
    echo $message, "\n";
    echo matchText('nested', $local), "\n";
    return true;
});
for ($i = 0; $i < 2; ++$i) {
    var_dump(preg_match('/' . Rules::BAD . '/', 'bad', $out));
}
restore_error_handler();
echo $alias[0], "\n";
--EXPECT--
load JoinArguments\Rules
one/one
10 0078 N123!
Cannot access private constant JoinArguments\Rules::SECRET
two/two
10 0078 N123!
Cannot access private constant JoinArguments\Rules::SECRET
-/-
10 0078 N123!
Cannot access private constant JoinArguments\Rules::SECRET
four/four
10 0078 N123!
Cannot access private constant JoinArguments\Rules::SECRET
preg_match(): Compilation failed: missing closing parenthesis at offset 1
nested
bool(false)
preg_match(): Compilation failed: missing closing parenthesis at offset 1
nested
bool(false)
four
