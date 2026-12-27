<?php
set_error_handler(function($n,$m,$f,$l){echo "[$m]";return true;});
class C{public int $p=1;public ?string $s="1";public static int $q=1;public static ?string $qs="5";public float $f=1.0;public int|string $u=1;public $o;public bool $b=false;public int|float $n=1;public int|bool $ib=1;public $dyn;public array $arr=[1];}
$c=new C;
$r=&$c->p; foreach(["abc",[],new C,null] as $v){try{var_dump($r=$v);}catch(TypeError $e){echo $e->getMessage(),"\n";}try{var_dump($r+=$v);}catch(TypeError $e){echo $e->getMessage(),"\n";}try{var_dump($c->p=$v);}catch(TypeError $e){echo $e->getMessage(),"\n";}try{var_dump($c->p.=$v);}catch(Throwable $e){echo $e->getMessage(),"\n";}} var_dump($r);
