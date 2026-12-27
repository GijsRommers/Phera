--TEST--
A loop reaches a deprecated function of another file
--FILE--
<?php
require __DIR__."/names-of-other-files/functions.inc";$log=[];$g=0;$fin=0;
function t($n){$s=0;for($i=1;$i<=$n;$i++){if($i>2997)$s+=dep($i);else $s+=add2($i);}return $s;}var_dump(t(3000),t(3000));
--EXPECTF--

Deprecated: Function dep() is deprecated, old in %s on line 3

Deprecated: Function dep() is deprecated, old in %s on line 3

Deprecated: Function dep() is deprecated, old in %s on line 3

Deprecated: Function dep() is deprecated, old in %s on line 3

Deprecated: Function dep() is deprecated, old in %s on line 3

Deprecated: Function dep() is deprecated, old in %s on line 3
int(4507494)
int(4507494)
