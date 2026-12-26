--TEST--
Errors name the line that PHP goes on from in a statement of several lines
--FILE--
<?php
set_error_handler(function ($number, $message, $file, $line) {
    echo "$line: $message\n";
    return true;
});
class Text {
    static function one(int $a) {}
    function two(int $a) {}
}
function three(int $a) {}
$codes = [
    "\nswitch (\n \$missing) {\n case 1:\n case 2:\n}",
    "\nswitch (\n strtoupper('a')) {\n case\n \$missing:\n}",
    "\n(function (): int {\n return\n strtoupper(\n 'x'\n );\n})();",
    "\n(function (): int {\n return \$missing\n ? 1\n : 'z';\n})();",
    "\n(function (): int {\n try { return\n \$missing; } finally {\n echo 1; }\n})();",
    "\ncount(\n\n 5\n);",
    "\n\$x = count(\n \$missing\n);",
    "\nstrlen(\n [],\n);",
    "\nstrtoupper(\n\n[]);",
    "\nintdiv(\n1,\n0);",
    "\nmatch(\n true) {\n 1,\n 2 => 3,\n 4,\n \n 5\n => 6\n};",
    "\nmatch(\n \$missing) {\n \$other,\n \$third => 1,\n};",
    "\nmatch(\n 3) {};",
    "\necho \"a {\$array[\n 'k'\n]} b\n \$missing\";",
    "\n\$s = \"x\n \$one\n \$two {\$three}\n\";",
    "\nforeach (\n strtoupper(\n 'x')\n as \$v) {}",
    "\nforeach (\n \$missing\n as \$v) {}",
    "\n\$f = fn(\n \$a\n)\n =>\n \$a\n + \$missing;\n\$f(1);",
    "\n\$array = [];\n\$array[\n 'k'\n][\n \$missing\n];",
    "\nthree(\n 'q');",
    "\nText::one(\n 'q');",
    "\n(new Text)\n->two(\n 'q');",
    "\n\$x = \$one\n ? 1\n : \$two;",
    "\nthrow\n new\n Error(\n 'z');",
    "\necho\n \$one,\n \$two;",
    "\nwhile (\n \$missing\n) {}",
    "\nisset(\n \$array[\n \$missing]);",
    "\nreturn \$one\n . \$two\n . \$three;",
    "\n\$o = new stdClass;\n\$o\n ->a\n ->b;",
    "\nif (\$one\n && \$two) {\n}\nelseif (\n\$three) {}",
    "\r\n\r\necho \$missing;",
    "\n\$s = <<<X\nabc \$one\n\n\$two\nX;\necho \$three;",
];
foreach ($codes as $code) {
    echo '== ', strtr($code, ["\r" => '', "\n" => '|']), "\n";
    $file = tempnam(sys_get_temp_dir(), 'lines');
    file_put_contents($file, "<?php $code");
    foreach (['eval', 'file'] as $kind) {
        echo $kind, "\n";
        try {
            $kind === 'eval' ? eval($code) : include $file;
        } catch (Error $error) {
            $message = preg_replace(['/, called in.*/', '/\{closure.*?\}/'], ['', '{closure}'], $error->getMessage());
            echo $error->getLine(), ': ', get_class($error), ': ', $message, "\n";
            echo '  ', implode(' ', array_map(fn($frame) => preg_replace('/\{closure.*\}/', '{closure}', $frame['function']), $error->getTrace())), "\n";
        }
    }
    unlink($file);
}
--EXPECT--
== |switch (| $missing) {| case 1:| case 2:|}
eval
4: Undefined variable $missing
5: Undefined variable $missing
file
4: Undefined variable $missing
5: Undefined variable $missing
== |switch (| strtoupper('a')) {| case| $missing:|}
eval
5: Undefined variable $missing
file
5: Undefined variable $missing
== |(function (): int {| return| strtoupper(| 'x'| );|})();
eval
5: TypeError: {closure}(): Return value must be of type int, string returned
  {closure} eval
file
5: TypeError: {closure}(): Return value must be of type int, string returned
  {closure} include
== |(function (): int {| return $missing| ? 1| : 'z';|})();
eval
3: Undefined variable $missing
5: TypeError: {closure}(): Return value must be of type int, string returned
  {closure} eval
file
3: Undefined variable $missing
5: TypeError: {closure}(): Return value must be of type int, string returned
  {closure} include
== |(function (): int {| try { return| $missing; } finally {| echo 1; }|})();
eval
4: Undefined variable $missing
14: TypeError: {closure}(): Return value must be of type int, null returned
  {closure} eval
file
4: Undefined variable $missing
14: TypeError: {closure}(): Return value must be of type int, null returned
  {closure} include
== |count(|| 5|);
eval
4: TypeError: count(): Argument #1 ($value) must be of type Countable|array, int given
  eval
file
4: TypeError: count(): Argument #1 ($value) must be of type Countable|array, int given
  include
== |$x = count(| $missing|);
eval
3: Undefined variable $missing
3: TypeError: count(): Argument #1 ($value) must be of type Countable|array, null given
  eval
