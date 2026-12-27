<?php
set_error_handler(function($n,$m,$f,$l){echo "[$m]";return true;});
class C{public int $p=1;public ?string $s="1";public static int $q=1;public static ?string $qs="5";public float $f=1.0;public int|string $u=1;public $o;public bool $b=false;public int|float $n=1;public int|bool $ib=1;public $dyn;public array $arr=[1];}
$c=new C;
var_dump($c->p+=1.5,$c->p-=0.5,$c->p*=1.5,$c->p/=4,$c->p**=2.5,$c->p.="5",$c->p|=1.0,$c->p<<=1,$c->p%=7);
var_dump($c->s+=2,$c->s.="1",$c->s*=2,$c->f+=1,$c->f.="1",$c->f|=1,$c->f-=1,$c->u/=4,$c->u.="x",$c->b+=2,$c->b|=0,$c->n/=2,$c->n+=1.5,$c->ib/=3);
