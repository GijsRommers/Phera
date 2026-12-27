<?php
set_error_handler(function($n,$m,$f,$l){echo "[$m]";return true;});
class C{public int $p=1;public ?string $s="1";public static int $q=1;public static ?string $qs="5";public float $f=1.0;public int|string $u=1;public $o;public bool $b=false;public int|float $n=1;public int|bool $ib=1;public $dyn;public array $arr=[1];}
$c=new C;
class A implements ArrayAccess{public $d=["a"=>1];function offsetExists($o):bool{return isset($this->d[$o]);}function offsetGet($o):mixed{return $this->d[$o]??null;}function offsetSet($o,$v):void{$this->d[$o]=(int)$v;}function offsetUnset($o):void{}} $a=new A; var_dump($a["a"]+=1.5,$a["a"]=2.5,++$a["a"],$a["a"]++,$a["z"]??=1.5,$a); $o=new ArrayObject(["x"=>1]); var_dump($o["x"]+=1.5,++$o["x"],$o["x"]=9.5);
