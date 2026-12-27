--TEST--
Small setters on new objects, whose properties are null or have no value
--FILE--
<?php
interface I{} class O implements I{public $x=1;} class Q extends O{} class D{function __destruct(){echo "~D ";}}
class B{private ?string $s=null;public ?int $i=null;public ?float $f=null;public $any;public int|string|null $u=null;public ?O $o=null;public ?I $if=null;public array $a=[];public bool $b=false;public string $t;public int $n;private ?self $me=null;public ?iterable $it=null;
function s($v){$this->s=$v;return $this;} function i($v){$this->i=$v;return $this;} function f($v){$this->f=$v;return $this;} function any($v){$this->any=$v;return $this;} function u($v):static{$this->u=$v;return $this;}
function o($v){$this->o=$v;return $this;} function iff(?I $v){$this->if=$v;return $this;} function a(array $v){$this->a=$v;return $this;} function b($v){$this->b=$v;return $this;} function t($v){$this->t=$v;return $this;} function n($v){$this->n=$v;return $this;} function me($v){$this->me=$v;return $this;} function it($v){$this->it=$v;return $this;}
function five(){return $this->f=5;} function any5(){return $this->any=5;} function add($v){return $this->any+=$v;} function addf($v){return $this->f+=$v;} function null(){$this->any=null;return true;}}
set_error_handler(function($n,$m,$f,$l){static $c=0;if($c++<12)echo "[$m@$l]\n";return true;});
function t($m,$v,$n){$o=null;try{for($i=0;$i<$n;$i++){$o=new B;$o->$m($v);$o->$m($v);}}catch(Error $e){echo get_class($e),explode(", called",$e->getMessage())[0],"\n";}return $o;}
function brief($o){$r=[];foreach((array)$o as $k=>$v)if($v!==null&&$v!==[]&&$v!==false)$r[]=trim(str_replace("\0",':',$k),':').'='.(is_object($v)?get_class($v):var_export($v,true));return str_replace("\n",'',implode(' ',$r));}
function all($v,$n){$r=null;for($i=0;$i<$n;$i++){$r=(new B)->s($v)->u($v)->any($v)->t($v);}return $r;}
function objs($n,$q){$r=null;for($i=0;$i<$n;$i++){$r=(new B)->o($q)->iff($q)->any($q)->iff(null)->o(null)->iff($q);}return $r;}
function dd($n){$r=null;for($i=0;$i<$n;$i++){$r=new B;$r->any(new D);$r->any($i);$r->any(new D);$r->null();}return $r;}
function sums($n){$r=null;for($i=0;$i<$n;$i++){$b=new B;$b->any($i);$b->add(1);$b->add(0.5);$b->f(1);$b->f(2.5);$r=[$b->addf(1),$b->any5(),$b->add(1),$b];$b->five();}return $r;}
foreach(['s','i','f','any','u','b','t','n'] as $m)foreach(["x",5,1.5,null,true,"7"] as $v){echo $m," ",json_encode($v)," ";echo brief(t($m,$v,30)),"\n";}
foreach(['o','me','it','a'] as $m)foreach([new O,new Q,new B,[1],null] as $v){echo $m;echo brief(t($m,$v,30)),"\n";}
foreach([all("abc",3000),...sums(2000)] as $x)echo is_object($x)?brief($x):var_export($x,true),"\n";echo get_class(objs(3000,new Q)->if),"\n";dd(5);
function hot($n){$b=new B;for($i=0;$i<$n;$i++){$b->s("a");$b->s(null);$b->i($i);$b->i(null);$b->u("k");$b->u($i);$b->a([$i]);$b->a([]);$b->b($i>5);$b->t("t".$i);$b->n($i);$b->me($b);$b->me(null);}return $b;}echo brief(hot(3000)),"\n";
--EXPECT--
s "x" B:s='x'
s 5 B:s='5'
s 1.5 B:s='1.5'
s null 
s true B:s='1'
s "7" B:s='7'
i "x" TypeErrorCannot assign string to property B::$i of type ?int

i 5 i=5
i 1.5 [Implicit conversion from float 1.5 to int loses precision@4]
[Implicit conversion from float 1.5 to int loses precision@4]
[Implicit conversion from float 1.5 to int loses precision@4]
[Implicit conversion from float 1.5 to int loses precision@4]
[Implicit conversion from float 1.5 to int loses precision@4]
[Implicit conversion from float 1.5 to int loses precision@4]
[Implicit conversion from float 1.5 to int loses precision@4]
[Implicit conversion from float 1.5 to int loses precision@4]
[Implicit conversion from float 1.5 to int loses precision@4]
[Implicit conversion from float 1.5 to int loses precision@4]
[Implicit conversion from float 1.5 to int loses precision@4]
[Implicit conversion from float 1.5 to int loses precision@4]
i=1
i null 
i true i=1
i "7" i=7
f "x" TypeErrorCannot assign string to property B::$f of type ?float

f 5 f=5.0
f 1.5 f=1.5
f null 
f true f=1.0
f "7" f=7.0
any "x" any='x'
any 5 any=5
any 1.5 any=1.5
any null 
any true any=true
any "7" any='7'
u "x" u='x'
u 5 u=5
u 1.5 u=1
u null 
u true u=1
u "7" u='7'
b "x" b=true
b 5 b=true
b 1.5 b=true
b null TypeErrorCannot assign null to property B::$b of type bool

b true b=true
b "7" b=true
t "x" t='x'
t 5 t='5'
t 1.5 t='1.5'
t null TypeErrorCannot assign null to property B::$t of type string

t true t='1'
t "7" t='7'
n "x" TypeErrorCannot assign string to property B::$n of type int

n 5 n=5
n 1.5 n=1
n null TypeErrorCannot assign null to property B::$n of type int

n true n=1
n "7" n=7
oo=O
oo=Q
oTypeErrorCannot assign B to property B::$o of type ?O

oTypeErrorCannot assign array to property B::$o of type ?O

o
meTypeErrorCannot assign O to property B::$me of type ?B

meTypeErrorCannot assign Q to property B::$me of type ?B

meB:me=B
meTypeErrorCannot assign array to property B::$me of type ?B

me
itTypeErrorCannot assign O to property B::$it of type Traversable|array|null

itTypeErrorCannot assign Q to property B::$it of type Traversable|array|null

itTypeErrorCannot assign B to property B::$it of type Traversable|array|null

itit=array (  0 => 1,)
it
aTypeErrorB::a(): Argument #1 ($v) must be of type array, O given

aTypeErrorB::a(): Argument #1 ($v) must be of type array, Q given

aTypeErrorB::a(): Argument #1 ($v) must be of type array, B given

aa=array (  0 => 1,)
aTypeErrorB::a(): Argument #1 ($v) must be of type array, null given

B:s='abc' any='abc' u='abc' t='abc'
3.5
5
6
f=5.0 any=6
Q
~D ~D ~D ~D ~D ~D ~D ~D ~D ~D u=2999 b=true t='t2999' n=2999
