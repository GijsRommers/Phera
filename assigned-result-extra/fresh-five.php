<?php
interface I{} class O implements I{public $x=1;} class Q extends O{} class D{function __destruct(){echo "~D ";}}
class B{private ?string $s=null;public ?int $i=null;public ?float $f=null;public $any;public int|string|null $u=null;public ?O $o=null;public ?I $if=null;public array $a=[];public bool $b=false;public string $t;public int $n;private ?self $me=null;public ?iterable $it=null;
function s($v){$this->s=$v;return $this;} function i($v){$this->i=$v;return $this;} function f($v){$this->f=$v;return $this;} function any($v){$this->any=$v;return $this;} function u($v):static{$this->u=$v;return $this;}
function o($v){$this->o=$v;return $this;} function iff(?I $v){$this->if=$v;return $this;} function a(array $v){$this->a=$v;return $this;} function b($v){$this->b=$v;return $this;} function t($v){$this->t=$v;return $this;} function n($v){$this->n=$v;return $this;} function me($v){$this->me=$v;return $this;} function it($v){$this->it=$v;return $this;}
function five(){return $this->f=5;} function any5(){return $this->any=5;} function add($v){return $this->any+=$v;} function addf($v){return $this->f+=$v;} function null(){$this->any=null;return true;}}
set_error_handler(function($n,$m,$f,$l){static $c=0;if($c++<12)echo "[$m@$l]\n";return true;});
function t($m,$v,$n){$o=null;try{for($i=0;$i<$n;$i++){$o=new B;$o->$m($v);$o->$m($v);}}catch(Error $e){echo get_class($e),$e->getMessage(),"\n";}return $o;}
function all($v,$n){$r=null;for($i=0;$i<$n;$i++){$r=(new B)->s($v)->u($v)->any($v)->t($v);}return $r;}
function objs($n,$q){$r=null;for($i=0;$i<$n;$i++){$r=(new B)->o($q)->iff($q)->any($q)->iff(null)->o(null)->iff($q);}return $r;}
function dd($n){$r=null;for($i=0;$i<$n;$i++){$r=new B;$r->any(new D);$r->any($i);$r->any(new D);$r->null();}return $r;}
function sums($n){$r=null;for($i=0;$i<$n;$i++){$b=new B;$b->any($i);$b->add(1);$b->add(0.5);$b->f(1);$b->f(2.5);$r=[$b->addf(1),$b->five(),$b->any5(),$b->add(1),$b];}return $r;}
foreach(['s','i','f','any','u','b','t','n'] as $m)foreach(["x",5,1.5,null,true,"7"] as $v){echo $m," ",json_encode($v)," ";var_dump(t($m,$v,30));}
foreach(['o','me','it','a'] as $m)foreach([new O,new Q,new B,[1],null] as $v){echo $m;var_dump(t($m,$v,30));}
var_dump(all("abc",3000),objs(3000,new Q));dd(5);var_dump(sums(2000));
function hot($n){$b=new B;for($i=0;$i<$n;$i++){$b->s("a");$b->s(null);$b->i($i);$b->i(null);$b->u("k");$b->u($i);$b->a([$i]);$b->a([]);$b->b($i>5);$b->t("t".$i);$b->n($i);$b->me($b);$b->me(null);}return $b;}var_dump(hot(3000));
