--TEST--
self, static and parent as return types in a class and its child
--FILE--
<?php
class D{public $n;function __construct($n){$this->n=$n;}function __destruct(){echo "~{$this->n} ";}}
interface I{} class A implements I{public $v=1;} class B extends A{} class C{}
function say($x){ if(is_object($x)) echo get_class($x)," "; else {echo json_encode($x)," ";} }
function tryit($f){ try{ say($f()); }catch(Throwable $e){ echo get_class($e),": ",preg_replace('~(, called)? in /\S+( on line \d+)?~','',$e->getMessage()),"@",$e->getLine()," "; } }
class R{function a():self{$q=1;return $this;}
function b():static{$q=1;return $this;}
function c($o):self{$q=1;return $o;}
function d($o):static{$q=1;return $o;}
static function e():static{$q=1;return new static;}
static function f($o):static{$q=1;return $o;}}
class S extends R{function g($o):parent{$q=1;return $o;}}
foreach([new R,new S] as $o){for($i=0;$i<30;$i++){$x=$o->a()->b()->a();$y=$o::e();}
say($x);say($y);}
$r=new R;$s=new S; tryit(fn()=>$r->c($s)); tryit(fn()=>$r->d($s)); tryit(fn()=>$s->c($r)); tryit(fn()=>$s->d($r)); tryit(fn()=>S::f($r)); tryit(fn()=>R::f($s)); tryit(fn()=>$s->g($r)); tryit(fn()=>$s->g(new C)); tryit(fn()=>$s->a()->c(new A));
$x=null; echo "|\n";
--EXPECT--
R R S S S S R TypeError: R::d(): Return value must be of type S, R returned@9 TypeError: R::f(): Return value must be of type S, R returned@11 S R TypeError: S::g(): Return value must be of type R, C returned@12 TypeError: R::c(): Return value must be of type R, A returned@8 |
