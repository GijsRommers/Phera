--TEST--
Joining strings around class constants preserves native argument binding, warnings and aliases
--FILE--
<?php
namespace Joined;

class Token {
    const PART = '([a-z]+)';
    const BAD = '(';
    const NUMBER = 42;
    const EMPTY = '';
    private const HIDDEN = 'secret';
}

function capture($text, &$matches) {
    $ok = preg_match('/^' . Token::PART . '$/', $text, $matches);
    echo "$ok:", $matches[1] ?? '-', "\n";
}
function prefix($a) {
    return $a . Token::PART . "\0!";
}

$matches = ['old'];
$alias =& $matches;
foreach (['first', 'second', '0', 'last'] as $s) {
    capture($s, $matches);
    echo $alias[0] ?? '-', "\n";
}
foreach (['', "a\0b", str_repeat('x', 30)] as $s) {
    echo bin2hex(prefix($s)), "\n";
}
echo '<' . Token::NUMBER . '>', '<' . Token::EMPTY . '>', "\n";
try {
    echo '<' . Token::HIDDEN . '>';
} catch (\Error $e) {
    echo $e->getMessage(), "\n";
}
set_error_handler(function ($severity, $message) {
    echo "warning: ", $message, "\n";
    capture('nested', $local);
    return true;
});
for ($i = 0; $i < 2; ++$i) {
    var_dump(preg_match('/' . Token::BAD . '/', $s, $matches));
}
restore_error_handler();
echo $alias[0], "\n";

spl_autoload_register(function ($name) {
    echo "load $name\n";
    class Late { const PART = 'late'; }
});
for ($i = 0; $i < 2; ++$i) {
    echo '[' . Late::PART . ']', "\n";
}

if ($matches) {
    function preg_match($re, $s, &$out) {
        $out = [$s];
        echo "shadow $re\n";
    }
}
preg_match('/^' . Token::PART . '$/', 'shadow', $matches);
echo $alias[0], "\n";
capture('bound', $matches);
--EXPECT--
1:first
first
1:second
second
0:-
-
1:last
last
285b612d7a5d2b290021
610062285b612d7a5d2b290021
787878787878787878787878787878787878787878787878787878787878285b612d7a5d2b290021
<42><>
Cannot access private constant Joined\Token::HIDDEN
warning: preg_match(): Compilation failed: missing closing parenthesis at offset 1
1:nested
bool(false)
warning: preg_match(): Compilation failed: missing closing parenthesis at offset 1
1:nested
bool(false)
last
load Joined\Late
[late]
[late]
shadow /^([a-z]+)$/
shadow
1:bound
