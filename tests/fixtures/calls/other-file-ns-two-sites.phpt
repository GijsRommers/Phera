--TEST--
Two calls of one name in a loop mean different functions
--FILE--
<?php namespace App;
require __DIR__."/names-of-other-files/functions.inc";$log=[];$g=0;$fin=0;
function t($n){$s=0;for($i=1;$i<=$n;$i++){if($i==1500&&!function_exists("App\\three"))require __DIR__."/names-of-other-files/late.inc";$r=three($i);$s+=is_int($r)?$r:1;if($i>1500){$q=three($i);$s+=is_int($q)?$q:1;}}return $s;}var_dump(t(3000),t(3000));
--EXPECT--
int(450322500)
int(450322500)
