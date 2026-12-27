<?php
set_error_handler(function($n,$m,$f,$l){echo "[$m]";return true;});
class C{public int $p=1;public ?string $s="1";public static int $q=1;public static ?string $qs="5";public float $f=1.0;public int|string $u=1;public $o;public bool $b=false;public int|float $n=1;public int|bool $ib=1;public $dyn;public array $arr=[1];}
$c=new C;
$c->o=&$c->p; var_dump($c->o+=1.5,$c->o=2.5,++$c->o,$c->o--,$c->o.="1"); $x=9.5; var_dump($c->o=$x,$x); $d=new C; $d->s=&$c->s; var_dump($d->s=5,$d->s+=1,++$d->s); $e=new stdClass; $e->z=&$c->p; var_dump($e->z=1.5,$e->z+=1.5,$e->z.="0"); var_dump($c,$d,$e);
