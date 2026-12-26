--TEST--
Such methods with unset, lazy, hooked, static and private properties
--FILE--
<?php
ob_start(fn($text) => str_replace([__FILE__, __DIR__ . '/'], ['FILE', ''], $text));
class R { protected $d = ['a' => 1]; function __get($k) { return $this->d[$k] ?? null; } function __isset($k) { return isset($this->d[$k]); } function __set($k, $v) { $this->d[$k] = $v; } function rm() { unset($this->d); return $this; } }
$o = (new R)->rm(); try { var_dump($o->a, isset($o->a), $o->a ?? 'q'); $o->a = 5; var_dump($o->a, $o); } catch (Throwable $e) { echo $e->getMessage(), "\n"; }
class L { protected $d = ['a' => 1]; public $p; function __get($k) { return $this->d[$k] ?? null; } function __isset($k) { return isset($this->d[$k]); } function __set($k, $v) { $this->d[$k] = $v; } }
$l = (new ReflectionClass('L'))->newLazyGhost(function ($o) { echo "[init]"; }); var_dump($l->a); $l->b = 2; var_dump($l->b);
$p = (new ReflectionClass('L'))->newLazyProxy(function ($o) { echo "[proxy]"; return new L; }); var_dump(isset($p->a)); $p->b = 3; var_dump($p->b, $p->a ?? 0);
$l = new L; $l->p = 1; unset($l->p); var_dump($l->p); $l->p = 7; var_dump($l->p, isset($l->p)); print_r($l);
foreach ([1, 2, 3] as $i) { $l->{"dyn$i"} = $i; $l->{$i} = "n$i"; var_dump($l->{"dyn$i"}, $l->{$i}); }
class Big { protected $d = []; function __set($k, $v) { $this->d[$k] = $v; } function __get($k) { return $this->d[$k]; } function it() { foreach ($this->d as $k => $v) { $this->{"x$k"} = $v; echo $k, ' '; } foreach ($this->d as $k => &$v) { $v = $v . '!'; if (strlen($k) < 3) $this->{"yy$k"} = 'new'; echo $k, ' '; } return $this->d; } }
$b = new Big; $b->a = 1; $b->b = 2; var_dump($b->it());
function gen(R $r) { while (true) { $r->tick = yield $r->tick; } } $r = new R; $g = gen($r); $g->current(); $g->send(5); echo $g->send(6), "\n";
class Hook { protected array $d { get { echo '[hook]'; return ['a' => 'hooked']; } set { echo '[sh]'; } } function __get($k) { return $this->d[$k] ?? null; } }
$h = new Hook; var_dump($h->a); abstract class St { static protected $d = ['a' => 's']; } class St2 extends St { function __get($k) { return static::$d[$k] ?? null; } } var_dump((new St2)->a);
trait Tr { private $d = ['a' => 'tr']; function __get($k) { return $this->d[$k] ?? null; } } class U1 { use Tr; } class U2 extends U1 { use Tr; private $e; function own() { return $this->a; } } var_dump((new U1)->a, (new U2)->own());
$or = new R; $f = function () { return $this->a; }; var_dump($f->call($or), Closure::bind(fn() => $this->d, $or, R::class)());
--EXPECT--
NULL
bool(false)
string(1) "q"

Notice: Indirect modification of overloaded property R::$d has no effect in FILE on line 3
NULL
object(R)#2 (0) {
}
[init]int(1)
int(2)
[proxy]bool(true)
int(3)
int(1)
NULL
int(7)
bool(true)
L Object
(
    [d:protected] => Array
        (
            [a] => 1
            [p] => 7
        )

)
int(1)
string(2) "n1"
int(2)
string(2) "n2"
int(3)
string(2) "n3"
a b a b xa xb yya yyb yyxa yyxb array(8) {
  ["a"]=>
  string(2) "1!"
  ["b"]=>
  string(2) "2!"
  ["xa"]=>
  string(2) "1!"
  ["xb"]=>
  string(2) "2!"
  ["yya"]=>
  string(4) "new!"
  ["yyb"]=>
  string(4) "new!"
  ["yyxa"]=>
  string(4) "new!"
  ["yyxb"]=>
  string(4) "new!"
}
6
[hook]string(6) "hooked"
string(1) "s"
string(2) "tr"
string(2) "tr"
int(1)
array(1) {
  ["a"]=>
  int(1)
}
