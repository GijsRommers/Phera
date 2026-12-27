--TEST--
A call that names one argument gives the others their defaults
--FILE--
<?php
require __DIR__."/names-of-other-files/functions.inc";$log=[];$g=0;$fin=0;
function t($n){$s=0;for($i=1;$i<=$n;$i++){$r=opt($i,e:false);$s+=$i;}return $s;}function u(){for($i=0;$i<3000;$i++)$r=opt($i,e:false);return $r;}var_dump(t(3000),u());
--EXPECT--
int(4501500)
array(5) {
  [0]=>
  int(2999)
  [1]=>
  NULL
  [2]=>
  array(0) {
  }
  [3]=>
  float(1.5)
  [4]=>
  bool(false)
}
