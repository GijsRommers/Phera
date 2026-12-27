<?php
set_error_handler(function($n,$m,$f,$l){echo "[$m]";return true;});
class C{public int $p=1;public ?string $s="1";public static int $q=1;public static ?string $qs="5";public float $f=1.0;public int|string $u=1;public $o;public bool $b=false;public int|float $n=1;public int|bool $ib=1;public $dyn;public array $arr=[1];}
$c=new C;
$g=&$c->p; function gg(){global $g; return [$g+=1.5,$g=2.5,++$g,$GLOBALS["g"]+=1.5,$GLOBALS["g"]=7.5];} var_dump(gg()); function st(C $c){static $k; $k=1; $k=&$c->s; return [$k=5,$k+=1,++$k];} var_dump(st($c)); function br(&$z){return [$z=1.5,$z+=1.5];} var_dump(br($c->p),br(C::$q)); $n="g"; var_dump($$n=8.5,$$n+=1.5);
