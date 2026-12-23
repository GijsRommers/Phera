--TEST--
min() and max() written with two arguments choose as PHP's operators do
--FILE--
<?php
// min($a, $b) and max($a, $b) are operators in PHP 8.5: they choose the
// other value than the same functions with a list or three arguments when
// both are equal, or when one is NAN.
set_error_handler(function ($level, $message) { echo "[$message]"; return true; });
function show($value) { return is_array($value) || is_object($value) ? json_encode($value, JSON_PARTIAL_OUTPUT_ON_ERROR) : var_export($value, true); }
function smaller($a, $b) { return min($a, $b); }
function larger($a, $b) { return max($a, $b); }
$values = ['1', 1, 1.0, true, false, null, 0, -0.0, '', 'abc', 'ABC', NAN, INF, [], [1], [1, 2], '01', '1e0', ' 1',
    PHP_INT_MAX, (float) PHP_INT_MAX, 9007199254740993, 9007199254740992.0, 'nan', '0', new ArrayObject([1]), ['a' => 1], ['a' => NAN], -1];
foreach ($values as $a) {
    foreach ($values as $b) {
        echo show($a), ' ', show($b), ': ', show(smaller($a, $b)), ' ', show(larger($a, $b)),
            ' list ', show(min([$a, $b])), ' ', show(max([$a, $b])),
            ' three ', show(min($a, $b, $a)), ' ', show(max($a, $b, $b)), "\n";
    }
}
function in_a_loop($a, $b) { for ($i = 0; $i < 3000; $i++) { $x = min($a, $b); $y = max($a, $b); } return show($x) . ' ' . show($y); }
echo in_a_loop(1, 1.0), ' ', in_a_loop(1.0, 1), ' ', in_a_loop(NAN, 1), ' ', in_a_loop(1, NAN), ' ', in_a_loop(0.0, -0.0), "\n";
?>
--EXPECT--
'1' '1': '1' '1' list '1' '1' three '1' '1'
'1' 1: 1 '1' list '1' '1' three '1' '1'
'1' 1.0: 1.0 '1' list '1' '1' three '1' '1'
'1' true: true '1' list '1' '1' three '1' '1'
'1' false: false '1' list false '1' three false '1'
'1' NULL: NULL '1' list NULL '1' three NULL '1'
'1' 0: 0 '1' list 0 '1' three 0 '1'
'1' -0.0: -0.0 '1' list -0.0 '1' three -0.0 '1'
'1' '': '' '1' list '' '1' three '' '1'
'1' 'abc': '1' 'abc' list '1' 'abc' three '1' 'abc'
'1' 'ABC': '1' 'ABC' list '1' 'ABC' three '1' 'ABC'
'1' NAN: NAN '1' list NAN '1' three '1' NAN
'1' INF: '1' INF list '1' INF three '1' INF
'1' []: '1' [] list '1' [] three '1' []
'1' [1]: '1' [1] list '1' [1] three '1' [1]
'1' [1,2]: '1' [1,2] list '1' [1,2] three '1' [1,2]
'1' '01': '01' '1' list '1' '1' three '1' '1'
'1' '1e0': '1e0' '1' list '1' '1' three '1' '1'
'1' ' 1': ' 1' '1' list '1' '1' three '1' '1'
'1' 9223372036854775807: '1' 9223372036854775807 list '1' 9223372036854775807 three '1' 9223372036854775807
'1' 9.223372036854776E+18: '1' 9.223372036854776E+18 list '1' 9.223372036854776E+18 three '1' 9.223372036854776E+18
'1' 9007199254740993: '1' 9007199254740993 list '1' 9007199254740993 three '1' 9007199254740993
'1' 9007199254740992.0: '1' 9007199254740992.0 list '1' 9007199254740992.0 three '1' 9007199254740992.0
'1' 'nan': '1' 'nan' list '1' 'nan' three '1' 'nan'
'1' '0': '0' '1' list '0' '1' three '0' '1'
'1' {"0":1}: '1' {"0":1} list '1' {"0":1} three '1' {"0":1}
'1' {"a":1}: '1' {"a":1} list '1' {"a":1} three '1' {"a":1}
'1' {"a":0}: '1' {"a":0} list '1' {"a":0} three '1' {"a":0}
'1' -1: -1 '1' list -1 '1' three -1 '1'
1 '1': '1' 1 list 1 1 three 1 1
1 1: 1 1 list 1 1 three 1 1
1 1.0: 1.0 1 list 1 1 three 1 1
1 true: true 1 list 1 1 three 1 1
1 false: false 1 list false 1 three false 1
1 NULL: NULL 1 list NULL 1 three NULL 1
1 0: 0 1 list 0 1 three 0 1
1 -0.0: -0.0 1 list -0.0 1 three -0.0 1
1 '': '' 1 list '' 1 three '' 1
1 'abc': 1 'abc' list 1 'abc' three 1 'abc'
1 'ABC': 1 'ABC' list 1 'ABC' three 1 'ABC'
1 NAN: NAN NAN list NAN 1 three 1 1
1 INF: 1 INF list 1 INF three 1 INF
1 []: 1 [] list 1 [] three 1 []
1 [1]: 1 [1] list 1 [1] three 1 [1]
1 [1,2]: 1 [1,2] list 1 [1,2] three 1 [1,2]
1 '01': '01' 1 list 1 1 three 1 1
1 '1e0': '1e0' 1 list 1 1 three 1 1
1 ' 1': ' 1' 1 list 1 1 three 1 1
1 9223372036854775807: 1 9223372036854775807 list 1 9223372036854775807 three 1 9223372036854775807
1 9.223372036854776E+18: 1 9.223372036854776E+18 list 1 9.223372036854776E+18 three 1 9.223372036854776E+18
1 9007199254740993: 1 9007199254740993 list 1 9007199254740993 three 1 9007199254740993
1 9007199254740992.0: 1 9007199254740992.0 list 1 9007199254740992.0 three 1 9007199254740992.0
1 'nan': 1 'nan' list 1 'nan' three 1 'nan'
1 '0': '0' 1 list '0' 1 three '0' 1
1 {"0":1}: [Object of class ArrayObject could not be converted to int]{"0":1} [Object of class ArrayObject could not be converted to int]1 list [Object of class ArrayObject could not be converted to int]1 [Object of class ArrayObject could not be converted to int]1 three [Object of class ArrayObject could not be converted to int]1 [Object of class ArrayObject could not be converted to int][Object of class ArrayObject could not be converted to int]1
1 {"a":1}: 1 {"a":1} list 1 {"a":1} three 1 {"a":1}
1 {"a":0}: 1 {"a":0} list 1 {"a":0} three 1 {"a":0}
1 -1: -1 1 list -1 1 three -1 1
1.0 '1': '1' 1.0 list 1.0 1.0 three 1.0 1.0
1.0 1: 1 1.0 list 1.0 1.0 three 1.0 1.0
1.0 1.0: 1.0 1.0 list 1.0 1.0 three 1.0 1.0
1.0 true: true 1.0 list 1.0 1.0 three 1.0 1.0
1.0 false: false 1.0 list false 1.0 three false 1.0
1.0 NULL: NULL 1.0 list NULL 1.0 three NULL 1.0
1.0 0: 0 1.0 list 0 1.0 three 0 1.0
1.0 -0.0: -0.0 1.0 list -0.0 1.0 three -0.0 1.0
1.0 '': '' 1.0 list '' 1.0 three '' 1.0
1.0 'abc': 1.0 'abc' list 1.0 'abc' three 1.0 'abc'
1.0 'ABC': 1.0 'ABC' list 1.0 'ABC' three 1.0 'ABC'
1.0 NAN: NAN NAN list NAN 1.0 three 1.0 1.0
1.0 INF: 1.0 INF list 1.0 INF three 1.0 INF
1.0 []: 1.0 [] list 1.0 [] three 1.0 []
1.0 [1]: 1.0 [1] list 1.0 [1] three 1.0 [1]
1.0 [1,2]: 1.0 [1,2] list 1.0 [1,2] three 1.0 [1,2]
1.0 '01': '01' 1.0 list 1.0 1.0 three 1.0 1.0
1.0 '1e0': '1e0' 1.0 list 1.0 1.0 three 1.0 1.0
1.0 ' 1': ' 1' 1.0 list 1.0 1.0 three 1.0 1.0
1.0 9223372036854775807: 1.0 9223372036854775807 list 1.0 9223372036854775807 three 1.0 9223372036854775807
1.0 9.223372036854776E+18: 1.0 9.223372036854776E+18 list 1.0 9.223372036854776E+18 three 1.0 9.223372036854776E+18
1.0 9007199254740993: 1.0 9007199254740993 list 1.0 9007199254740993 three 1.0 9007199254740993
1.0 9007199254740992.0: 1.0 9007199254740992.0 list 1.0 9007199254740992.0 three 1.0 9007199254740992.0
1.0 'nan': 1.0 'nan' list 1.0 'nan' three 1.0 'nan'
1.0 '0': '0' 1.0 list '0' 1.0 three '0' 1.0
1.0 {"0":1}: [Object of class ArrayObject could not be converted to float]{"0":1} [Object of class ArrayObject could not be converted to float]1.0 list [Object of class ArrayObject could not be converted to float]1.0 [Object of class ArrayObject could not be converted to float]1.0 three [Object of class ArrayObject could not be converted to float]1.0 [Object of class ArrayObject could not be converted to float][Object of class ArrayObject could not be converted to float]1.0
1.0 {"a":1}: 1.0 {"a":1} list 1.0 {"a":1} three 1.0 {"a":1}
1.0 {"a":0}: 1.0 {"a":0} list 1.0 {"a":0} three 1.0 {"a":0}
1.0 -1: -1 1.0 list -1 1.0 three -1 1.0
true '1': '1' true list true true three true true
true 1: 1 true list true true three true true
true 1.0: 1.0 true list true true three true true
true true: true true list true true three true true
true false: false true list false true three false true
true NULL: NULL true list NULL true three NULL true
true 0: 0 true list 0 true three 0 true
true -0.0: -0.0 true list -0.0 true three -0.0 true
true '': '' true list '' true three '' true
true 'abc': 'abc' true list true true three true true
true 'ABC': 'ABC' true list true true three true true
true NAN: NAN true list true true three true true
true INF: INF true list true true three true true
true []: [] true list [] true three [] true
true [1]: [1] true list true true three true true
true [1,2]: [1,2] true list true true three true true
true '01': '01' true list true true three true true
true '1e0': '1e0' true list true true three true true
true ' 1': ' 1' true list true true three true true
true 9223372036854775807: 9223372036854775807 true list true true three true true
true 9.223372036854776E+18: 9.223372036854776E+18 true list true true three true true
true 9007199254740993: 9007199254740993 true list true true three true true
true 9007199254740992.0: 9007199254740992.0 true list true true three true true
true 'nan': 'nan' true list true true three true true
true '0': '0' true list '0' true three '0' true
true {"0":1}: {"0":1} true list true true three true true
true {"a":1}: {"a":1} true list true true three true true
true {"a":0}: {"a":0} true list true true three true true
true -1: -1 true list true true three true true
false '1': false '1' list false '1' three false '1'
false 1: false 1 list false 1 three false 1
false 1.0: false 1.0 list false 1.0 three false 1.0
false true: false true list false true three false true
false false: false false list false false three false false
false NULL: NULL false list false false three false false
false 0: 0 false list false false three false false
false -0.0: -0.0 false list false false three false false
false '': '' false list false false three false false
false 'abc': false 'abc' list false 'abc' three false 'abc'
false 'ABC': false 'ABC' list false 'ABC' three false 'ABC'
false NAN: false NAN list false NAN three false NAN
false INF: false INF list false INF three false INF
false []: [] false list false false three false false
false [1]: false [1] list false [1] three false [1]
false [1,2]: false [1,2] list false [1,2] three false [1,2]
false '01': false '01' list false '01' three false '01'
false '1e0': false '1e0' list false '1e0' three false '1e0'
false ' 1': false ' 1' list false ' 1' three false ' 1'
false 9223372036854775807: false 9223372036854775807 list false 9223372036854775807 three false 9223372036854775807
false 9.223372036854776E+18: false 9.223372036854776E+18 list false 9.223372036854776E+18 three false 9.223372036854776E+18
false 9007199254740993: false 9007199254740993 list false 9007199254740993 three false 9007199254740993
false 9007199254740992.0: false 9007199254740992.0 list false 9007199254740992.0 three false 9007199254740992.0
false 'nan': false 'nan' list false 'nan' three false 'nan'
false '0': '0' false list false false three false false
false {"0":1}: false {"0":1} list false {"0":1} three false {"0":1}
false {"a":1}: false {"a":1} list false {"a":1} three false {"a":1}
false {"a":0}: false {"a":0} list false {"a":0} three false {"a":0}
false -1: false -1 list false -1 three false -1
NULL '1': NULL '1' list NULL '1' three NULL '1'
NULL 1: NULL 1 list NULL 1 three NULL 1
NULL 1.0: NULL 1.0 list NULL 1.0 three NULL 1.0
NULL true: NULL true list NULL true three NULL true
NULL false: false NULL list NULL NULL three NULL NULL
NULL NULL: NULL NULL list NULL NULL three NULL NULL
NULL 0: 0 NULL list NULL NULL three NULL NULL
NULL -0.0: -0.0 NULL list NULL NULL three NULL NULL
NULL '': '' NULL list NULL NULL three NULL NULL
NULL 'abc': NULL 'abc' list NULL 'abc' three NULL 'abc'
NULL 'ABC': NULL 'ABC' list NULL 'ABC' three NULL 'ABC'
NULL NAN: NULL NAN list NULL NAN three NULL NAN
NULL INF: NULL INF list NULL INF three NULL INF
NULL []: [] NULL list NULL NULL three NULL NULL
NULL [1]: NULL [1] list NULL [1] three NULL [1]
NULL [1,2]: NULL [1,2] list NULL [1,2] three NULL [1,2]
NULL '01': NULL '01' list NULL '01' three NULL '01'
NULL '1e0': NULL '1e0' list NULL '1e0' three NULL '1e0'
NULL ' 1': NULL ' 1' list NULL ' 1' three NULL ' 1'
NULL 9223372036854775807: NULL 9223372036854775807 list NULL 9223372036854775807 three NULL 9223372036854775807
NULL 9.223372036854776E+18: NULL 9.223372036854776E+18 list NULL 9.223372036854776E+18 three NULL 9.223372036854776E+18
NULL 9007199254740993: NULL 9007199254740993 list NULL 9007199254740993 three NULL 9007199254740993
NULL 9007199254740992.0: NULL 9007199254740992.0 list NULL 9007199254740992.0 three NULL 9007199254740992.0
NULL 'nan': NULL 'nan' list NULL 'nan' three NULL 'nan'
NULL '0': NULL '0' list NULL '0' three NULL '0'
NULL {"0":1}: NULL {"0":1} list NULL {"0":1} three NULL {"0":1}
NULL {"a":1}: NULL {"a":1} list NULL {"a":1} three NULL {"a":1}
NULL {"a":0}: NULL {"a":0} list NULL {"a":0} three NULL {"a":0}
NULL -1: NULL -1 list NULL -1 three NULL -1
0 '1': 0 '1' list 0 '1' three 0 '1'
0 1: 0 1 list 0 1 three 0 1
0 1.0: 0 1.0 list 0 1.0 three 0 1.0
0 true: 0 true list 0 true three 0 true
0 false: false 0 list 0 0 three 0 0
0 NULL: NULL 0 list 0 0 three 0 0
0 0: 0 0 list 0 0 three 0 0
0 -0.0: -0.0 0 list 0 0 three 0 0
0 '': '' 0 list '' 0 three '' 0
0 'abc': 0 'abc' list 0 'abc' three 0 'abc'
0 'ABC': 0 'ABC' list 0 'ABC' three 0 'ABC'
0 NAN: NAN NAN list NAN 0 three 0 0
0 INF: 0 INF list 0 INF three 0 INF
0 []: 0 [] list 0 [] three 0 []
0 [1]: 0 [1] list 0 [1] three 0 [1]
0 [1,2]: 0 [1,2] list 0 [1,2] three 0 [1,2]
0 '01': 0 '01' list 0 '01' three 0 '01'
0 '1e0': 0 '1e0' list 0 '1e0' three 0 '1e0'
0 ' 1': 0 ' 1' list 0 ' 1' three 0 ' 1'
0 9223372036854775807: 0 9223372036854775807 list 0 9223372036854775807 three 0 9223372036854775807
0 9.223372036854776E+18: 0 9.223372036854776E+18 list 0 9.223372036854776E+18 three 0 9.223372036854776E+18
0 9007199254740993: 0 9007199254740993 list 0 9007199254740993 three 0 9007199254740993
0 9007199254740992.0: 0 9007199254740992.0 list 0 9007199254740992.0 three 0 9007199254740992.0
0 'nan': 0 'nan' list 0 'nan' three 0 'nan'
0 '0': '0' 0 list 0 0 three 0 0
0 {"0":1}: [Object of class ArrayObject could not be converted to int]0 [Object of class ArrayObject could not be converted to int]{"0":1} list [Object of class ArrayObject could not be converted to int]0 [Object of class ArrayObject could not be converted to int]{"0":1} three [Object of class ArrayObject could not be converted to int]0 [Object of class ArrayObject could not be converted to int]{"0":1}
0 {"a":1}: 0 {"a":1} list 0 {"a":1} three 0 {"a":1}
0 {"a":0}: 0 {"a":0} list 0 {"a":0} three 0 {"a":0}
0 -1: -1 0 list -1 0 three -1 0
-0.0 '1': -0.0 '1' list -0.0 '1' three -0.0 '1'
-0.0 1: -0.0 1 list -0.0 1 three -0.0 1
-0.0 1.0: -0.0 1.0 list -0.0 1.0 three -0.0 1.0
-0.0 true: -0.0 true list -0.0 true three -0.0 true
-0.0 false: false -0.0 list -0.0 -0.0 three -0.0 -0.0
-0.0 NULL: NULL -0.0 list -0.0 -0.0 three -0.0 -0.0
-0.0 0: 0 -0.0 list -0.0 -0.0 three -0.0 -0.0
-0.0 -0.0: -0.0 -0.0 list -0.0 -0.0 three -0.0 -0.0
-0.0 '': '' -0.0 list '' -0.0 three '' -0.0
-0.0 'abc': -0.0 'abc' list -0.0 'abc' three -0.0 'abc'
-0.0 'ABC': -0.0 'ABC' list -0.0 'ABC' three -0.0 'ABC'
-0.0 NAN: NAN NAN list NAN -0.0 three -0.0 -0.0
-0.0 INF: -0.0 INF list -0.0 INF three -0.0 INF
-0.0 []: -0.0 [] list -0.0 [] three -0.0 []
-0.0 [1]: -0.0 [1] list -0.0 [1] three -0.0 [1]
-0.0 [1,2]: -0.0 [1,2] list -0.0 [1,2] three -0.0 [1,2]
-0.0 '01': -0.0 '01' list -0.0 '01' three -0.0 '01'
-0.0 '1e0': -0.0 '1e0' list -0.0 '1e0' three -0.0 '1e0'
-0.0 ' 1': -0.0 ' 1' list -0.0 ' 1' three -0.0 ' 1'
-0.0 9223372036854775807: -0.0 9223372036854775807 list -0.0 9223372036854775807 three -0.0 9223372036854775807
-0.0 9.223372036854776E+18: -0.0 9.223372036854776E+18 list -0.0 9.223372036854776E+18 three -0.0 9.223372036854776E+18
-0.0 9007199254740993: -0.0 9007199254740993 list -0.0 9007199254740993 three -0.0 9007199254740993
-0.0 9007199254740992.0: -0.0 9007199254740992.0 list -0.0 9007199254740992.0 three -0.0 9007199254740992.0
-0.0 'nan': -0.0 'nan' list -0.0 'nan' three -0.0 'nan'
-0.0 '0': '0' -0.0 list -0.0 -0.0 three -0.0 -0.0
-0.0 {"0":1}: [Object of class ArrayObject could not be converted to float]-0.0 [Object of class ArrayObject could not be converted to float]{"0":1} list [Object of class ArrayObject could not be converted to float]-0.0 [Object of class ArrayObject could not be converted to float]{"0":1} three [Object of class ArrayObject could not be converted to float]-0.0 [Object of class ArrayObject could not be converted to float]{"0":1}
-0.0 {"a":1}: -0.0 {"a":1} list -0.0 {"a":1} three -0.0 {"a":1}
-0.0 {"a":0}: -0.0 {"a":0} list -0.0 {"a":0} three -0.0 {"a":0}
-0.0 -1: -1 -0.0 list -1 -0.0 three -1 -0.0
'' '1': '' '1' list '' '1' three '' '1'
'' 1: '' 1 list '' 1 three '' 1
'' 1.0: '' 1.0 list '' 1.0 three '' 1.0
'' true: '' true list '' true three '' true
'' false: false '' list '' '' three '' ''
'' NULL: NULL '' list '' '' three '' ''
'' 0: '' 0 list '' 0 three '' 0
'' -0.0: '' -0.0 list '' -0.0 three '' -0.0
'' '': '' '' list '' '' three '' ''
'' 'abc': '' 'abc' list '' 'abc' three '' 'abc'
'' 'ABC': '' 'ABC' list '' 'ABC' three '' 'ABC'
'' NAN: NAN '' list NAN '' three '' NAN
'' INF: '' INF list '' INF three '' INF
'' []: '' [] list '' [] three '' []
'' [1]: '' [1] list '' [1] three '' [1]
'' [1,2]: '' [1,2] list '' [1,2] three '' [1,2]
'' '01': '' '01' list '' '01' three '' '01'
'' '1e0': '' '1e0' list '' '1e0' three '' '1e0'
'' ' 1': '' ' 1' list '' ' 1' three '' ' 1'
'' 9223372036854775807: '' 9223372036854775807 list '' 9223372036854775807 three '' 9223372036854775807
'' 9.223372036854776E+18: '' 9.223372036854776E+18 list '' 9.223372036854776E+18 three '' 9.223372036854776E+18
'' 9007199254740993: '' 9007199254740993 list '' 9007199254740993 three '' 9007199254740993
'' 9007199254740992.0: '' 9007199254740992.0 list '' 9007199254740992.0 three '' 9007199254740992.0
'' 'nan': '' 'nan' list '' 'nan' three '' 'nan'
'' '0': '' '0' list '' '0' three '' '0'
'' {"0":1}: '' {"0":1} list '' {"0":1} three '' {"0":1}
'' {"a":1}: '' {"a":1} list '' {"a":1} three '' {"a":1}
'' {"a":0}: '' {"a":0} list '' {"a":0} three '' {"a":0}
'' -1: '' -1 list '' -1 three '' -1
'abc' '1': '1' 'abc' list '1' 'abc' three '1' 'abc'
'abc' 1: 1 'abc' list 1 'abc' three 1 'abc'
'abc' 1.0: 1.0 'abc' list 1.0 'abc' three 1.0 'abc'
'abc' true: true 'abc' list 'abc' 'abc' three 'abc' 'abc'
'abc' false: false 'abc' list false 'abc' three false 'abc'
'abc' NULL: NULL 'abc' list NULL 'abc' three NULL 'abc'
'abc' 0: 0 'abc' list 0 'abc' three 0 'abc'
'abc' -0.0: -0.0 'abc' list -0.0 'abc' three -0.0 'abc'
'abc' '': '' 'abc' list '' 'abc' three '' 'abc'
'abc' 'abc': 'abc' 'abc' list 'abc' 'abc' three 'abc' 'abc'
'abc' 'ABC': 'ABC' 'abc' list 'ABC' 'abc' three 'ABC' 'abc'
'abc' NAN: NAN 'abc' list NAN 'abc' three 'abc' NAN
'abc' INF: INF 'abc' list INF 'abc' three INF 'abc'
'abc' []: 'abc' [] list 'abc' [] three 'abc' []
'abc' [1]: 'abc' [1] list 'abc' [1] three 'abc' [1]
'abc' [1,2]: 'abc' [1,2] list 'abc' [1,2] three 'abc' [1,2]
'abc' '01': '01' 'abc' list '01' 'abc' three '01' 'abc'
'abc' '1e0': '1e0' 'abc' list '1e0' 'abc' three '1e0' 'abc'
'abc' ' 1': ' 1' 'abc' list ' 1' 'abc' three ' 1' 'abc'
'abc' 9223372036854775807: 9223372036854775807 'abc' list 9223372036854775807 'abc' three 9223372036854775807 'abc'
'abc' 9.223372036854776E+18: 9.223372036854776E+18 'abc' list 9.223372036854776E+18 'abc' three 9.223372036854776E+18 'abc'
'abc' 9007199254740993: 9007199254740993 'abc' list 9007199254740993 'abc' three 9007199254740993 'abc'
'abc' 9007199254740992.0: 9007199254740992.0 'abc' list 9007199254740992.0 'abc' three 9007199254740992.0 'abc'
'abc' 'nan': 'abc' 'nan' list 'abc' 'nan' three 'abc' 'nan'
'abc' '0': '0' 'abc' list '0' 'abc' three '0' 'abc'
'abc' {"0":1}: 'abc' {"0":1} list 'abc' {"0":1} three 'abc' {"0":1}
'abc' {"a":1}: 'abc' {"a":1} list 'abc' {"a":1} three 'abc' {"a":1}
'abc' {"a":0}: 'abc' {"a":0} list 'abc' {"a":0} three 'abc' {"a":0}
'abc' -1: -1 'abc' list -1 'abc' three -1 'abc'
'ABC' '1': '1' 'ABC' list '1' 'ABC' three '1' 'ABC'
'ABC' 1: 1 'ABC' list 1 'ABC' three 1 'ABC'
'ABC' 1.0: 1.0 'ABC' list 1.0 'ABC' three 1.0 'ABC'
'ABC' true: true 'ABC' list 'ABC' 'ABC' three 'ABC' 'ABC'
'ABC' false: false 'ABC' list false 'ABC' three false 'ABC'
'ABC' NULL: NULL 'ABC' list NULL 'ABC' three NULL 'ABC'
'ABC' 0: 0 'ABC' list 0 'ABC' three 0 'ABC'
'ABC' -0.0: -0.0 'ABC' list -0.0 'ABC' three -0.0 'ABC'
'ABC' '': '' 'ABC' list '' 'ABC' three '' 'ABC'
'ABC' 'abc': 'ABC' 'abc' list 'ABC' 'abc' three 'ABC' 'abc'
'ABC' 'ABC': 'ABC' 'ABC' list 'ABC' 'ABC' three 'ABC' 'ABC'
'ABC' NAN: NAN 'ABC' list NAN 'ABC' three 'ABC' NAN
'ABC' INF: 'ABC' INF list 'ABC' INF three 'ABC' INF
'ABC' []: 'ABC' [] list 'ABC' [] three 'ABC' []
'ABC' [1]: 'ABC' [1] list 'ABC' [1] three 'ABC' [1]
'ABC' [1,2]: 'ABC' [1,2] list 'ABC' [1,2] three 'ABC' [1,2]
'ABC' '01': '01' 'ABC' list '01' 'ABC' three '01' 'ABC'
'ABC' '1e0': '1e0' 'ABC' list '1e0' 'ABC' three '1e0' 'ABC'
'ABC' ' 1': ' 1' 'ABC' list ' 1' 'ABC' three ' 1' 'ABC'
'ABC' 9223372036854775807: 9223372036854775807 'ABC' list 9223372036854775807 'ABC' three 9223372036854775807 'ABC'
'ABC' 9.223372036854776E+18: 9.223372036854776E+18 'ABC' list 9.223372036854776E+18 'ABC' three 9.223372036854776E+18 'ABC'
'ABC' 9007199254740993: 9007199254740993 'ABC' list 9007199254740993 'ABC' three 9007199254740993 'ABC'
'ABC' 9007199254740992.0: 9007199254740992.0 'ABC' list 9007199254740992.0 'ABC' three 9007199254740992.0 'ABC'
'ABC' 'nan': 'ABC' 'nan' list 'ABC' 'nan' three 'ABC' 'nan'
'ABC' '0': '0' 'ABC' list '0' 'ABC' three '0' 'ABC'
'ABC' {"0":1}: 'ABC' {"0":1} list 'ABC' {"0":1} three 'ABC' {"0":1}
'ABC' {"a":1}: 'ABC' {"a":1} list 'ABC' {"a":1} three 'ABC' {"a":1}
'ABC' {"a":0}: 'ABC' {"a":0} list 'ABC' {"a":0} three 'ABC' {"a":0}
'ABC' -1: -1 'ABC' list -1 'ABC' three -1 'ABC'
NAN '1': '1' NAN list '1' NAN three NAN '1'
NAN 1: 1 1 list 1 NAN three NAN NAN
NAN 1.0: 1.0 1.0 list 1.0 NAN three NAN NAN
NAN true: true NAN list NAN NAN three NAN NAN
NAN false: false NAN list false NAN three false NAN
NAN NULL: NULL NAN list NULL NAN three NULL NAN
NAN 0: 0 0 list 0 NAN three NAN NAN
NAN -0.0: -0.0 -0.0 list -0.0 NAN three NAN NAN
NAN '': '' NAN list '' NAN three NAN ''
NAN 'abc': 'abc' NAN list 'abc' NAN three NAN 'abc'
NAN 'ABC': 'ABC' NAN list 'ABC' NAN three NAN 'ABC'
NAN NAN: NAN NAN list NAN NAN three NAN NAN
NAN INF: INF INF list INF NAN three NAN NAN
NAN []: NAN [] list NAN [] three NAN []
NAN [1]: NAN [1] list NAN [1] three NAN [1]
NAN [1,2]: NAN [1,2] list NAN [1,2] three NAN [1,2]
NAN '01': '01' NAN list '01' NAN three NAN '01'
NAN '1e0': '1e0' NAN list '1e0' NAN three NAN '1e0'
NAN ' 1': ' 1' NAN list ' 1' NAN three NAN ' 1'
NAN 9223372036854775807: 9223372036854775807 NAN list 9223372036854775807 NAN three NAN 9223372036854775807
NAN 9.223372036854776E+18: 9.223372036854776E+18 9.223372036854776E+18 list 9.223372036854776E+18 NAN three NAN NAN
NAN 9007199254740993: 9007199254740993 NAN list 9007199254740993 NAN three NAN 9007199254740993
NAN 9007199254740992.0: 9007199254740992.0 9007199254740992.0 list 9007199254740992.0 NAN three NAN NAN
NAN 'nan': 'nan' NAN list 'nan' NAN three NAN 'nan'
NAN '0': '0' NAN list '0' NAN three NAN '0'
NAN {"0":1}: [Object of class ArrayObject could not be converted to float]{"0":1} [Object of class ArrayObject could not be converted to float]NAN list [Object of class ArrayObject could not be converted to float]{"0":1} [Object of class ArrayObject could not be converted to float]NAN three [Object of class ArrayObject could not be converted to float]NAN [Object of class ArrayObject could not be converted to float]{"0":1}
NAN {"a":1}: NAN {"a":1} list NAN {"a":1} three NAN {"a":1}
NAN {"a":0}: NAN {"a":0} list NAN {"a":0} three NAN {"a":0}
NAN -1: -1 -1 list -1 NAN three NAN NAN
INF '1': '1' INF list '1' INF three '1' INF
INF 1: 1 INF list 1 INF three 1 INF
INF 1.0: 1.0 INF list 1.0 INF three 1.0 INF
INF true: true INF list INF INF three INF INF
INF false: false INF list false INF three false INF
INF NULL: NULL INF list NULL INF three NULL INF
INF 0: 0 INF list 0 INF three 0 INF
INF -0.0: -0.0 INF list -0.0 INF three -0.0 INF
INF '': '' INF list '' INF three '' INF
INF 'abc': INF 'abc' list INF 'abc' three INF 'abc'
INF 'ABC': 'ABC' INF list 'ABC' INF three 'ABC' INF
INF NAN: NAN NAN list NAN INF three INF INF
INF INF: INF INF list INF INF three INF INF
INF []: INF [] list INF [] three INF []
INF [1]: INF [1] list INF [1] three INF [1]
INF [1,2]: INF [1,2] list INF [1,2] three INF [1,2]
INF '01': '01' INF list '01' INF three '01' INF
INF '1e0': '1e0' INF list '1e0' INF three '1e0' INF
INF ' 1': ' 1' INF list ' 1' INF three ' 1' INF
INF 9223372036854775807: 9223372036854775807 INF list 9223372036854775807 INF three 9223372036854775807 INF
INF 9.223372036854776E+18: 9.223372036854776E+18 INF list 9.223372036854776E+18 INF three 9.223372036854776E+18 INF
INF 9007199254740993: 9007199254740993 INF list 9007199254740993 INF three 9007199254740993 INF
INF 9007199254740992.0: 9007199254740992.0 INF list 9007199254740992.0 INF three 9007199254740992.0 INF
INF 'nan': INF 'nan' list INF 'nan' three INF 'nan'
INF '0': '0' INF list '0' INF three '0' INF
INF {"0":1}: [Object of class ArrayObject could not be converted to float]{"0":1} [Object of class ArrayObject could not be converted to float]INF list [Object of class ArrayObject could not be converted to float]{"0":1} [Object of class ArrayObject could not be converted to float]INF three [Object of class ArrayObject could not be converted to float][Object of class ArrayObject could not be converted to float]{"0":1} [Object of class ArrayObject could not be converted to float][Object of class ArrayObject could not be converted to float]INF
INF {"a":1}: INF {"a":1} list INF {"a":1} three INF {"a":1}
INF {"a":0}: INF {"a":0} list INF {"a":0} three INF {"a":0}
INF -1: -1 INF list -1 INF three -1 INF
[] '1': '1' [] list '1' [] three '1' []
[] 1: 1 [] list 1 [] three 1 []
[] 1.0: 1.0 [] list 1.0 [] three 1.0 []
[] true: [] true list [] true three [] true
[] false: false [] list [] [] three [] []
[] NULL: NULL [] list [] [] three [] []
[] 0: 0 [] list 0 [] three 0 []
[] -0.0: -0.0 [] list -0.0 [] three -0.0 []
[] '': '' [] list '' [] three '' []
[] 'abc': 'abc' [] list 'abc' [] three 'abc' []
[] 'ABC': 'ABC' [] list 'ABC' [] three 'ABC' []
[] NAN: NAN [] list NAN [] three NAN []
[] INF: INF [] list INF [] three INF []
[] []: [] [] list [] [] three [] []
[] [1]: [] [1] list [] [1] three [] [1]
[] [1,2]: [] [1,2] list [] [1,2] three [] [1,2]
[] '01': '01' [] list '01' [] three '01' []
[] '1e0': '1e0' [] list '1e0' [] three '1e0' []
[] ' 1': ' 1' [] list ' 1' [] three ' 1' []
[] 9223372036854775807: 9223372036854775807 [] list 9223372036854775807 [] three 9223372036854775807 []
[] 9.223372036854776E+18: 9.223372036854776E+18 [] list 9.223372036854776E+18 [] three 9.223372036854776E+18 []
[] 9007199254740993: 9007199254740993 [] list 9007199254740993 [] three 9007199254740993 []
[] 9007199254740992.0: 9007199254740992.0 [] list 9007199254740992.0 [] three 9007199254740992.0 []
[] 'nan': 'nan' [] list 'nan' [] three 'nan' []
[] '0': '0' [] list '0' [] three '0' []
[] {"0":1}: [] {"0":1} list [] {"0":1} three [] {"0":1}
[] {"a":1}: [] {"a":1} list [] {"a":1} three [] {"a":1}
[] {"a":0}: [] {"a":0} list [] {"a":0} three [] {"a":0}
[] -1: -1 [] list -1 [] three -1 []
[1] '1': '1' [1] list '1' [1] three '1' [1]
[1] 1: 1 [1] list 1 [1] three 1 [1]
[1] 1.0: 1.0 [1] list 1.0 [1] three 1.0 [1]
[1] true: true [1] list [1] [1] three [1] [1]
[1] false: false [1] list false [1] three false [1]
[1] NULL: NULL [1] list NULL [1] three NULL [1]
[1] 0: 0 [1] list 0 [1] three 0 [1]
[1] -0.0: -0.0 [1] list -0.0 [1] three -0.0 [1]
[1] '': '' [1] list '' [1] three '' [1]
[1] 'abc': 'abc' [1] list 'abc' [1] three 'abc' [1]
[1] 'ABC': 'ABC' [1] list 'ABC' [1] three 'ABC' [1]
[1] NAN: NAN [1] list NAN [1] three NAN [1]
[1] INF: INF [1] list INF [1] three INF [1]
[1] []: [] [1] list [] [1] three [] [1]
[1] [1]: [1] [1] list [1] [1] three [1] [1]
[1] [1,2]: [1] [1,2] list [1] [1,2] three [1] [1,2]
[1] '01': '01' [1] list '01' [1] three '01' [1]
[1] '1e0': '1e0' [1] list '1e0' [1] three '1e0' [1]
[1] ' 1': ' 1' [1] list ' 1' [1] three ' 1' [1]
[1] 9223372036854775807: 9223372036854775807 [1] list 9223372036854775807 [1] three 9223372036854775807 [1]
[1] 9.223372036854776E+18: 9.223372036854776E+18 [1] list 9.223372036854776E+18 [1] three 9.223372036854776E+18 [1]
[1] 9007199254740993: 9007199254740993 [1] list 9007199254740993 [1] three 9007199254740993 [1]
[1] 9007199254740992.0: 9007199254740992.0 [1] list 9007199254740992.0 [1] three 9007199254740992.0 [1]
[1] 'nan': 'nan' [1] list 'nan' [1] three 'nan' [1]
[1] '0': '0' [1] list '0' [1] three '0' [1]
[1] {"0":1}: [1] {"0":1} list [1] {"0":1} three [1] {"0":1}
[1] {"a":1}: {"a":1} [1] list {"a":1} [1] three [1] {"a":1}
[1] {"a":0}: {"a":0} [1] list {"a":0} [1] three [1] {"a":0}
[1] -1: -1 [1] list -1 [1] three -1 [1]
[1,2] '1': '1' [1,2] list '1' [1,2] three '1' [1,2]
[1,2] 1: 1 [1,2] list 1 [1,2] three 1 [1,2]
[1,2] 1.0: 1.0 [1,2] list 1.0 [1,2] three 1.0 [1,2]
[1,2] true: true [1,2] list [1,2] [1,2] three [1,2] [1,2]
[1,2] false: false [1,2] list false [1,2] three false [1,2]
[1,2] NULL: NULL [1,2] list NULL [1,2] three NULL [1,2]
[1,2] 0: 0 [1,2] list 0 [1,2] three 0 [1,2]
[1,2] -0.0: -0.0 [1,2] list -0.0 [1,2] three -0.0 [1,2]
[1,2] '': '' [1,2] list '' [1,2] three '' [1,2]
[1,2] 'abc': 'abc' [1,2] list 'abc' [1,2] three 'abc' [1,2]
[1,2] 'ABC': 'ABC' [1,2] list 'ABC' [1,2] three 'ABC' [1,2]
[1,2] NAN: NAN [1,2] list NAN [1,2] three NAN [1,2]
[1,2] INF: INF [1,2] list INF [1,2] three INF [1,2]
[1,2] []: [] [1,2] list [] [1,2] three [] [1,2]
[1,2] [1]: [1] [1,2] list [1] [1,2] three [1] [1,2]
[1,2] [1,2]: [1,2] [1,2] list [1,2] [1,2] three [1,2] [1,2]
[1,2] '01': '01' [1,2] list '01' [1,2] three '01' [1,2]
[1,2] '1e0': '1e0' [1,2] list '1e0' [1,2] three '1e0' [1,2]
[1,2] ' 1': ' 1' [1,2] list ' 1' [1,2] three ' 1' [1,2]
[1,2] 9223372036854775807: 9223372036854775807 [1,2] list 9223372036854775807 [1,2] three 9223372036854775807 [1,2]
[1,2] 9.223372036854776E+18: 9.223372036854776E+18 [1,2] list 9.223372036854776E+18 [1,2] three 9.223372036854776E+18 [1,2]
[1,2] 9007199254740993: 9007199254740993 [1,2] list 9007199254740993 [1,2] three 9007199254740993 [1,2]
[1,2] 9007199254740992.0: 9007199254740992.0 [1,2] list 9007199254740992.0 [1,2] three 9007199254740992.0 [1,2]
[1,2] 'nan': 'nan' [1,2] list 'nan' [1,2] three 'nan' [1,2]
[1,2] '0': '0' [1,2] list '0' [1,2] three '0' [1,2]
[1,2] {"0":1}: [1,2] {"0":1} list [1,2] {"0":1} three [1,2] {"0":1}
[1,2] {"a":1}: {"a":1} [1,2] list {"a":1} [1,2] three {"a":1} [1,2]
[1,2] {"a":0}: {"a":0} [1,2] list {"a":0} [1,2] three {"a":0} [1,2]
[1,2] -1: -1 [1,2] list -1 [1,2] three -1 [1,2]
'01' '1': '1' '01' list '01' '01' three '01' '01'
'01' 1: 1 '01' list '01' '01' three '01' '01'
'01' 1.0: 1.0 '01' list '01' '01' three '01' '01'
'01' true: true '01' list '01' '01' three '01' '01'
'01' false: false '01' list false '01' three false '01'
'01' NULL: NULL '01' list NULL '01' three NULL '01'
'01' 0: 0 '01' list 0 '01' three 0 '01'
'01' -0.0: -0.0 '01' list -0.0 '01' three -0.0 '01'
'01' '': '' '01' list '' '01' three '' '01'
'01' 'abc': '01' 'abc' list '01' 'abc' three '01' 'abc'
'01' 'ABC': '01' 'ABC' list '01' 'ABC' three '01' 'ABC'
'01' NAN: NAN '01' list NAN '01' three '01' NAN
'01' INF: '01' INF list '01' INF three '01' INF
'01' []: '01' [] list '01' [] three '01' []
'01' [1]: '01' [1] list '01' [1] three '01' [1]
'01' [1,2]: '01' [1,2] list '01' [1,2] three '01' [1,2]
'01' '01': '01' '01' list '01' '01' three '01' '01'
'01' '1e0': '1e0' '01' list '01' '01' three '01' '01'
'01' ' 1': ' 1' '01' list '01' '01' three '01' '01'
'01' 9223372036854775807: '01' 9223372036854775807 list '01' 9223372036854775807 three '01' 9223372036854775807
'01' 9.223372036854776E+18: '01' 9.223372036854776E+18 list '01' 9.223372036854776E+18 three '01' 9.223372036854776E+18
'01' 9007199254740993: '01' 9007199254740993 list '01' 9007199254740993 three '01' 9007199254740993
'01' 9007199254740992.0: '01' 9007199254740992.0 list '01' 9007199254740992.0 three '01' 9007199254740992.0
'01' 'nan': '01' 'nan' list '01' 'nan' three '01' 'nan'
'01' '0': '0' '01' list '0' '01' three '0' '01'
'01' {"0":1}: '01' {"0":1} list '01' {"0":1} three '01' {"0":1}
'01' {"a":1}: '01' {"a":1} list '01' {"a":1} three '01' {"a":1}
'01' {"a":0}: '01' {"a":0} list '01' {"a":0} three '01' {"a":0}
'01' -1: -1 '01' list -1 '01' three -1 '01'
'1e0' '1': '1' '1e0' list '1e0' '1e0' three '1e0' '1e0'
'1e0' 1: 1 '1e0' list '1e0' '1e0' three '1e0' '1e0'
'1e0' 1.0: 1.0 '1e0' list '1e0' '1e0' three '1e0' '1e0'
'1e0' true: true '1e0' list '1e0' '1e0' three '1e0' '1e0'
'1e0' false: false '1e0' list false '1e0' three false '1e0'
'1e0' NULL: NULL '1e0' list NULL '1e0' three NULL '1e0'
'1e0' 0: 0 '1e0' list 0 '1e0' three 0 '1e0'
'1e0' -0.0: -0.0 '1e0' list -0.0 '1e0' three -0.0 '1e0'
'1e0' '': '' '1e0' list '' '1e0' three '' '1e0'
'1e0' 'abc': '1e0' 'abc' list '1e0' 'abc' three '1e0' 'abc'
'1e0' 'ABC': '1e0' 'ABC' list '1e0' 'ABC' three '1e0' 'ABC'
'1e0' NAN: NAN '1e0' list NAN '1e0' three '1e0' NAN
'1e0' INF: '1e0' INF list '1e0' INF three '1e0' INF
'1e0' []: '1e0' [] list '1e0' [] three '1e0' []
'1e0' [1]: '1e0' [1] list '1e0' [1] three '1e0' [1]
'1e0' [1,2]: '1e0' [1,2] list '1e0' [1,2] three '1e0' [1,2]
'1e0' '01': '01' '1e0' list '1e0' '1e0' three '1e0' '1e0'
'1e0' '1e0': '1e0' '1e0' list '1e0' '1e0' three '1e0' '1e0'
'1e0' ' 1': ' 1' '1e0' list '1e0' '1e0' three '1e0' '1e0'
'1e0' 9223372036854775807: '1e0' 9223372036854775807 list '1e0' 9223372036854775807 three '1e0' 9223372036854775807
'1e0' 9.223372036854776E+18: '1e0' 9.223372036854776E+18 list '1e0' 9.223372036854776E+18 three '1e0' 9.223372036854776E+18
'1e0' 9007199254740993: '1e0' 9007199254740993 list '1e0' 9007199254740993 three '1e0' 9007199254740993
'1e0' 9007199254740992.0: '1e0' 9007199254740992.0 list '1e0' 9007199254740992.0 three '1e0' 9007199254740992.0
'1e0' 'nan': '1e0' 'nan' list '1e0' 'nan' three '1e0' 'nan'
'1e0' '0': '0' '1e0' list '0' '1e0' three '0' '1e0'
'1e0' {"0":1}: '1e0' {"0":1} list '1e0' {"0":1} three '1e0' {"0":1}
'1e0' {"a":1}: '1e0' {"a":1} list '1e0' {"a":1} three '1e0' {"a":1}
'1e0' {"a":0}: '1e0' {"a":0} list '1e0' {"a":0} three '1e0' {"a":0}
'1e0' -1: -1 '1e0' list -1 '1e0' three -1 '1e0'
' 1' '1': '1' ' 1' list ' 1' ' 1' three ' 1' ' 1'
' 1' 1: 1 ' 1' list ' 1' ' 1' three ' 1' ' 1'
' 1' 1.0: 1.0 ' 1' list ' 1' ' 1' three ' 1' ' 1'
' 1' true: true ' 1' list ' 1' ' 1' three ' 1' ' 1'
' 1' false: false ' 1' list false ' 1' three false ' 1'
' 1' NULL: NULL ' 1' list NULL ' 1' three NULL ' 1'
' 1' 0: 0 ' 1' list 0 ' 1' three 0 ' 1'
' 1' -0.0: -0.0 ' 1' list -0.0 ' 1' three -0.0 ' 1'
' 1' '': '' ' 1' list '' ' 1' three '' ' 1'
' 1' 'abc': ' 1' 'abc' list ' 1' 'abc' three ' 1' 'abc'
' 1' 'ABC': ' 1' 'ABC' list ' 1' 'ABC' three ' 1' 'ABC'
' 1' NAN: NAN ' 1' list NAN ' 1' three ' 1' NAN
' 1' INF: ' 1' INF list ' 1' INF three ' 1' INF
' 1' []: ' 1' [] list ' 1' [] three ' 1' []
' 1' [1]: ' 1' [1] list ' 1' [1] three ' 1' [1]
' 1' [1,2]: ' 1' [1,2] list ' 1' [1,2] three ' 1' [1,2]
' 1' '01': '01' ' 1' list ' 1' ' 1' three ' 1' ' 1'
' 1' '1e0': '1e0' ' 1' list ' 1' ' 1' three ' 1' ' 1'
' 1' ' 1': ' 1' ' 1' list ' 1' ' 1' three ' 1' ' 1'
' 1' 9223372036854775807: ' 1' 9223372036854775807 list ' 1' 9223372036854775807 three ' 1' 9223372036854775807
' 1' 9.223372036854776E+18: ' 1' 9.223372036854776E+18 list ' 1' 9.223372036854776E+18 three ' 1' 9.223372036854776E+18
' 1' 9007199254740993: ' 1' 9007199254740993 list ' 1' 9007199254740993 three ' 1' 9007199254740993
' 1' 9007199254740992.0: ' 1' 9007199254740992.0 list ' 1' 9007199254740992.0 three ' 1' 9007199254740992.0
' 1' 'nan': ' 1' 'nan' list ' 1' 'nan' three ' 1' 'nan'
' 1' '0': '0' ' 1' list '0' ' 1' three '0' ' 1'
' 1' {"0":1}: ' 1' {"0":1} list ' 1' {"0":1} three ' 1' {"0":1}
' 1' {"a":1}: ' 1' {"a":1} list ' 1' {"a":1} three ' 1' {"a":1}
' 1' {"a":0}: ' 1' {"a":0} list ' 1' {"a":0} three ' 1' {"a":0}
' 1' -1: -1 ' 1' list -1 ' 1' three -1 ' 1'
9223372036854775807 '1': '1' 9223372036854775807 list '1' 9223372036854775807 three '1' 9223372036854775807
9223372036854775807 1: 1 9223372036854775807 list 1 9223372036854775807 three 1 9223372036854775807
9223372036854775807 1.0: 1.0 9223372036854775807 list 1.0 9223372036854775807 three 1.0 9223372036854775807
9223372036854775807 true: true 9223372036854775807 list 9223372036854775807 9223372036854775807 three 9223372036854775807 9223372036854775807
9223372036854775807 false: false 9223372036854775807 list false 9223372036854775807 three false 9223372036854775807
9223372036854775807 NULL: NULL 9223372036854775807 list NULL 9223372036854775807 three NULL 9223372036854775807
9223372036854775807 0: 0 9223372036854775807 list 0 9223372036854775807 three 0 9223372036854775807
9223372036854775807 -0.0: -0.0 9223372036854775807 list -0.0 9223372036854775807 three -0.0 9223372036854775807
9223372036854775807 '': '' 9223372036854775807 list '' 9223372036854775807 three '' 9223372036854775807
9223372036854775807 'abc': 9223372036854775807 'abc' list 9223372036854775807 'abc' three 9223372036854775807 'abc'
9223372036854775807 'ABC': 9223372036854775807 'ABC' list 9223372036854775807 'ABC' three 9223372036854775807 'ABC'
9223372036854775807 NAN: NAN 9223372036854775807 list NAN 9223372036854775807 three 9223372036854775807 NAN
9223372036854775807 INF: 9223372036854775807 INF list 9223372036854775807 INF three 9223372036854775807 INF
9223372036854775807 []: 9223372036854775807 [] list 9223372036854775807 [] three 9223372036854775807 []
9223372036854775807 [1]: 9223372036854775807 [1] list 9223372036854775807 [1] three 9223372036854775807 [1]
9223372036854775807 [1,2]: 9223372036854775807 [1,2] list 9223372036854775807 [1,2] three 9223372036854775807 [1,2]
9223372036854775807 '01': '01' 9223372036854775807 list '01' 9223372036854775807 three '01' 9223372036854775807
9223372036854775807 '1e0': '1e0' 9223372036854775807 list '1e0' 9223372036854775807 three '1e0' 9223372036854775807
9223372036854775807 ' 1': ' 1' 9223372036854775807 list ' 1' 9223372036854775807 three ' 1' 9223372036854775807
9223372036854775807 9223372036854775807: 9223372036854775807 9223372036854775807 list 9223372036854775807 9223372036854775807 three 9223372036854775807 9223372036854775807
9223372036854775807 9.223372036854776E+18: 9.223372036854776E+18 9223372036854775807 list 9223372036854775807 9223372036854775807 three 9223372036854775807 9223372036854775807
9223372036854775807 9007199254740993: 9007199254740993 9223372036854775807 list 9007199254740993 9223372036854775807 three 9007199254740993 9223372036854775807
9223372036854775807 9007199254740992.0: 9007199254740992.0 9223372036854775807 list 9007199254740992.0 9223372036854775807 three 9007199254740992.0 9223372036854775807
9223372036854775807 'nan': 9223372036854775807 'nan' list 9223372036854775807 'nan' three 9223372036854775807 'nan'
9223372036854775807 '0': '0' 9223372036854775807 list '0' 9223372036854775807 three '0' 9223372036854775807
9223372036854775807 {"0":1}: [Object of class ArrayObject could not be converted to int]{"0":1} [Object of class ArrayObject could not be converted to int]9223372036854775807 list [Object of class ArrayObject could not be converted to int]{"0":1} [Object of class ArrayObject could not be converted to int]9223372036854775807 three [Object of class ArrayObject could not be converted to int][Object of class ArrayObject could not be converted to int]{"0":1} [Object of class ArrayObject could not be converted to int][Object of class ArrayObject could not be converted to int]9223372036854775807
9223372036854775807 {"a":1}: 9223372036854775807 {"a":1} list 9223372036854775807 {"a":1} three 9223372036854775807 {"a":1}
9223372036854775807 {"a":0}: 9223372036854775807 {"a":0} list 9223372036854775807 {"a":0} three 9223372036854775807 {"a":0}
9223372036854775807 -1: -1 9223372036854775807 list -1 9223372036854775807 three -1 9223372036854775807
9.223372036854776E+18 '1': '1' 9.223372036854776E+18 list '1' 9.223372036854776E+18 three '1' 9.223372036854776E+18
9.223372036854776E+18 1: 1 9.223372036854776E+18 list 1 9.223372036854776E+18 three 1 9.223372036854776E+18
9.223372036854776E+18 1.0: 1.0 9.223372036854776E+18 list 1.0 9.223372036854776E+18 three 1.0 9.223372036854776E+18
9.223372036854776E+18 true: true 9.223372036854776E+18 list 9.223372036854776E+18 9.223372036854776E+18 three 9.223372036854776E+18 9.223372036854776E+18
9.223372036854776E+18 false: false 9.223372036854776E+18 list false 9.223372036854776E+18 three false 9.223372036854776E+18
9.223372036854776E+18 NULL: NULL 9.223372036854776E+18 list NULL 9.223372036854776E+18 three NULL 9.223372036854776E+18
9.223372036854776E+18 0: 0 9.223372036854776E+18 list 0 9.223372036854776E+18 three 0 9.223372036854776E+18
9.223372036854776E+18 -0.0: -0.0 9.223372036854776E+18 list -0.0 9.223372036854776E+18 three -0.0 9.223372036854776E+18
9.223372036854776E+18 '': '' 9.223372036854776E+18 list '' 9.223372036854776E+18 three '' 9.223372036854776E+18
9.223372036854776E+18 'abc': 9.223372036854776E+18 'abc' list 9.223372036854776E+18 'abc' three 9.223372036854776E+18 'abc'
9.223372036854776E+18 'ABC': 9.223372036854776E+18 'ABC' list 9.223372036854776E+18 'ABC' three 9.223372036854776E+18 'ABC'
9.223372036854776E+18 NAN: NAN NAN list NAN 9.223372036854776E+18 three 9.223372036854776E+18 9.223372036854776E+18
9.223372036854776E+18 INF: 9.223372036854776E+18 INF list 9.223372036854776E+18 INF three 9.223372036854776E+18 INF
9.223372036854776E+18 []: 9.223372036854776E+18 [] list 9.223372036854776E+18 [] three 9.223372036854776E+18 []
9.223372036854776E+18 [1]: 9.223372036854776E+18 [1] list 9.223372036854776E+18 [1] three 9.223372036854776E+18 [1]
9.223372036854776E+18 [1,2]: 9.223372036854776E+18 [1,2] list 9.223372036854776E+18 [1,2] three 9.223372036854776E+18 [1,2]
9.223372036854776E+18 '01': '01' 9.223372036854776E+18 list '01' 9.223372036854776E+18 three '01' 9.223372036854776E+18
9.223372036854776E+18 '1e0': '1e0' 9.223372036854776E+18 list '1e0' 9.223372036854776E+18 three '1e0' 9.223372036854776E+18
9.223372036854776E+18 ' 1': ' 1' 9.223372036854776E+18 list ' 1' 9.223372036854776E+18 three ' 1' 9.223372036854776E+18
9.223372036854776E+18 9223372036854775807: 9223372036854775807 9.223372036854776E+18 list 9.223372036854776E+18 9.223372036854776E+18 three 9.223372036854776E+18 9.223372036854776E+18
9.223372036854776E+18 9.223372036854776E+18: 9.223372036854776E+18 9.223372036854776E+18 list 9.223372036854776E+18 9.223372036854776E+18 three 9.223372036854776E+18 9.223372036854776E+18
9.223372036854776E+18 9007199254740993: 9007199254740993 9.223372036854776E+18 list 9007199254740993 9.223372036854776E+18 three 9007199254740993 9.223372036854776E+18
9.223372036854776E+18 9007199254740992.0: 9007199254740992.0 9.223372036854776E+18 list 9007199254740992.0 9.223372036854776E+18 three 9007199254740992.0 9.223372036854776E+18
9.223372036854776E+18 'nan': 9.223372036854776E+18 'nan' list 9.223372036854776E+18 'nan' three 9.223372036854776E+18 'nan'
9.223372036854776E+18 '0': '0' 9.223372036854776E+18 list '0' 9.223372036854776E+18 three '0' 9.223372036854776E+18
9.223372036854776E+18 {"0":1}: [Object of class ArrayObject could not be converted to float]{"0":1} [Object of class ArrayObject could not be converted to float]9.223372036854776E+18 list [Object of class ArrayObject could not be converted to float]{"0":1} [Object of class ArrayObject could not be converted to float]9.223372036854776E+18 three [Object of class ArrayObject could not be converted to float][Object of class ArrayObject could not be converted to float]{"0":1} [Object of class ArrayObject could not be converted to float][Object of class ArrayObject could not be converted to float]9.223372036854776E+18
9.223372036854776E+18 {"a":1}: 9.223372036854776E+18 {"a":1} list 9.223372036854776E+18 {"a":1} three 9.223372036854776E+18 {"a":1}
9.223372036854776E+18 {"a":0}: 9.223372036854776E+18 {"a":0} list 9.223372036854776E+18 {"a":0} three 9.223372036854776E+18 {"a":0}
9.223372036854776E+18 -1: -1 9.223372036854776E+18 list -1 9.223372036854776E+18 three -1 9.223372036854776E+18
9007199254740993 '1': '1' 9007199254740993 list '1' 9007199254740993 three '1' 9007199254740993
9007199254740993 1: 1 9007199254740993 list 1 9007199254740993 three 1 9007199254740993
9007199254740993 1.0: 1.0 9007199254740993 list 1.0 9007199254740993 three 1.0 9007199254740993
9007199254740993 true: true 9007199254740993 list 9007199254740993 9007199254740993 three 9007199254740993 9007199254740993
9007199254740993 false: false 9007199254740993 list false 9007199254740993 three false 9007199254740993
9007199254740993 NULL: NULL 9007199254740993 list NULL 9007199254740993 three NULL 9007199254740993
9007199254740993 0: 0 9007199254740993 list 0 9007199254740993 three 0 9007199254740993
9007199254740993 -0.0: -0.0 9007199254740993 list -0.0 9007199254740993 three -0.0 9007199254740993
9007199254740993 '': '' 9007199254740993 list '' 9007199254740993 three '' 9007199254740993
9007199254740993 'abc': 9007199254740993 'abc' list 9007199254740993 'abc' three 9007199254740993 'abc'
9007199254740993 'ABC': 9007199254740993 'ABC' list 9007199254740993 'ABC' three 9007199254740993 'ABC'
9007199254740993 NAN: NAN 9007199254740993 list NAN 9007199254740993 three 9007199254740993 NAN
9007199254740993 INF: 9007199254740993 INF list 9007199254740993 INF three 9007199254740993 INF
9007199254740993 []: 9007199254740993 [] list 9007199254740993 [] three 9007199254740993 []
9007199254740993 [1]: 9007199254740993 [1] list 9007199254740993 [1] three 9007199254740993 [1]
9007199254740993 [1,2]: 9007199254740993 [1,2] list 9007199254740993 [1,2] three 9007199254740993 [1,2]
9007199254740993 '01': '01' 9007199254740993 list '01' 9007199254740993 three '01' 9007199254740993
9007199254740993 '1e0': '1e0' 9007199254740993 list '1e0' 9007199254740993 three '1e0' 9007199254740993
9007199254740993 ' 1': ' 1' 9007199254740993 list ' 1' 9007199254740993 three ' 1' 9007199254740993
9007199254740993 9223372036854775807: 9007199254740993 9223372036854775807 list 9007199254740993 9223372036854775807 three 9007199254740993 9223372036854775807
9007199254740993 9.223372036854776E+18: 9007199254740993 9.223372036854776E+18 list 9007199254740993 9.223372036854776E+18 three 9007199254740993 9.223372036854776E+18
9007199254740993 9007199254740993: 9007199254740993 9007199254740993 list 9007199254740993 9007199254740993 three 9007199254740993 9007199254740993
9007199254740993 9007199254740992.0: 9007199254740992.0 9007199254740993 list 9007199254740993 9007199254740993 three 9007199254740993 9007199254740993
9007199254740993 'nan': 9007199254740993 'nan' list 9007199254740993 'nan' three 9007199254740993 'nan'
9007199254740993 '0': '0' 9007199254740993 list '0' 9007199254740993 three '0' 9007199254740993
9007199254740993 {"0":1}: [Object of class ArrayObject could not be converted to int]{"0":1} [Object of class ArrayObject could not be converted to int]9007199254740993 list [Object of class ArrayObject could not be converted to int]{"0":1} [Object of class ArrayObject could not be converted to int]9007199254740993 three [Object of class ArrayObject could not be converted to int][Object of class ArrayObject could not be converted to int]{"0":1} [Object of class ArrayObject could not be converted to int][Object of class ArrayObject could not be converted to int]9007199254740993
9007199254740993 {"a":1}: 9007199254740993 {"a":1} list 9007199254740993 {"a":1} three 9007199254740993 {"a":1}
9007199254740993 {"a":0}: 9007199254740993 {"a":0} list 9007199254740993 {"a":0} three 9007199254740993 {"a":0}
9007199254740993 -1: -1 9007199254740993 list -1 9007199254740993 three -1 9007199254740993
9007199254740992.0 '1': '1' 9007199254740992.0 list '1' 9007199254740992.0 three '1' 9007199254740992.0
9007199254740992.0 1: 1 9007199254740992.0 list 1 9007199254740992.0 three 1 9007199254740992.0
9007199254740992.0 1.0: 1.0 9007199254740992.0 list 1.0 9007199254740992.0 three 1.0 9007199254740992.0
9007199254740992.0 true: true 9007199254740992.0 list 9007199254740992.0 9007199254740992.0 three 9007199254740992.0 9007199254740992.0
9007199254740992.0 false: false 9007199254740992.0 list false 9007199254740992.0 three false 9007199254740992.0
9007199254740992.0 NULL: NULL 9007199254740992.0 list NULL 9007199254740992.0 three NULL 9007199254740992.0
9007199254740992.0 0: 0 9007199254740992.0 list 0 9007199254740992.0 three 0 9007199254740992.0
9007199254740992.0 -0.0: -0.0 9007199254740992.0 list -0.0 9007199254740992.0 three -0.0 9007199254740992.0
9007199254740992.0 '': '' 9007199254740992.0 list '' 9007199254740992.0 three '' 9007199254740992.0
9007199254740992.0 'abc': 9007199254740992.0 'abc' list 9007199254740992.0 'abc' three 9007199254740992.0 'abc'
9007199254740992.0 'ABC': 9007199254740992.0 'ABC' list 9007199254740992.0 'ABC' three 9007199254740992.0 'ABC'
9007199254740992.0 NAN: NAN NAN list NAN 9007199254740992.0 three 9007199254740992.0 9007199254740992.0
9007199254740992.0 INF: 9007199254740992.0 INF list 9007199254740992.0 INF three 9007199254740992.0 INF
9007199254740992.0 []: 9007199254740992.0 [] list 9007199254740992.0 [] three 9007199254740992.0 []
9007199254740992.0 [1]: 9007199254740992.0 [1] list 9007199254740992.0 [1] three 9007199254740992.0 [1]
9007199254740992.0 [1,2]: 9007199254740992.0 [1,2] list 9007199254740992.0 [1,2] three 9007199254740992.0 [1,2]
9007199254740992.0 '01': '01' 9007199254740992.0 list '01' 9007199254740992.0 three '01' 9007199254740992.0
9007199254740992.0 '1e0': '1e0' 9007199254740992.0 list '1e0' 9007199254740992.0 three '1e0' 9007199254740992.0
9007199254740992.0 ' 1': ' 1' 9007199254740992.0 list ' 1' 9007199254740992.0 three ' 1' 9007199254740992.0
9007199254740992.0 9223372036854775807: 9007199254740992.0 9223372036854775807 list 9007199254740992.0 9223372036854775807 three 9007199254740992.0 9223372036854775807
9007199254740992.0 9.223372036854776E+18: 9007199254740992.0 9.223372036854776E+18 list 9007199254740992.0 9.223372036854776E+18 three 9007199254740992.0 9.223372036854776E+18
9007199254740992.0 9007199254740993: 9007199254740993 9007199254740992.0 list 9007199254740992.0 9007199254740992.0 three 9007199254740992.0 9007199254740992.0
9007199254740992.0 9007199254740992.0: 9007199254740992.0 9007199254740992.0 list 9007199254740992.0 9007199254740992.0 three 9007199254740992.0 9007199254740992.0
9007199254740992.0 'nan': 9007199254740992.0 'nan' list 9007199254740992.0 'nan' three 9007199254740992.0 'nan'
9007199254740992.0 '0': '0' 9007199254740992.0 list '0' 9007199254740992.0 three '0' 9007199254740992.0
9007199254740992.0 {"0":1}: [Object of class ArrayObject could not be converted to float]{"0":1} [Object of class ArrayObject could not be converted to float]9007199254740992.0 list [Object of class ArrayObject could not be converted to float]{"0":1} [Object of class ArrayObject could not be converted to float]9007199254740992.0 three [Object of class ArrayObject could not be converted to float][Object of class ArrayObject could not be converted to float]{"0":1} [Object of class ArrayObject could not be converted to float][Object of class ArrayObject could not be converted to float]9007199254740992.0
9007199254740992.0 {"a":1}: 9007199254740992.0 {"a":1} list 9007199254740992.0 {"a":1} three 9007199254740992.0 {"a":1}
9007199254740992.0 {"a":0}: 9007199254740992.0 {"a":0} list 9007199254740992.0 {"a":0} three 9007199254740992.0 {"a":0}
9007199254740992.0 -1: -1 9007199254740992.0 list -1 9007199254740992.0 three -1 9007199254740992.0
'nan' '1': '1' 'nan' list '1' 'nan' three '1' 'nan'
'nan' 1: 1 'nan' list 1 'nan' three 1 'nan'
'nan' 1.0: 1.0 'nan' list 1.0 'nan' three 1.0 'nan'
'nan' true: true 'nan' list 'nan' 'nan' three 'nan' 'nan'
'nan' false: false 'nan' list false 'nan' three false 'nan'
'nan' NULL: NULL 'nan' list NULL 'nan' three NULL 'nan'
'nan' 0: 0 'nan' list 0 'nan' three 0 'nan'
'nan' -0.0: -0.0 'nan' list -0.0 'nan' three -0.0 'nan'
'nan' '': '' 'nan' list '' 'nan' three '' 'nan'
'nan' 'abc': 'abc' 'nan' list 'abc' 'nan' three 'abc' 'nan'
'nan' 'ABC': 'ABC' 'nan' list 'ABC' 'nan' three 'ABC' 'nan'
'nan' NAN: NAN 'nan' list NAN 'nan' three 'nan' NAN
'nan' INF: INF 'nan' list INF 'nan' three INF 'nan'
'nan' []: 'nan' [] list 'nan' [] three 'nan' []
'nan' [1]: 'nan' [1] list 'nan' [1] three 'nan' [1]
'nan' [1,2]: 'nan' [1,2] list 'nan' [1,2] three 'nan' [1,2]
'nan' '01': '01' 'nan' list '01' 'nan' three '01' 'nan'
'nan' '1e0': '1e0' 'nan' list '1e0' 'nan' three '1e0' 'nan'
'nan' ' 1': ' 1' 'nan' list ' 1' 'nan' three ' 1' 'nan'
'nan' 9223372036854775807: 9223372036854775807 'nan' list 9223372036854775807 'nan' three 9223372036854775807 'nan'
'nan' 9.223372036854776E+18: 9.223372036854776E+18 'nan' list 9.223372036854776E+18 'nan' three 9.223372036854776E+18 'nan'
'nan' 9007199254740993: 9007199254740993 'nan' list 9007199254740993 'nan' three 9007199254740993 'nan'
'nan' 9007199254740992.0: 9007199254740992.0 'nan' list 9007199254740992.0 'nan' three 9007199254740992.0 'nan'
'nan' 'nan': 'nan' 'nan' list 'nan' 'nan' three 'nan' 'nan'
'nan' '0': '0' 'nan' list '0' 'nan' three '0' 'nan'
'nan' {"0":1}: 'nan' {"0":1} list 'nan' {"0":1} three 'nan' {"0":1}
'nan' {"a":1}: 'nan' {"a":1} list 'nan' {"a":1} three 'nan' {"a":1}
'nan' {"a":0}: 'nan' {"a":0} list 'nan' {"a":0} three 'nan' {"a":0}
'nan' -1: -1 'nan' list -1 'nan' three -1 'nan'
'0' '1': '0' '1' list '0' '1' three '0' '1'
'0' 1: '0' 1 list '0' 1 three '0' 1
'0' 1.0: '0' 1.0 list '0' 1.0 three '0' 1.0
'0' true: '0' true list '0' true three '0' true
'0' false: false '0' list '0' '0' three '0' '0'
'0' NULL: NULL '0' list NULL '0' three NULL '0'
'0' 0: 0 '0' list '0' '0' three '0' '0'
'0' -0.0: -0.0 '0' list '0' '0' three '0' '0'
'0' '': '' '0' list '' '0' three '' '0'
'0' 'abc': '0' 'abc' list '0' 'abc' three '0' 'abc'
'0' 'ABC': '0' 'ABC' list '0' 'ABC' three '0' 'ABC'
'0' NAN: NAN '0' list NAN '0' three '0' NAN
'0' INF: '0' INF list '0' INF three '0' INF
'0' []: '0' [] list '0' [] three '0' []
'0' [1]: '0' [1] list '0' [1] three '0' [1]
'0' [1,2]: '0' [1,2] list '0' [1,2] three '0' [1,2]
'0' '01': '0' '01' list '0' '01' three '0' '01'
'0' '1e0': '0' '1e0' list '0' '1e0' three '0' '1e0'
'0' ' 1': '0' ' 1' list '0' ' 1' three '0' ' 1'
'0' 9223372036854775807: '0' 9223372036854775807 list '0' 9223372036854775807 three '0' 9223372036854775807
'0' 9.223372036854776E+18: '0' 9.223372036854776E+18 list '0' 9.223372036854776E+18 three '0' 9.223372036854776E+18
'0' 9007199254740993: '0' 9007199254740993 list '0' 9007199254740993 three '0' 9007199254740993
'0' 9007199254740992.0: '0' 9007199254740992.0 list '0' 9007199254740992.0 three '0' 9007199254740992.0
'0' 'nan': '0' 'nan' list '0' 'nan' three '0' 'nan'
'0' '0': '0' '0' list '0' '0' three '0' '0'
'0' {"0":1}: '0' {"0":1} list '0' {"0":1} three '0' {"0":1}
'0' {"a":1}: '0' {"a":1} list '0' {"a":1} three '0' {"a":1}
'0' {"a":0}: '0' {"a":0} list '0' {"a":0} three '0' {"a":0}
'0' -1: -1 '0' list -1 '0' three -1 '0'
{"0":1} '1': '1' {"0":1} list '1' {"0":1} three '1' {"0":1}
{"0":1} 1: [Object of class ArrayObject could not be converted to int]1 [Object of class ArrayObject could not be converted to int]{"0":1} list [Object of class ArrayObject could not be converted to int]{"0":1} [Object of class ArrayObject could not be converted to int]{"0":1} three [Object of class ArrayObject could not be converted to int]{"0":1} [Object of class ArrayObject could not be converted to int][Object of class ArrayObject could not be converted to int]{"0":1}
{"0":1} 1.0: [Object of class ArrayObject could not be converted to float]1.0 [Object of class ArrayObject could not be converted to float]{"0":1} list [Object of class ArrayObject could not be converted to float]{"0":1} [Object of class ArrayObject could not be converted to float]{"0":1} three [Object of class ArrayObject could not be converted to float]{"0":1} [Object of class ArrayObject could not be converted to float][Object of class ArrayObject could not be converted to float]{"0":1}
{"0":1} true: true {"0":1} list {"0":1} {"0":1} three {"0":1} {"0":1}
{"0":1} false: false {"0":1} list false {"0":1} three false {"0":1}
{"0":1} NULL: NULL {"0":1} list NULL {"0":1} three NULL {"0":1}
{"0":1} 0: [Object of class ArrayObject could not be converted to int]0 [Object of class ArrayObject could not be converted to int]{"0":1} list [Object of class ArrayObject could not be converted to int]0 [Object of class ArrayObject could not be converted to int]{"0":1} three [Object of class ArrayObject could not be converted to int][Object of class ArrayObject could not be converted to int]0 [Object of class ArrayObject could not be converted to int][Object of class ArrayObject could not be converted to int]{"0":1}
{"0":1} -0.0: [Object of class ArrayObject could not be converted to float]-0.0 [Object of class ArrayObject could not be converted to float]{"0":1} list [Object of class ArrayObject could not be converted to float]-0.0 [Object of class ArrayObject could not be converted to float]{"0":1} three [Object of class ArrayObject could not be converted to float][Object of class ArrayObject could not be converted to float]-0.0 [Object of class ArrayObject could not be converted to float][Object of class ArrayObject could not be converted to float]{"0":1}
{"0":1} '': '' {"0":1} list '' {"0":1} three '' {"0":1}
{"0":1} 'abc': 'abc' {"0":1} list 'abc' {"0":1} three 'abc' {"0":1}
{"0":1} 'ABC': 'ABC' {"0":1} list 'ABC' {"0":1} three 'ABC' {"0":1}
{"0":1} NAN: [Object of class ArrayObject could not be converted to float]NAN [Object of class ArrayObject could not be converted to float]{"0":1} list [Object of class ArrayObject could not be converted to float]NAN [Object of class ArrayObject could not be converted to float]{"0":1} three [Object of class ArrayObject could not be converted to float]{"0":1} [Object of class ArrayObject could not be converted to float]NAN
{"0":1} INF: [Object of class ArrayObject could not be converted to float]{"0":1} [Object of class ArrayObject could not be converted to float]INF list [Object of class ArrayObject could not be converted to float]{"0":1} [Object of class ArrayObject could not be converted to float]INF three [Object of class ArrayObject could not be converted to float]{"0":1} [Object of class ArrayObject could not be converted to float]INF
{"0":1} []: [] {"0":1} list [] {"0":1} three [] {"0":1}
{"0":1} [1]: [1] {"0":1} list [1] {"0":1} three [1] {"0":1}
{"0":1} [1,2]: [1,2] {"0":1} list [1,2] {"0":1} three [1,2] {"0":1}
{"0":1} '01': '01' {"0":1} list '01' {"0":1} three '01' {"0":1}
{"0":1} '1e0': '1e0' {"0":1} list '1e0' {"0":1} three '1e0' {"0":1}
{"0":1} ' 1': ' 1' {"0":1} list ' 1' {"0":1} three ' 1' {"0":1}
{"0":1} 9223372036854775807: [Object of class ArrayObject could not be converted to int]{"0":1} [Object of class ArrayObject could not be converted to int]9223372036854775807 list [Object of class ArrayObject could not be converted to int]{"0":1} [Object of class ArrayObject could not be converted to int]9223372036854775807 three [Object of class ArrayObject could not be converted to int]{"0":1} [Object of class ArrayObject could not be converted to int]9223372036854775807
{"0":1} 9.223372036854776E+18: [Object of class ArrayObject could not be converted to float]{"0":1} [Object of class ArrayObject could not be converted to float]9.223372036854776E+18 list [Object of class ArrayObject could not be converted to float]{"0":1} [Object of class ArrayObject could not be converted to float]9.223372036854776E+18 three [Object of class ArrayObject could not be converted to float]{"0":1} [Object of class ArrayObject could not be converted to float]9.223372036854776E+18
{"0":1} 9007199254740993: [Object of class ArrayObject could not be converted to int]{"0":1} [Object of class ArrayObject could not be converted to int]9007199254740993 list [Object of class ArrayObject could not be converted to int]{"0":1} [Object of class ArrayObject could not be converted to int]9007199254740993 three [Object of class ArrayObject could not be converted to int]{"0":1} [Object of class ArrayObject could not be converted to int]9007199254740993
{"0":1} 9007199254740992.0: [Object of class ArrayObject could not be converted to float]{"0":1} [Object of class ArrayObject could not be converted to float]9007199254740992.0 list [Object of class ArrayObject could not be converted to float]{"0":1} [Object of class ArrayObject could not be converted to float]9007199254740992.0 three [Object of class ArrayObject could not be converted to float]{"0":1} [Object of class ArrayObject could not be converted to float]9007199254740992.0
{"0":1} 'nan': 'nan' {"0":1} list 'nan' {"0":1} three 'nan' {"0":1}
{"0":1} '0': '0' {"0":1} list '0' {"0":1} three '0' {"0":1}
{"0":1} {"0":1}: {"0":1} {"0":1} list {"0":1} {"0":1} three {"0":1} {"0":1}
{"0":1} {"a":1}: {"a":1} {"0":1} list {"a":1} {"0":1} three {"a":1} {"0":1}
{"0":1} {"a":0}: {"a":0} {"0":1} list {"a":0} {"0":1} three {"a":0} {"0":1}
{"0":1} -1: [Object of class ArrayObject could not be converted to int]-1 [Object of class ArrayObject could not be converted to int]{"0":1} list [Object of class ArrayObject could not be converted to int]-1 [Object of class ArrayObject could not be converted to int]{"0":1} three [Object of class ArrayObject could not be converted to int][Object of class ArrayObject could not be converted to int]-1 [Object of class ArrayObject could not be converted to int][Object of class ArrayObject could not be converted to int]{"0":1}
{"a":1} '1': '1' {"a":1} list '1' {"a":1} three '1' {"a":1}
{"a":1} 1: 1 {"a":1} list 1 {"a":1} three 1 {"a":1}
{"a":1} 1.0: 1.0 {"a":1} list 1.0 {"a":1} three 1.0 {"a":1}
{"a":1} true: true {"a":1} list {"a":1} {"a":1} three {"a":1} {"a":1}
{"a":1} false: false {"a":1} list false {"a":1} three false {"a":1}
{"a":1} NULL: NULL {"a":1} list NULL {"a":1} three NULL {"a":1}
{"a":1} 0: 0 {"a":1} list 0 {"a":1} three 0 {"a":1}
{"a":1} -0.0: -0.0 {"a":1} list -0.0 {"a":1} three -0.0 {"a":1}
{"a":1} '': '' {"a":1} list '' {"a":1} three '' {"a":1}
{"a":1} 'abc': 'abc' {"a":1} list 'abc' {"a":1} three 'abc' {"a":1}
{"a":1} 'ABC': 'ABC' {"a":1} list 'ABC' {"a":1} three 'ABC' {"a":1}
{"a":1} NAN: NAN {"a":1} list NAN {"a":1} three NAN {"a":1}
{"a":1} INF: INF {"a":1} list INF {"a":1} three INF {"a":1}
{"a":1} []: [] {"a":1} list [] {"a":1} three [] {"a":1}
{"a":1} [1]: [1] {"a":1} list [1] {"a":1} three {"a":1} [1]
{"a":1} [1,2]: {"a":1} [1,2] list {"a":1} [1,2] three {"a":1} [1,2]
{"a":1} '01': '01' {"a":1} list '01' {"a":1} three '01' {"a":1}
{"a":1} '1e0': '1e0' {"a":1} list '1e0' {"a":1} three '1e0' {"a":1}
{"a":1} ' 1': ' 1' {"a":1} list ' 1' {"a":1} three ' 1' {"a":1}
{"a":1} 9223372036854775807: 9223372036854775807 {"a":1} list 9223372036854775807 {"a":1} three 9223372036854775807 {"a":1}
{"a":1} 9.223372036854776E+18: 9.223372036854776E+18 {"a":1} list 9.223372036854776E+18 {"a":1} three 9.223372036854776E+18 {"a":1}
{"a":1} 9007199254740993: 9007199254740993 {"a":1} list 9007199254740993 {"a":1} three 9007199254740993 {"a":1}
{"a":1} 9007199254740992.0: 9007199254740992.0 {"a":1} list 9007199254740992.0 {"a":1} three 9007199254740992.0 {"a":1}
{"a":1} 'nan': 'nan' {"a":1} list 'nan' {"a":1} three 'nan' {"a":1}
{"a":1} '0': '0' {"a":1} list '0' {"a":1} three '0' {"a":1}
{"a":1} {"0":1}: {"a":1} {"0":1} list {"a":1} {"0":1} three {"a":1} {"0":1}
{"a":1} {"a":1}: {"a":1} {"a":1} list {"a":1} {"a":1} three {"a":1} {"a":1}
{"a":1} {"a":0}: {"a":0} {"a":1} list {"a":0} {"a":1} three {"a":1} {"a":0}
{"a":1} -1: -1 {"a":1} list -1 {"a":1} three -1 {"a":1}
{"a":0} '1': '1' {"a":0} list '1' {"a":0} three '1' {"a":0}
{"a":0} 1: 1 {"a":0} list 1 {"a":0} three 1 {"a":0}
{"a":0} 1.0: 1.0 {"a":0} list 1.0 {"a":0} three 1.0 {"a":0}
{"a":0} true: true {"a":0} list {"a":0} {"a":0} three {"a":0} {"a":0}
{"a":0} false: false {"a":0} list false {"a":0} three false {"a":0}
{"a":0} NULL: NULL {"a":0} list NULL {"a":0} three NULL {"a":0}
{"a":0} 0: 0 {"a":0} list 0 {"a":0} three 0 {"a":0}
{"a":0} -0.0: -0.0 {"a":0} list -0.0 {"a":0} three -0.0 {"a":0}
{"a":0} '': '' {"a":0} list '' {"a":0} three '' {"a":0}
{"a":0} 'abc': 'abc' {"a":0} list 'abc' {"a":0} three 'abc' {"a":0}
{"a":0} 'ABC': 'ABC' {"a":0} list 'ABC' {"a":0} three 'ABC' {"a":0}
{"a":0} NAN: NAN {"a":0} list NAN {"a":0} three NAN {"a":0}
{"a":0} INF: INF {"a":0} list INF {"a":0} three INF {"a":0}
{"a":0} []: [] {"a":0} list [] {"a":0} three [] {"a":0}
{"a":0} [1]: [1] {"a":0} list [1] {"a":0} three {"a":0} [1]
{"a":0} [1,2]: {"a":0} [1,2] list {"a":0} [1,2] three {"a":0} [1,2]
{"a":0} '01': '01' {"a":0} list '01' {"a":0} three '01' {"a":0}
{"a":0} '1e0': '1e0' {"a":0} list '1e0' {"a":0} three '1e0' {"a":0}
{"a":0} ' 1': ' 1' {"a":0} list ' 1' {"a":0} three ' 1' {"a":0}
{"a":0} 9223372036854775807: 9223372036854775807 {"a":0} list 9223372036854775807 {"a":0} three 9223372036854775807 {"a":0}
{"a":0} 9.223372036854776E+18: 9.223372036854776E+18 {"a":0} list 9.223372036854776E+18 {"a":0} three 9.223372036854776E+18 {"a":0}
{"a":0} 9007199254740993: 9007199254740993 {"a":0} list 9007199254740993 {"a":0} three 9007199254740993 {"a":0}
{"a":0} 9007199254740992.0: 9007199254740992.0 {"a":0} list 9007199254740992.0 {"a":0} three 9007199254740992.0 {"a":0}
{"a":0} 'nan': 'nan' {"a":0} list 'nan' {"a":0} three 'nan' {"a":0}
{"a":0} '0': '0' {"a":0} list '0' {"a":0} three '0' {"a":0}
{"a":0} {"0":1}: {"a":0} {"0":1} list {"a":0} {"0":1} three {"a":0} {"0":1}
{"a":0} {"a":1}: {"a":1} {"a":0} list {"a":1} {"a":0} three {"a":0} {"a":1}
{"a":0} {"a":0}: {"a":0} {"a":0} list {"a":0} {"a":0} three {"a":0} {"a":0}
{"a":0} -1: -1 {"a":0} list -1 {"a":0} three -1 {"a":0}
-1 '1': -1 '1' list -1 '1' three -1 '1'
-1 1: -1 1 list -1 1 three -1 1
-1 1.0: -1 1.0 list -1 1.0 three -1 1.0
-1 true: true -1 list -1 -1 three -1 -1
-1 false: false -1 list false -1 three false -1
-1 NULL: NULL -1 list NULL -1 three NULL -1
-1 0: -1 0 list -1 0 three -1 0
-1 -0.0: -1 -0.0 list -1 -0.0 three -1 -0.0
-1 '': '' -1 list '' -1 three '' -1
-1 'abc': -1 'abc' list -1 'abc' three -1 'abc'
-1 'ABC': -1 'ABC' list -1 'ABC' three -1 'ABC'
-1 NAN: NAN NAN list NAN -1 three -1 -1
-1 INF: -1 INF list -1 INF three -1 INF
-1 []: -1 [] list -1 [] three -1 []
-1 [1]: -1 [1] list -1 [1] three -1 [1]
-1 [1,2]: -1 [1,2] list -1 [1,2] three -1 [1,2]
-1 '01': -1 '01' list -1 '01' three -1 '01'
-1 '1e0': -1 '1e0' list -1 '1e0' three -1 '1e0'
-1 ' 1': -1 ' 1' list -1 ' 1' three -1 ' 1'
-1 9223372036854775807: -1 9223372036854775807 list -1 9223372036854775807 three -1 9223372036854775807
-1 9.223372036854776E+18: -1 9.223372036854776E+18 list -1 9.223372036854776E+18 three -1 9.223372036854776E+18
-1 9007199254740993: -1 9007199254740993 list -1 9007199254740993 three -1 9007199254740993
-1 9007199254740992.0: -1 9007199254740992.0 list -1 9007199254740992.0 three -1 9007199254740992.0
-1 'nan': -1 'nan' list -1 'nan' three -1 'nan'
-1 '0': -1 '0' list -1 '0' three -1 '0'
-1 {"0":1}: [Object of class ArrayObject could not be converted to int]-1 [Object of class ArrayObject could not be converted to int]{"0":1} list [Object of class ArrayObject could not be converted to int]-1 [Object of class ArrayObject could not be converted to int]{"0":1} three [Object of class ArrayObject could not be converted to int]-1 [Object of class ArrayObject could not be converted to int]{"0":1}
-1 {"a":1}: -1 {"a":1} list -1 {"a":1} three -1 {"a":1}
-1 {"a":0}: -1 {"a":0} list -1 {"a":0} three -1 {"a":0}
-1 -1: -1 -1 list -1 -1 three -1 -1
1.0 1 1 1.0 1 1 NAN NAN -0.0 0.0
