--TEST--
func_get_args() with defaults, references and unset parameters
--FILE--
<?php
ob_start(fn($text) => str_replace([__FILE__, __DIR__ . '/'], ['FILE', ''], $text));
function a($x,$y=2){return func_get_args();}
print_r([a(1),a(1,3),a(1,3,4),a(y:5,x:1)]);
function b(&$x,$y){$x=5;$z=func_get_args();$z[0]=6;return [$x,$z];}
$v=1;
print_r(b($v,2));
function c($x,$y){unset($x);return func_get_args();}
print_r(c(1,2));
function d($x,...$r){$r=0;return array_slice(func_get_args(),1);}
print_r(d(1,2,3));
function e(...$a){$b=func_get_args();$b[]=1;next($a);return [current(func_get_args()),count($a),count($b)];}
print_r(e(1,2));
--EXPECT--
Array
(
    [0] => Array
        (
            [0] => 1
        )

    [1] => Array
        (
            [0] => 1
            [1] => 3
        )

    [2] => Array
        (
            [0] => 1
            [1] => 3
            [2] => 4
        )

    [3] => Array
        (
            [0] => 1
            [1] => 5
        )

)
Array
(
    [0] => 5
    [1] => Array
        (
            [0] => 6
            [1] => 2
        )

)
Array
(
    [0] => 
    [1] => 2
)
Array
(
    [0] => 2
    [1] => 3
)
Array
(
    [0] => 1
    [1] => 2
    [2] => 3
)
