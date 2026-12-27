<?php declare(strict_types=1);

set_error_handler(function($n,$m,$f,$l){echo "[$m]";return true;});
class C{public int $p=1;public ?string $s="1";public static int $q=1;public static ?string $qs="5";public float $f=1.0;public int|string $u=1;public $o;public bool $b=false;public int|float $n=1;public int|bool $ib=1;public $dyn;public array $arr=[1];}
$c=new C;
foreach([fn()=>$c->p+=1.5,fn()=>$c->f+=1,fn()=>$c->f=2,fn()=>$c->s+=1,fn()=>++$c->s,fn()=>$c->p=1.5,fn()=>$c->p/=2,fn()=>C::$q+=1.5,fn()=>++C::$qs,function()use($c){$r=&$c->f;return $r=5;},function()use($c){$r=&$c->f;return $r+=1;},function()use($c){$r=&$c->p;return $r+=1.5;}] as $f){try{var_dump($f());}catch(TypeError $e){echo $e->getMessage(),"\n";}} var_dump($c);
