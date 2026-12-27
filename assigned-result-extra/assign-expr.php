<?php
set_error_handler(function($n,$m,$f,$l){echo "[$m]";return true;});
class C{public int $p=1;public ?string $s="1";public static int $q=1;public static ?string $qs="5";public float $f=1.0;public int|string $u=1;public $o;public bool $b=false;public int|float $n=1;public int|bool $ib=1;public $dyn;public array $arr=[1];}
$c=new C;
$x=1.5; var_dump($c->p=$x,$c->p=2.5,$c->s=5,$c->f=1,$c->b="a",C::$q=1.5,C::$q=$x,C::$qs=8); $y=$c->p=$x; $z=C::$q=$x; $w=$c->s=$c->p=$x; var_dump($y,$z,$w,$x);
