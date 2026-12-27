<?php
set_error_handler(function($n,$m,$f,$l){echo "[$m]";return true;});
class C{public int $p=1;public ?string $s="1";public static int $q=1;public static ?string $qs="5";public float $f=1.0;public int|string $u=1;public $o;public bool $b=false;public int|float $n=1;public int|bool $ib=1;public $dyn;public array $arr=[1];}
$c=new C;
[$c->p,$c->s]=$v=[1.5,5]; var_dump($c->p,$c->s,$v); $r=&$c->p; [$r]=[2.5]; var_dump($r); foreach([1.5,"3"] as $c->p){var_dump($c->p);} foreach([4.5] as $r)var_dump($c->p); var_dump([$c->p]=[3.5]);
