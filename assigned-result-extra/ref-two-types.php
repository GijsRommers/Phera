<?php
set_error_handler(function($n,$m,$f,$l){echo "[$m]";return true;});
class C{public int $p=1;public ?string $s="1";public static int $q=1;public static ?string $qs="5";public float $f=1.0;public int|string $u=1;public $o;public bool $b=false;public int|float $n=1;public int|bool $ib=1;public $dyn;public array $arr=[1];}
$c=new C;
class T{public int|string $a=1; public int $b=1;public ?float $g=1.0;public int|float $h=1;} $t=new T; $t->a=&$t->b; var_dump($t->a+=1.5,$t->a="5",$t->a.="1"); $u=new T; $u->g=2.0; $u->h=&$u->g; var_dump($u->h=5,$u->h+=1,++$u->h); 
