<?php
set_error_handler(function($n,$m,$f,$l){echo "[$m]";return true;});
class C{public int $p=1;public ?string $s="1";public static int $q=1;public static ?string $qs="5";public float $f=1.0;public int|string $u=1;public $o;public bool $b=false;public int|float $n=1;public int|bool $ib=1;public $dyn;public array $arr=[1];}
$c=new C;
set_error_handler(function($n,$m){throw new Exception($m);}); foreach([fn()=>$c->p+=1.5,fn()=>C::$q+=1.5,fn()=>$c->p=1.5] as $f){try{var_dump($f());}catch(Exception $e){echo $e->getMessage(),"\n";}} $r=&$c->p; try{$k=$r=2.5;}catch(Exception $e){echo $e->getMessage();} try{$k=$r+=2.5;}catch(Exception $e){echo $e->getMessage();} var_dump($c->p,$k??"unset",C::$q);
