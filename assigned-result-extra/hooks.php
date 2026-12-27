<?php
set_error_handler(function($n,$m,$f,$l){echo "[$m]";return true;});
class C{public int $p=1;public ?string $s="1";public static int $q=1;public static ?string $qs="5";public float $f=1.0;public int|string $u=1;public $o;public bool $b=false;public int|float $n=1;public int|bool $ib=1;public $dyn;public array $arr=[1];}
$c=new C;
class H{public int $a=1{set(int|float|string $v){echo "<set>";$this->a=(int)$v;}} public int $v{get=>5;set{echo "<v>";}} public string $w="1"{get=>$this->w."0";} public int $z=1{set=>$value*2;}} $h=new H; var_dump($h->a+=1.5,$h->a=2.5,++$h->a,$h->a++,$h->v+=1.5,++$h->v,$h->w.=1,$h->w+=1,$h->z+=1.5,$h->z=3,++$h->z,$h);
