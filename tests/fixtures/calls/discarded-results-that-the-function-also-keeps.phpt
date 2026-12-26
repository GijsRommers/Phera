--TEST--
An unused result goes before $this when the function holds it twice
--FILE--
<?php
ob_start(fn($text) => str_replace([__FILE__, __DIR__ . '/'], ['FILE', ''], $text));
class D{public $o;public $l=[];function __construct(public $n){}function __destruct(){echo "~$this->n ";}
function two($a){$b=$a;return $a;}function obj($o){$b=$o;return $o;}function cat($a){$b=[$a];return $a;}
function me(){return $this;}function set($o){$this->o=$o;return $this;}function add($o){$this->l[]=$o;return $this->l;}
function get(){return $this->o;}function mix(...$a){$q=new D("q");$c=$a;return $c;}
static function st($a){$q=new D("q");$b=$a;return $b;}function typed(array $a):array{$b=$a;return $a;}
function self(D $o):static{$x=$o;return $this;}function nest($a){$c=$a;return $this->two($a);}
function byref(&$a){$b=$a;return $a;}function fin($a){try{$b=$a;return $a;}finally{echo "fin ";}}}
function two($a,$q){$b=$a;return $a;}
 function rtwo($a,$q){$b=$a;return $b;}
 function tmp($a,$q){$b=[$a]; return [$a];}
function mid($q,$a,$r){$b=$a;return $a;}
 function un($a){$b=$a;unset($a);return $b;}
(new D(3))->two([new D(4)]);
echo "| 1\n";
(new D(3))->obj(new D(4));
echo "| 2\n";
(new D(3))->cat([new D(4)]);
echo "| 3\n";
two([new D(4)],new D(5));
echo "| 4\n";
rtwo([new D(4)],new D(5));
echo "| 5\n";
tmp(new D(4),new D(5));
echo "| 6\n";
$c=function($a){$b=$a;return $a;};
$c([new D(4)]);
echo "| 7\n";
(function($a){$b=$a;return $a;})->bindTo(new D(3))([new D(4)]);
echo "| 8\n";
$k=(new D(3))->two([new D(4)]);
echo "k ";
$k=null;
echo "| 9\n";
(new D(3))->me();
echo "| 10\n";
(new D(3))->set(new D(4));
echo "| 11\n";
(new D(3))->set(new D(4))->set(new D(5))->me();
echo "| 12\n";
(new D(3))->add(new D(4));
echo "| 13\n";
(new D(3))->set(new D(4))->get();
echo "| 14\n";
(new D(3))->mix(new D(4),new D(5));
echo "| 15\n";
D::st([new D(4)]);
echo "| 16\n";
(new D(3))->typed([new D(4)]);
echo "| 17\n";
(new D(3))->self(new D(4));
echo "| 18\n";
(new D(3))->nest([new D(4)]);
echo "| 19\n";
$z=[new D(4)];
(new D(3))->byref($z);
echo "k ";
$z=null;
echo "| 20\n";
(new D(3))->fin([new D(4)]);
echo "| 21\n";
mid(new D(1),[new D(2)],new D(3));
echo "| 22\n";
un([new D(4)]);
echo "| 23\n";
$o=new D(9);
for($i=0;$i<3;$i++){$o->set(new D($i));echo "s ";(new D("t$i"))->two([$o,new D("u$i")]);echo "e ";}
echo "| 24\n";
$o->two([new D(4)]);
echo "| 25\n";
$o=null;
echo "| 26\n";
--EXPECT--
~4 ~3 | 1
~4 ~3 | 2
~4 ~3 | 3
~5 ~4 | 4
~5 ~4 | 5
~5 ~4 | 6
~4 | 7
~4 ~3 | 8
~3 k ~4 | 9
~3 | 10
~3 ~4 | 11
~4 ~3 ~5 | 12
~3 ~4 | 13
~3 ~4 | 14
~q ~4 ~5 ~3 | 15
~q ~4 | 16
~4 ~3 | 17
~4 ~3 | 18
~4 ~3 | 19
~3 k ~4 | 20
fin ~4 ~3 | 21
~1 ~3 ~2 | 22
~4 | 23
s ~u0 ~t0 e ~0 s ~u1 ~t1 e ~1 s ~u2 ~t2 e | 24
~4 | 25
~9 ~2 | 26
