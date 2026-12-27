<?php
set_error_handler(function($n,$m,$f,$l){echo "[$m]";return true;});
class C{public int $p=1;public ?string $s="1";public static int $q=1;public static ?string $qs="5";public float $f=1.0;public int|string $u=1;public $o;public bool $b=false;public int|float $n=1;public int|bool $ib=1;public $dyn;public array $arr=[1];}
$c=new C;
class S{function __toString(){echo "<str>";return "9";}} $s=new S; var_dump($c->s=$s,$c->s.=$s,$c->u=$s); $r=&$c->s; var_dump($r=$s,$r.=$s); $a=[&$c->s]; var_dump($a[0]=$s,$a[0].=$s); C::$qs=null; var_dump(C::$qs=$s,C::$qs.=$s); 
