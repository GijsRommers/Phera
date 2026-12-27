--TEST--
Backtraces show the defaults of skipped parameters
--FILE--
<?php
require __DIR__."/names-of-other-files/functions.inc";$log=[];$g=0;$fin=0;
function t($n){$s=0;for($i=1;$i<=$n;$i++){$s+=tr($i,z:$i);}return $s;}var_dump(t(3000),t(3000));
--EXPECTF--
#0 %s(3): tr(2500, 3, 2500)
#1 %s(3): t(3000)
3%str[2500,3,2500]
3%st[3000]
#0 %s(3): tr(2500, 3, 2500)
#1 %s(3): t(3000)
3%str[2500,3,2500]
3%st[3000]
int(3000)
int(3000)
