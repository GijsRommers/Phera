--TEST--
When closures, what they captured and their arguments are released
--FILE--
<?php
// reassign running dtor
class d_reassigndtor{public $n;function __construct($n){$this->n=$n; }function __destruct(){echo "d{$this->n}\n"; }}
function mk_reassigndtor(&$f,$k){$d=new d_reassigndtor($k);$f=function($n)use(&$f,$d,$k){if($n%4==3){$f=null;mk_reassigndtor($f,$k+1);echo "after set\n"; }$x=$n+$d->n;return $x; }; }
mk_reassigndtor($f,1);$s=0;for($i=0;$i<14;$i++){$s+=$f($i);echo "r$i\n"; }var_dump($s);$f=null;echo "end\n";
unset($f, $g, $h, $k, $a, $b, $c, $d, $r, $q, $s, $o, $t, $n, $fs, $z);
// dtor args
class d_dtorargs{public $n;function __construct($n){$this->n=$n; }function __destruct(){echo "~{$this->n} "; }}
$f=function($o){$x=$o->n+1;return $x; };for($i=0;$i<8;$i++){$r=$f(new d_dtorargs($i));echo $r,' '; }echo "\n";
$g=function()use(&$h){$h=new d_dtorargs('h');$l=new d_dtorargs('l');return 1; };for($i=0;$i<3;$i++){$g();echo '|'; }$h=null;echo "\n";
$k=function($d){return $d; };for($i=0;$i<4;$i++){$z=$k(new d_dtorargs("z$i"));echo '.'; }unset($z);echo "\n";
unset($f, $g, $h, $k, $a, $b, $c, $d, $r, $q, $s, $o, $t, $n, $fs, $z);
// dtor captured
class d_dtorcaptured{public $n;function __construct($n){$this->n=$n; }function __destruct(){echo "~{$this->n}\n"; }}
function mk_dtorcaptured($i){$d=new d_dtorcaptured($i);return function($x)use($d){$y=$x+$d->n;return $y; }; }$s=0;for($i=0;$i<6;$i++){$f=mk_dtorcaptured($i);$s+=$f(1);echo "c$i\n"; }var_dump($s);for($i=0;$i<3;$i++){$f=mk_dtorcaptured($i);$f=$f(2);echo "v$f\n"; }
unset($f, $g, $h, $k, $a, $b, $c, $d, $r, $q, $s, $o, $t, $n, $fs, $z);
// object ids
$s=[];for($i=0;$i<20;$i++){$f=function($x){return new stdClass; };$o=$f(1);$s[]=spl_object_id($f).'-'.spl_object_id($o); }echo implode(' ',$s),"\n";
class q_objectids{public $a; }$g=function($i){$q=new q_objectids;$q->a=$i;return $q; };$s=[];for($i=0;$i<20;$i++){$o=$g($i);$s[]=spl_object_id($o); }echo implode(' ',$s),"\n";
unset($f, $g, $h, $k, $a, $b, $c, $d, $r, $q, $s, $o, $t, $n, $fs, $z);
--EXPECT--
r0
r1
r2
after set
d1
r3
r4
r5
r6
after set
d2
r7
r8
r9
r10
after set
d3
r11
r12
r13
int(123)
d4
end
~0 1 ~1 2 ~2 3 ~3 4 ~4 5 ~5 6 ~6 7 ~7 8 
~l |~h ~l |~h ~l |~h 
.~z0 .~z1 .~z2 .~z3 
c0
~0
c1
~1
c2
~2
c3
~3
c4
~4
c5
int(21)
~5
~0
v2
~1
v3
~2
v4
1-4 5-1 4-5 1-4 5-1 4-5 1-4 5-1 4-5 1-4 5-1 4-5 1-4 5-1 4-5 1-4 5-1 4-5 1-4 5-1
3 1 3 1 3 1 3 1 3 1 3 1 3 1 3 1 3 1 3 1
