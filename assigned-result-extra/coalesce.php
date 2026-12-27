<?php
set_error_handler(function($n,$m,$f,$l){echo "[$m]";return true;});
class C{public int $p=1;public ?string $s="1";public static int $q=1;public static ?string $qs="5";public float $f=1.0;public int|string $u=1;public $o;public bool $b=false;public int|float $n=1;public int|bool $ib=1;public $dyn;public array $arr=[1];}
$c=new C;
$c->s=null; var_dump($c->s??=5,$c->s??=6); C::$qs=null; var_dump(C::$qs??=5); $c->s=null; $r=&$c->s; var_dump($r??=7,$r); $r=null; $a=[&$r]; var_dump($a[0]??=8); $x=$c->u??=1.5; var_dump($x);
