<?php
set_error_handler(function($n,$m,$f,$l){echo "[$m]";return true;});
class C{public int $p=1;public ?string $s="1";public static int $q=1;public static ?string $qs="5";public float $f=1.0;public int|string $u=1;public $o;public bool $b=false;public int|float $n=1;public int|bool $ib=1;public $dyn;public array $arr=[1];}
$c=new C;
class M{private $d=["a"=>1,"n"=>null];public int $t=1;function __get($n){echo "<get $n>";return $this->d[$n]??null;}function __set($n,$v){echo "<set $n>";$this->d[$n]=(int)$v;}} $m=new M; var_dump($m->a+=1.5,$m->a=2.5,++$m->a,$m->a++,$m->q??=1.5,$m->a.="1"); unset($m->t); var_dump($m->t=2.5,$m->t+=1.5,$m->t); var_dump($m);
