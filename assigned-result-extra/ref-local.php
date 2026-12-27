<?php
set_error_handler(function($n,$m,$f,$l){echo "[$m]";return true;});
class C{public int $p=1;public ?string $s="1";public static int $q=1;public static ?string $qs="5";public float $f=1.0;public int|string $u=1;public $o;public bool $b=false;public int|float $n=1;public int|bool $ib=1;public $dyn;public array $arr=[1];}
$c=new C;
$r=&$c->p; var_dump($r+=1.5,$r-=0.5,$r.="5",$r/=2,$r=1.5,$r="7",$r=true,++$r,$r--); $x=2.5; var_dump($r=$x,$x); $y=$z=$r=$x; var_dump($y,$z,$x,$r); $s=&$c->s; $s="5"; var_dump(++$s,$s,$s++,--$s,$s+=1,$s=12,$s=1.5,$s=true); $f=&$c->f; var_dump($f=3,$f+=1,$f.="1",$f="8"); var_dump($c);
