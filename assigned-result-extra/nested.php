<?php
set_error_handler(function($n,$m,$f,$l){echo "[$m]";return true;});
class C{public int $p=1;public ?string $s="1";public static int $q=1;public static ?string $qs="5";public float $f=1.0;public int|string $u=1;public $o;public bool $b=false;public int|float $n=1;public int|bool $ib=1;public $dyn;public array $arr=[1];}
$c=new C;
$c->o=new C; $c->o->o=new C; var_dump($c->o->p+=1.5,$c->o->o->s+=2,$c->o->o->f=3,++$c->o->o->s); $l=[$c]; var_dump($l[0]->p+=1.5,$l[0]->o->p.="1",$l[0]->arr[0]+=1.5,$l[0]->arr["z"]=2.5); function h(){global $c;return $c;} var_dump(h()->p+=1.5,h()->o->p-=0.5,++h()->s);
