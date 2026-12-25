--TEST--
Writes that go through __get, __set, ArrayAccess and property hooks
--FILE--
<?php
// Each case runs three times: a later run finds what the first one looked up.
function check(string $name, callable $case): void {
    $outputs = [];
    for ($run = 0; $run < 3; $run++) {
        ob_start();
        try { var_dump($case()); } catch (Throwable $e) { echo $e::class, ': ', $e->getMessage(), "\n"; }
        $outputs[] = preg_replace('/#\d+ /', '', ob_get_clean());
    }
    echo "== $name\n", $outputs[0];
    foreach ($outputs as $run => $output) if ($output !== $outputs[0]) echo "-- run $run differs:\n$output";
}
set_error_handler(function ($level, $message) { echo "[$level: $message]\n"; return true; });
class P { public $u; public int $i=0; public ?string $s=null; public string $str='a'; public float $f=1.5; public array $a=[]; public $std; public readonly int $ro; private $priv=1; protected $prot=[1];
  public int|string $is=1; public bool $b=false; public ?P $p=null; public P $typed; public iterable $it=[]; public static $st=[]; public static int $sti=5; public static ?array $sta=null; public static string $sts='x';
  function setAll($v){ $this->u=$v; $this->a['k']=$v; $this->a['l'][]=$v; $this->a[]=$v; return $this->a; }
  function priv($v){ $this->priv=$v; $this->prot[]=$v; $this->prot['x']['y']['z']=$v; return [$this->priv,$this->prot]; }
}
class M { private $d=[]; public $log=[]; function __get($n){ echo "get $n\n"; return $this->d[$n]??null; } function __set($n,$v){ echo "set $n\n"; $this->d[$n]=$v; } function __isset($n){ echo "isset $n\n"; return isset($this->d[$n]); } function __unset($n){ echo "unset $n\n"; unset($this->d[$n]); } }
class MR { public $d=['x'=>[1]]; function &__get($n){ echo "get $n\n"; return $this->d[$n]; } }
class AA implements ArrayAccess { public $d=[]; function offsetExists(mixed $o):bool{ echo "exists ",var_export($o,true),"\n"; return isset($this->d[$o]); } function offsetGet(mixed $o):mixed{ echo "oget ",var_export($o,true),"\n"; return $this->d[$o]??null; } function offsetSet(mixed $o,mixed $v):void{ echo "oset ",var_export($o,true),"\n"; if($o===null)$this->d[]=$v; else $this->d[$o]=$v; } function offsetUnset(mixed $o):void{ echo "ounset ",var_export($o,true),"\n"; unset($this->d[$o]); } }
class H { public string $n='h' { get { echo "hget\n"; return $this->n; } set(string $v) { echo "hset\n"; $this->n=strtoupper($v); } } public array $arr=[] { get => $this->arr; } }
check('undefined value to magic', function(){ $o=new M; $o->x=$undef; return 1; });
check('undefined value below magic', function(){ $o=new M; $o->x['k']=$undef; return 1; });
check('getter changes the value through a reference', function(){ $v=1; $r=&$v; $o=new class($r){ public $k; function __construct(public &$ref){} function __get($n){ $this->ref=99; return $this->k=new P; } }; unset($o->zz); $o->zz->u=$v; return [$o->k->u,$v]; });
check('getter array access value', function(){ $v=1; $o=new M; $aa=new AA; $o->aa=$aa; $o->aa['q']=$v; return $aa->d; });
check('indirect modification', function(){ $o=new M; $v=1; $o->list=[1]; $o->list[]=$v; return 1; });
check('magic by reference', function(){ $o=new MR; $v=5; $o->x[]=$v; return $o->d; });
check('hook set', function(){ $o=new H; $v='abc'; $o->n=$v; $o->n.='d'; return [$o->n,$v]; });
check('hook array', function(){ $o=new H; $v='abc'; $o->arr[]=$v; });
check('array access writes', function(){ $a=new AA; $v=1; $a['x']=$v; $a[]=$v; $a['x'].='z'; $a['y']??=4; $a['n']['m']=$v; unset($a['x']); return $a->d; });
check('array access object prop', function(){ $o=new P; $o->u=new AA; $v=1; $o->u['x']=$v; $o->u[]=$v; $o->u['x']+=2; return $o->u->d; });
--EXPECT--
== undefined value to magic
[2: Undefined variable $undef]
set x
int(1)
== undefined value below magic
get x
[8: Indirect modification of overloaded property M::$x has no effect]
[2: Undefined variable $undef]
int(1)
== getter changes the value through a reference
array(2) {
  [0]=>
  int(99)
  [1]=>
  int(99)
}
== getter array access value
set aa
get aa
oset 'q'
array(1) {
  ["q"]=>
  int(1)
}
== indirect modification
set list
get list
[8: Indirect modification of overloaded property M::$list has no effect]
int(1)
== magic by reference
get x
array(1) {
  ["x"]=>
  array(2) {
    [0]=>
    int(1)
    [1]=>
    int(5)
  }
}
== hook set
hset
hget
hset
hget
array(2) {
  [0]=>
  string(4) "ABCD"
  [1]=>
  string(3) "abc"
}
== hook array
Error: Indirect modification of H::$arr is not allowed
== array access writes
oset 'x'
oset NULL
oget 'x'
oset 'x'
exists 'y'
oset 'y'
oget 'n'
[8: Indirect modification of overloaded element of AA has no effect]
ounset 'x'
array(2) {
  [0]=>
  int(1)
  ["y"]=>
  int(4)
}
== array access object prop
oset 'x'
oset NULL
oget 'x'
oset 'x'
array(2) {
  ["x"]=>
  int(3)
  [0]=>
  int(1)
}
