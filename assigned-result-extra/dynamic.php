<?php
set_error_handler(function($n,$m,$f,$l){echo "[$m]";return true;});
class C{public int $p=1;public ?string $s="1";public static int $q=1;public static ?string $qs="5";public float $f=1.0;public int|string $u=1;public $o;public bool $b=false;public int|float $n=1;public int|bool $ib=1;public $dyn;public array $arr=[1];}
$c=new C;
$n="p"; var_dump($c->$n+=1.5,$c->{"p"}-=0.5,++$c->$n,$c->$n++); $k="q"; var_dump(C::$$k+=1.5,++C::$$k,C::$$k--); $cl="C"; var_dump($cl::$q+=2.5,$c::$q+=1.5);
