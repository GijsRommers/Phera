--TEST--
Assignments to elements: levels that are missing, null or something else, strings, a full array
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
check('undefined value in property element', function(){ $o=new P; $o->a['x']=$undef; return $o->a; });
check('undefined value and undefined key', function(){ $o=new P; $o->a[$k]=$undef; return $o->a; });
check('readonly element', function(){ $o=new class(1){ public function __construct(public readonly int $x, public readonly array $a=[1]){} }; $v=2; $o->a[]=$v; });
check('private element outside', function(){ $o=new P; $v=2; $o->prot[]=$v; });
check('setAll', fn()=>(new P)->setAll('v'));
check('priv', fn()=>(new P)->priv('v'));
check('nested create', function(){ $a=[]; $v=1; $a['x']['y']['z']=$v; $a['x']['y'][]=$v; $a['n']=null; $a['n']['m']=$v; $a['n']['l'][]=$v; return $a; });
check('null property', function(){ $o=new P; $v=1; $o->u['a']['b']=$v; $o->u['a'][]=$v; return $o->u; });
check('null typed property', function(){ $o=new P; $v=1; $o->s['a']=$v; return $o->s; });
check('false', function(){ $a=['f'=>false]; $v=1; $a['f']['x']=$v; return $a; });
check('scalar as array', function(){ $a=['f'=>5]; $v=1; $a['f']['x']=$v; return $a; });
check('string offset', function(){ $a=['f'=>'abc']; $v='Z'; $a['f'][1]=$v; $a['f'][5]=$v; return $a; });
check('string append', function(){ $a=['f'=>'abc']; $v='Z'; $a['f'][]=$v; return $a; });
check('string read', function(){ $s='abc'; return [$s[0],$s[-1],$s['1'],isset($s[5]),isset($s['x']),$s[7]]; });
check('string bad offset', function(){ $s='abc'; return $s['x']; });
check('null local', function(){ $a=null; $v=1; $a['x'][]=$v; return $a; });
check('undef local', function(){ $v=1; $a['x'][]=$v; return $a; });
check('int local', function(){ $a=5; $v=1; $a['x']=$v; return $a; });
check('occupied', function(){ $a=[PHP_INT_MAX=>1]; $v=1; $a[]=$v; });
check('occupied nested', function(){ $a=['k'=>[PHP_INT_MAX=>1]]; $v=1; $a['k'][]=$v; });
check('occupied prop', function(){ $o=new P; $o->a=[PHP_INT_MAX=>1]; $v=1; $o->a[]=$v; });
check('holes', function(){ $a=[1,2,3,4]; unset($a[1]); $a[1]='again'; unset($a[3]); $a[]='five'; $b=[]; for($i=0;$i<20;$i++){ $b["k$i"]=$i; } for($i=0;$i<18;$i++){ unset($b["k$i"]); } $b['k3']='back'; $b['k19']='same'; $b[7]=1; $b[]=2; $b['-3']=3; $b[]=4; return [$a,$b]; });
check('negative', function(){ $a=[]; $a[-5]=1; $a[]=2; $b[-3]['x']=1; $b[]=1; $c=[3=>'x']; $c[4]='y'; $c[2]='z'; $c[]='n'; return [$a,$b,$c]; });
--EXPECT--
== undefined value in property element
[2: Undefined variable $undef]
array(1) {
  ["x"]=>
  NULL
}
== undefined value and undefined key
[2: Undefined variable $k]
[8192: Using null as an array offset is deprecated, use an empty string instead]
[2: Undefined variable $undef]
array(1) {
  [""]=>
  NULL
}
== readonly element
Error: Cannot indirectly modify readonly property class@anonymous::$a
== private element outside
Error: Cannot access protected property P::$prot
== setAll
array(3) {
  ["k"]=>
  string(1) "v"
  ["l"]=>
  array(1) {
    [0]=>
    string(1) "v"
  }
  [0]=>
  string(1) "v"
}
== priv
array(2) {
  [0]=>
  string(1) "v"
  [1]=>
  array(3) {
    [0]=>
    int(1)
    [1]=>
    string(1) "v"
    ["x"]=>
    array(1) {
      ["y"]=>
      array(1) {
        ["z"]=>
        string(1) "v"
      }
    }
  }
}
== nested create
array(2) {
  ["x"]=>
  array(1) {
    ["y"]=>
    array(2) {
      ["z"]=>
      int(1)
      [0]=>
      int(1)
    }
  }
  ["n"]=>
  array(2) {
    ["m"]=>
    int(1)
    ["l"]=>
    array(1) {
      [0]=>
      int(1)
    }
  }
}
== null property
array(1) {
  ["a"]=>
  array(2) {
    ["b"]=>
    int(1)
    [0]=>
    int(1)
  }
}
== null typed property
TypeError: Cannot auto-initialize an array inside property P::$s of type ?string
== false
[8192: Automatic conversion of false to array is deprecated]
array(1) {
  ["f"]=>
  array(1) {
    ["x"]=>
    int(1)
  }
}
== scalar as array
Error: Cannot use a scalar value as an array
== string offset
array(1) {
  ["f"]=>
  string(6) "aZc  Z"
}
== string append
Error: [] operator not supported for strings
== string read
[2: Uninitialized string offset 7]
array(6) {
  [0]=>
  string(1) "a"
  [1]=>
  string(1) "c"
  [2]=>
  string(1) "b"
  [3]=>
  bool(false)
  [4]=>
  bool(false)
  [5]=>
  string(0) ""
}
== string bad offset
TypeError: Cannot access offset of type string on string
== null local
array(1) {
  ["x"]=>
  array(1) {
    [0]=>
    int(1)
  }
}
== undef local
array(1) {
  ["x"]=>
  array(1) {
    [0]=>
    int(1)
  }
}
== int local
Error: Cannot use a scalar value as an array
== occupied
Error: Cannot add element to the array as the next element is already occupied
== occupied nested
Error: Cannot add element to the array as the next element is already occupied
== occupied prop
Error: Cannot add element to the array as the next element is already occupied
== holes
array(2) {
  [0]=>
  array(4) {
    [0]=>
    int(1)
    [2]=>
    int(3)
    [1]=>
    string(5) "again"
    [4]=>
    string(4) "five"
  }
  [1]=>
  array(7) {
    ["k18"]=>
    int(18)
    ["k19"]=>
    string(4) "same"
    ["k3"]=>
    string(4) "back"
    [7]=>
    int(1)
    [8]=>
    int(2)
    [-3]=>
    int(3)
    [9]=>
    int(4)
  }
}
== negative
array(3) {
  [0]=>
  array(2) {
    [-5]=>
    int(1)
    [-4]=>
    int(2)
  }
  [1]=>
  array(2) {
    [-3]=>
    array(1) {
      ["x"]=>
      int(1)
    }
    [-2]=>
    int(1)
  }
  [2]=>
  array(4) {
    [3]=>
    string(1) "x"
    [4]=>
    string(1) "y"
    [2]=>
    string(1) "z"
    [5]=>
    string(1) "n"
  }
}
