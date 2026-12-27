<?php
set_error_handler(function($n,$m,$f,$l){echo "[$m]";return true;});
class C{public int $p=1;public ?string $s="1";public static int $q=1;public static ?string $qs="5";public float $f=1.0;public int|string $u=1;public $o;public bool $b=false;public int|float $n=1;public int|bool $ib=1;public $dyn;public array $arr=[1];}
$c=new C;
var_dump(C::$q+=1.5,C::$q-=0.5,C::$q.="5",C::$q/=2,++C::$q,C::$q++,C::$q--,--C::$q); var_dump(C::$qs+=2,++C::$qs,C::$qs++,--C::$qs,C::$qs.="a",C::$qs); class D extends C{static function t(){return [self::$q+=1.5,static::$q+=1.5,parent::$q+=1.5];}} var_dump(D::t());
