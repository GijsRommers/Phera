--TEST--
Writes to places that are references, and with keys and values that are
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
check('refs in arrays', function(){ $x=1; $a=['r'=>&$x,'p'=>1]; $b=$a; $a['r']=5; $a['r']++; $a['r'].='s'; $a['p']=2; $n=['l'=>&$a]; $n['l']['new']=7; $n['l']['r']='via'; return [$x,$a,$b,$n]; });
check('ref once held', function(){ $a=[1,2,3]; foreach($a as &$v){} unset($v); $a[1]=5; $a[1]+=1; $a[2].='x'; $b=$a; $a[0]=9; return [$a,$b]; });
check('ref still held', function(){ $a=[1,2,3]; foreach($a as &$v){} $a[2]=5; $a[2]+=1; $b=$a; $v=100; $b[2]=7; return [$a,$b,$v]; });
check('ref prop', function(){ $o=new P; $r=&$o->i; $v=5; $o->i=$v; $o->i+=2; try{$r='abc';}catch(Throwable $e){echo $e->getMessage(),"\n";} $q=&$o->a; $q['z']=1; $o->a['y']=2; $o->a['y'].='k'; $s=&$o->str; $o->str.='pp'; $w=[1]; $o->str=$v; return [$r,$q,$o,$s]; });
check('ref prop element', function(){ $o=new P; $o->a=[1,2]; $r=&$o->a[0]; $v=9; $o->a[0]=$v; $o->a[0]++; $c=$o->a; $r=50; return [$o->a,$c]; });
check('ref key', function(){ $k='kk'; $r=&$k; $a=[]; $o=new P; $a[$k]=1; $a[$k]++; $a['x'][$k]=2; $o->a[$k]=3; $o->a[$k].='s'; unset($a[$k]); $k=5; $a[$k]=6; return [$a,$o->a]; });
check('ref value', function(){ $k='kk'; $r=&$k; $a=[]; $o=new P; $a[]=$k; $a['q']=$k; $o->u=$k; $o->a['m'][]=$k; $r='changed'; return [$a,$o->u,$o->a]; });
check('array by ref param', function(){ $f=function(array &$a,$v){ $a['x']=$v; $a['y'][]=$v; $a['c']??=0; $a['c']++; $a['s']??=''; $a['s'].=$v; unset($a['x']); }; $z=[]; $c=$z; $f($z,'v'); $c=$z; $f($z,'w'); return [$z,$c]; });
check('contains itself', function(){ $a=['v'=>1]; $a['self']=&$a; $a['self']['v']=2; $a['self']['self']['w']=3; $a['self']['self']['v']+=5; return [$a['v'],$a['w'],count($a)]; });
--EXPECT--
== refs in arrays
array(4) {
  [0]=>
  string(3) "via"
  [1]=>
  array(3) {
    ["r"]=>
    &string(3) "via"
    ["p"]=>
    int(2)
    ["new"]=>
    int(7)
  }
  [2]=>
  array(2) {
    ["r"]=>
    &string(3) "via"
    ["p"]=>
    int(1)
  }
  [3]=>
  array(1) {
    ["l"]=>
    array(3) {
      ["r"]=>
      &string(3) "via"
      ["p"]=>
      int(2)
      ["new"]=>
      int(7)
    }
  }
}
== ref once held
array(2) {
  [0]=>
  array(3) {
    [0]=>
    int(9)
    [1]=>
    int(6)
    [2]=>
    string(2) "3x"
  }
  [1]=>
  array(3) {
    [0]=>
    int(1)
    [1]=>
    int(6)
    [2]=>
    string(2) "3x"
  }
}
== ref still held
array(3) {
  [0]=>
  array(3) {
    [0]=>
    int(1)
    [1]=>
    int(2)
    [2]=>
    &int(7)
  }
  [1]=>
  array(3) {
    [0]=>
    int(1)
    [1]=>
    int(2)
    [2]=>
    &int(7)
  }
  [2]=>
  int(7)
}
== ref prop
Cannot assign string to reference held by property P::$i of type int
array(4) {
  [0]=>
  int(7)
  [1]=>
  array(2) {
    ["z"]=>
    int(1)
    ["y"]=>
    string(2) "2k"
  }
  [2]=>
  object(P)(13) {
    ["u"]=>
    NULL
    ["i"]=>
    int(7)
    ["s"]=>
    NULL
    ["str"]=>
    string(1) "5"
    ["f"]=>
    float(1.5)
    ["a"]=>
    array(2) {
      ["z"]=>
      int(1)
      ["y"]=>
      string(2) "2k"
    }
    ["std"]=>
    NULL
    ["ro"]=>
    uninitialized(int)
    ["priv":"P":private]=>
    int(1)
    ["prot":protected]=>
    array(1) {
      [0]=>
      int(1)
    }
    ["is"]=>
    int(1)
    ["b"]=>
    bool(false)
    ["p"]=>
    NULL
    ["typed"]=>
    uninitialized(P)
    ["it"]=>
    array(0) {
    }
  }
  [3]=>
  string(1) "5"
}
== ref prop element
array(2) {
  [0]=>
  array(2) {
    [0]=>
    int(50)
    [1]=>
    int(2)
  }
  [1]=>
  array(2) {
    [0]=>
    int(50)
    [1]=>
    int(2)
  }
}
== ref key
array(2) {
  [0]=>
  array(2) {
    ["x"]=>
    array(1) {
      ["kk"]=>
      int(2)
    }
    [5]=>
    int(6)
  }
  [1]=>
  array(1) {
    ["kk"]=>
    string(2) "3s"
  }
}
== ref value
array(3) {
  [0]=>
  array(2) {
    [0]=>
    string(2) "kk"
    ["q"]=>
    string(2) "kk"
  }
  [1]=>
  string(2) "kk"
  [2]=>
  array(1) {
    ["m"]=>
    array(1) {
      [0]=>
      string(2) "kk"
    }
  }
}
== array by ref param
array(2) {
  [0]=>
  array(3) {
    ["y"]=>
    array(2) {
      [0]=>
      string(1) "v"
      [1]=>
      string(1) "w"
    }
    ["c"]=>
    int(2)
    ["s"]=>
    string(2) "vw"
  }
  [1]=>
  array(3) {
    ["y"]=>
    array(1) {
      [0]=>
      string(1) "v"
    }
    ["c"]=>
    int(1)
    ["s"]=>
    string(1) "v"
  }
}
== contains itself
array(3) {
  [0]=>
  int(7)
  [1]=>
  int(3)
  [2]=>
  int(3)
}