file
3: Undefined variable $missing
3: TypeError: count(): Argument #1 ($value) must be of type Countable|array, null given
  include
== |strlen(| [],|);
eval
3: TypeError: strlen(): Argument #1 ($string) must be of type string, array given
  eval
file
3: TypeError: strlen(): Argument #1 ($string) must be of type string, array given
  include
== |strtoupper(||[]);
eval
2: TypeError: strtoupper(): Argument #1 ($string) must be of type string, array given
  strtoupper eval
file
2: TypeError: strtoupper(): Argument #1 ($string) must be of type string, array given
  strtoupper include
== |intdiv(|1,|0);
eval
2: DivisionByZeroError: Division by zero
  intdiv eval
file
2: DivisionByZeroError: Division by zero
  intdiv include
== |match(| true) {| 1,| 2 => 3,| 4,| | 5| => 6|};
eval
3: UnhandledMatchError: Unhandled match case true
  eval
file
3: UnhandledMatchError: Unhandled match case true
  include
== |match(| $missing) {| $other,| $third => 1,|};
eval
4: Undefined variable $missing
4: Undefined variable $other
file
4: Undefined variable $missing
4: Undefined variable $other
== |match(| 3) {};
eval
3: UnhandledMatchError: Unhandled match case 3
  eval
file
3: UnhandledMatchError: Unhandled match case 3
  include
== |echo "a {$array[| 'k'|]} b| $missing";
eval
3: Undefined variable $array
3: Trying to access array offset on null
5: Undefined variable $missing
a  b
 file
3: Undefined variable $array
3: Trying to access array offset on null
5: Undefined variable $missing
a  b
 == |$s = "x| $one| $two {$three}|";
eval
3: Undefined variable $one
4: Undefined variable $two
4: Undefined variable $three
file
3: Undefined variable $one
4: Undefined variable $two
4: Undefined variable $three
== |foreach (| strtoupper(| 'x')| as $v) {}
eval
4: foreach() argument must be of type array|object, string given
file
4: foreach() argument must be of type array|object, string given
== |foreach (| $missing| as $v) {}
eval
3: Undefined variable $missing
3: foreach() argument must be of type array|object, null given
file
3: Undefined variable $missing
3: foreach() argument must be of type array|object, null given
== |$f = fn(| $a|)| =>| $a| + $missing;|$f(1);
eval
7: Undefined variable $missing
file
7: Undefined variable $missing
== |$array = [];|$array[| 'k'|][| $missing|];
eval
4: Undefined array key "k"
6: Undefined variable $missing
6: Trying to access array offset on null
file
4: Undefined array key "k"
6: Undefined variable $missing
6: Trying to access array offset on null
== |three(| 'q');
eval
10: TypeError: three(): Argument #1 ($a) must be of type int, string given
  three eval
file
10: TypeError: three(): Argument #1 ($a) must be of type int, string given
  three include
== |Text::one(| 'q');
eval
7: TypeError: Text::one(): Argument #1 ($a) must be of type int, string given
  one eval
file
7: TypeError: Text::one(): Argument #1 ($a) must be of type int, string given
  one include
== |(new Text)|->two(| 'q');
eval
8: TypeError: Text::two(): Argument #1 ($a) must be of type int, string given
  two eval
file
8: TypeError: Text::two(): Argument #1 ($a) must be of type int, string given
  two include
== |$x = $one| ? 1| : $two;
eval
2: Undefined variable $one
4: Undefined variable $two
file
2: Undefined variable $one
4: Undefined variable $two
== |throw| new| Error(| 'z');
eval
4: Error: z
  eval
file
4: Error: z
  include
== |echo| $one,| $two;
eval
3: Undefined variable $one
4: Undefined variable $two
file
3: Undefined variable $one
4: Undefined variable $two
== |while (| $missing|) {}
eval
3: Undefined variable $missing
file
3: Undefined variable $missing
== |isset(| $array[| $missing]);
eval
4: Undefined variable $missing
4: Using null as an array offset is deprecated, use an empty string instead
file
4: Undefined variable $missing
4: Using null as an array offset is deprecated, use an empty string instead
== |return $one| . $two| . $three;
eval
3: Undefined variable $one
3: Undefined variable $two
4: Undefined variable $three
file
3: Undefined variable $one
3: Undefined variable $two
4: Undefined variable $three
== |$o = new stdClass;|$o| ->a| ->b;
eval
4: Undefined property: stdClass::$a
5: Attempt to read property "b" on null
file
4: Undefined property: stdClass::$a
5: Attempt to read property "b" on null
== |if ($one| && $two) {|}|elseif (|$three) {}
eval
2: Undefined variable $one
6: Undefined variable $three
file
2: Undefined variable $one
6: Undefined variable $three
== ||echo $missing;
eval
3: Undefined variable $missing
file
3: Undefined variable $missing
== |$s = <<<X|abc $one||$two|X;|echo $three;
eval
3: Undefined variable $one
5: Undefined variable $two
7: Undefined variable $three
file
3: Undefined variable $one
5: Undefined variable $two
7: Undefined variable $three
