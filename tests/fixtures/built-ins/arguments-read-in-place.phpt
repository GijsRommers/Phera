--TEST--
A result may replace a variable that is also an argument
--FILE--
<?php
$a = ['x' => 1, 2];
$a = array_merge($a, $a, ['y' => &$a]);
echo count($a), count($a['y']), "\n";
unset($a);
$a = [3, 1, 2];
$a = array_slice($a, 1);
$a = array_reverse($a);
$s = 'a,b';
$s = str_replace(',', $s, $s);
$s = str_pad($s, 8, $s);
$s = substr_replace($s, $s, 1, 2);
echo json_encode($a), $s, "\n";
function fail(int $n, string $m) { throw new ErrorException($m); }
set_error_handler('fail');
foreach ([
    fn() => array_combine(['a'], []),
    fn() => array_combine([[]], [1]),
    fn() => array_fill_keys([[], 'b'], 1),
    fn() => array_flip(['a', 1.5]),
    fn() => array_fill(0, -1, 0),
    fn() => sprintf('%d %d', 1),
    fn() => vsprintf('%d %d', [1]),
    fn() => sprintf('%z', 1),
    fn() => number_format('x'),
    fn() => str_pad('a', 5, ''),
    fn() => str_repeat('a', -1),
    fn() => implode(',', [[1]]),
    fn() => unserialize('a:1:{i:0;i:1'),
    fn() => str_pad(null, 3),
] as $n => $call) {
    try {
        echo $n, ' ', json_encode($call()), "\n";
    } catch (Throwable $e) {
        echo $n, ' ', $e::class, ': ', $e->getMessage(), ' ', $e->getTrace()[0]['function'], "\n";
    }
}
--EXPECT--
44
[2,1]aaa,bbaa,bbaa,
0 0 ValueError: array_combine(): Argument #1 ($keys) and argument #2 ($values) must have the same number of elements array_combine
1 1 ErrorException: Array to string conversion fail
2 2 ErrorException: Array to string conversion fail
3 3 ErrorException: array_flip(): Can only flip string and integer values, entry skipped fail
4 4 ValueError: array_fill(): Argument #2 ($count) must be greater than or equal to 0 array_fill
5 5 ArgumentCountError: 3 arguments are required, 2 given sprintf
6 6 ValueError: The arguments array must contain 2 items, 1 given vsprintf
7 7 ValueError: Unknown format specifier "z" sprintf
8 8 TypeError: number_format(): Argument #1 ($num) must be of type int|float, string given number_format
9 9 ValueError: str_pad(): Argument #3 ($pad_string) must not be empty str_pad
10 10 ValueError: str_repeat(): Argument #2 ($times) must be greater than or equal to 0 str_repeat
11 11 ErrorException: Array to string conversion fail
12 12 ErrorException: unserialize(): Error at offset 9 of 12 bytes fail
13 13 ErrorException: str_pad(): Passing null to parameter #1 ($string) of type string is deprecated fail
