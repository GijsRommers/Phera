--TEST--
Elements that are references go to a callback as PHP passes them
--FILE--
<?php
ob_start(fn($text) => str_replace([__FILE__, __DIR__ . '/'], ['FILE', ''], $text));
set_error_handler(function($n,$m){echo "[",preg_replace('/\{closure.*?\}/','{c}',$m),"]";return true;});
function mk(&$r){$a=[1,2,3];$r=&$a[1];return $a;}
function mk2(&$r,&$a){$a=[1,2,3];$r=&$a[1];}
$f=function(&$x){$x++;return true;};
mk2($r,$a);array_map($f,$a);echo json_encode([$a,$r]),"\n";
mk2($r2,$a2);array_map(function(&$x,$y){$x++;},$a2,[1,2,3]);echo json_encode([$a2,$r2]),"\n";
mk2($r3,$a3);array_filter($a3,$f);echo json_encode([$a3,$r3]),"\n";
mk2($r4,$a4);array_filter($a4,function(&$x,$k){$x++;return 1;},ARRAY_FILTER_USE_BOTH);echo json_encode([$a4,$r4]),"\n";
mk2($r5,$a5);array_reduce($a5,function($c,&$x){$x++;return 1;});echo json_encode([$a5,$r5]),"\n";
mk2($r6,$a6);array_find($a6,function(&$x){$x++;return false;});echo json_encode([$a6,$r6]),"\n";
mk2($r7,$a7);array_all($a7,function(&$x){$x++;return true;});echo json_encode([$a7,$r7]),"\n";
mk2($r8,$a8);usort($a8,function(&$x,$y){$x=$x+0;return $x<=>$y;});echo json_encode([$a8,$r8]),"\n";
mk2($r9,$a9);call_user_func_array(function(&$x,&$y){$x++;$y++;},$a9);echo json_encode([$a9,$r9]),"\n";
$q=1;call_user_func($f,$q);echo $q,"\n";
--EXPECT--
[{c}(): Argument #1 ($x) must be passed by reference, value given][{c}(): Argument #1 ($x) must be passed by reference, value given][[1,3,3],null]
[{c}(): Argument #1 ($x) must be passed by reference, value given][{c}(): Argument #1 ($x) must be passed by reference, value given][[1,3,3],null]
[{c}(): Argument #1 ($x) must be passed by reference, value given][{c}(): Argument #1 ($x) must be passed by reference, value given][[1,3,3],null]
[{c}(): Argument #1 ($x) must be passed by reference, value given][{c}(): Argument #1 ($x) must be passed by reference, value given][[1,3,3],null]
[{c}(): Argument #2 ($x) must be passed by reference, value given][{c}(): Argument #2 ($x) must be passed by reference, value given][[1,3,3],null]
[{c}(): Argument #1 ($x) must be passed by reference, value given][{c}(): Argument #1 ($x) must be passed by reference, value given][[1,3,3],null]
[{c}(): Argument #1 ($x) must be passed by reference, value given][{c}(): Argument #1 ($x) must be passed by reference, value given][[1,3,3],null]
[{c}(): Argument #1 ($x) must be passed by reference, value given][{c}(): Argument #1 ($x) must be passed by reference, value given][[1,2,3],null]
[{c}(): Argument #1 ($x) must be passed by reference, value given][[1,3,3],null]
[{c}(): Argument #1 ($x) must be passed by reference, value given]1
