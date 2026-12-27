--TEST--
Calls with sixteen and seventeen parameters
--FILE--
<?php
require __DIR__."/names-of-other-files/functions.inc";$log=[];$g=0;$fin=0;
eval("function m16(".implode(",",array_map(fn($i)=>"\$p$i=$i",range(1,16)))."){return \$p1+\$p16*3+\$p8;}function m17(".implode(",",array_map(fn($i)=>"\$p$i=$i",range(1,17)))."){return \$p17*2+\$p1;}");function t($n){$s=0;for($i=1;$i<=$n;$i++){$s+=m16($i,p16:$i);$s+=m17($i,p17:$i);$s+=m17($i);}return $s;}var_dump(t(3000));
--EXPECT--
int(36138000)
