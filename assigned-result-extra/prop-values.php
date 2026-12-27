<?php
set_error_handler(function($n,$m,$f,$l){echo "[$m]";return true;});
class C{public int $p=1;public ?string $s="1";public static int $q=1;public static ?string $qs="5";public float $f=1.0;public int|string $u=1;public $o;public bool $b=false;public int|float $n=1;public int|bool $ib=1;public $dyn;public array $arr=[1];}
$c=new C;
$x=$c->p+=1.5; $y=($c->p+=1.5)+0.25; var_dump($x,$y); function f(C $x):int{return $x->p+=2.5;} function g(C $x){return $x->p+=2.5;} var_dump(f($c),g($c),[$c->p+=1.5,$c->p]);
$c->p+=1.5; $z=$c->f=$c->p+=1.5; var_dump($z,$c); if($c->b+=0){echo "t";}else echo "f"; echo $c->p+=1.5,"\n"; $w=&$c->arr; var_dump($c->arr+=[5,6]);
