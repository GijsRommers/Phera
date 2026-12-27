<?php
set_error_handler(function($n,$m,$f,$l){echo "[$m]";return true;});
class C{public int $p=1;public ?string $s="1";public static int $q=1;public static ?string $qs="5";public float $f=1.0;public int|string $u=1;public $o;public bool $b=false;public int|float $n=1;public int|bool $ib=1;public $dyn;public array $arr=[1];}
$c=new C;
$c->s="5"; var_dump($c->s++,$c->s,++$c->s,$c->s--,--$c->s,$c->s); $c->s="az"; var_dump(++$c->s,$c->s++,$c->s); $c->s="1.5"; var_dump(++$c->s,$c->s--,$c->s); $c->f=2; var_dump(++$c->f,$c->f--,--$c->f); $c->s=null; var_dump(++$c->s,$c->s); $c->s=null; var_dump($c->s++,$c->s,--$c->s); $c->u="9"; var_dump(++$c->u,$c->u++); $c->u="a9"; var_dump(++$c->u); $c->p=PHP_INT_MAX; try{var_dump(++$c->p);}catch(TypeError $e){echo $e->getMessage();} var_dump($c->n=PHP_INT_MAX,++$c->n,$c->n++);
