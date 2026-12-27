<?php
set_error_handler(function($n,$m,$f,$l){echo "[$m]";return true;});
class C{public int $p=1;public ?string $s="1";public static int $q=1;public static ?string $qs="5";public float $f=1.0;public int|string $u=1;public $o;public bool $b=false;public int|float $n=1;public int|bool $ib=1;public $dyn;public array $arr=[1];}
$c=new C;
function t($c,$n){$s=0;$last=null;for($i=0;$i<$n;$i++){$last=$c->p+=0.5+($i%2);$s+=$last;$s+=(C::$q+=1.5);$r=&$c->f;$s+=($r=$i);$last=$r;}return [$s,$last,$c->p];} set_error_handler(fn()=>true); var_dump(t($c,3000)); function u($c,$n){$k=null;for($i=0;$i<$n;$i++){$k=++$c->s;}return $k;} $c->s="0"; var_dump(u($c,3000)); 
