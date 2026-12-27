<?php
set_error_handler(function($n,$m,$f,$l){echo "[$m]";return true;});
class C{public int $p=1;public ?string $s="1";public static int $q=1;public static ?string $qs="5";public float $f=1.0;public int|string $u=1;public $o;public bool $b=false;public int|float $n=1;public int|bool $ib=1;public $dyn;public array $arr=[1];}
$c=new C;
$a=[&$c->p,"k"=>&$c->s,[&$c->f]]; var_dump($a[0]+=1.5,$a[0]=2.5,$a["k"]=5,$a["k"].=1,$a["k"]+=1,++$a["k"],$a["k"]++,$a[2][0]=5,$a[2][0]+=1,$a[2][0].="0"); $x=3.5; var_dump($a[0]=$x,$x); $y=$a[0]=$x; var_dump($y,$c);
