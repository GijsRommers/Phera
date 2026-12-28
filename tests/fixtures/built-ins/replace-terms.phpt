--TEST--
Replacement terms scan original bytes once, cascade in order and update a shared count
--FILE--
<?php
$count = 99;
$alias =& $count;
$input = ['tag' => str_repeat('[[x]]&', 60), 8 => '[[&]]', 'empty' => ''];
$copy = $input;
$out = str_replace(['[[', ']]', '&', 'x'], ['[', ']', '&amp;'], $input, $alias);
var_dump($input === $copy, $out === ['tag' => str_repeat('[]&amp;', 60), 8 => '[&amp;]', 'empty' => ''], $count);

echo str_replace(['&', '&amp;'], ['&amp;', '+'], '&&', $count), " $alias\n";
echo str_ireplace('aa', 'AAA', 'aAaAa', $count), " $alias\n";
echo bin2hex(str_ireplace(["a\0", "\xff", "[", "É"], ['X', '', '<', 'z'], "A\0a\0\xff[{éÉ", $count)), " $alias\n";
echo bin2hex(str_ireplace("\0b", '!', "a\0BA\0b", $count)), " $alias\n";
echo str_replace('a', '', 'aaa', $count), "($alias)\n";

class Term {
    public function __construct(private string $text) {}
    public function __toString(): string {
        echo '[', $this->text, ']';
        return $this->text;
    }
}
echo str_ireplace([new Term('miss'), new Term('a'), new Term('skip')],
                  [new Term('B'), '', new Term('C')], 'Aa', $count), "($alias)\n";
set_error_handler(function ($level) {
    echo $level, ' ', str_replace('x', '++', 'xx'), "\n";
    return true;
});
echo str_replace('1', null, 121, $count), "($alias)\n";
restore_error_handler();
try {
    str_replace('x', ['a'], 'xyz', $count);
} catch (TypeError $e) {
    echo $e->getMessage(), "\n";
}
?>
--EXPECT--
bool(true)
bool(true)
int(243)
++ 4
AAAAAAa 2
58583c7bc3a97a 5
61214121 2
(3)
[miss][B][a](2)
8192 ++++
2(2)
str_replace(): Argument #2 ($replace) must be of type string when argument #1 ($search) is a string
