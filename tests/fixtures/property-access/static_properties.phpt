--TEST--
Static properties: read, written, changed in place, typed, late bound
--FILE--
<?php
// Each case runs three times: a later run finds what the first one looked up.
function check(string $name, callable $case): void {
    $outputs = [];
    for ($run = 0; $run < 3; $run++) {
        ob_start();
        try { var_dump($case($run)); } catch (Throwable $e) { echo $e::class, ': ', $e->getMessage(), "\n"; }
        $outputs[] = preg_replace('/#\d+ /', '', ob_get_clean());
    }
    echo "== $name\n", $outputs[0];
    foreach ($outputs as $run => $output) if ($output !== $outputs[0]) echo "-- run $run\n$output";
}
set_error_handler(function ($level, $message) { echo "[$level: $message]\n"; return true; });
class D { function __construct(public $n){} function __destruct(){ echo "~{$this->n}\n"; } }
class A { public static $u; public static int $n=1; public static ?string $s=null; public static float $f=1.5; public static array $arr=['a'=>['b'=>1]]; protected static $prot='p'; private static $priv='A'; public static ?A $inst=null; public static int|string $is=1; public static int $un;
 public $p=1; public int $i=1; public ?array $m=null; public array $list=[]; public float $fl=1; protected $q='q'; private $r='Ar'; public readonly array $ro; public $nested=['x'=>['y'=>['z'=>1]]]; public ?A $next=null; public string $str='s';
 function __construct(){ $this->ro=['k'=>1]; }
 static function g(){ return self::$inst ??= new static; }
 static function priv(){ return self::$priv; } static function late(){ return static::$prot; }
 function r(){ return $this->r; } function setr($v){ $this->r=$v; return $this->r; } function q(){ return $this->q; }
 function idx($k){ return $this->nested[$k]['y'] ?? 'none'; } function idxr($k){ return $this->nested[$k]['y']; }
 function add($k,$v){ $this->list[$k][]=$v; return $this->list; } function ro($k){ return $this->ro[$k]; } function setro(){ $this->ro['z']=1; }
 function bump($k){ $this->list[$k] ??= 0; $this->list[$k]++; $this->list[$k]+=2; return $this->list[$k]; }
 static function sbump($k){ self::$arr[$k] = (self::$arr[$k] ?? 0) + 1; self::$arr[$k]++; self::$arr[$k]*=2; self::$n++; ++self::$n; self::$n+=3; $x=self::$n--; return [self::$arr,self::$n,$x]; }
 function cl(){ return function($v){ $this->r=$v; $this->list['c'][]=$v; self::$priv=$v; return [$this->r,$this->list['c'],self::$priv]; }; }
}
class B extends A { protected static $prot='pB'; private $r='Br'; protected $q='qB'; public $extra=2; function br(){ return $this->r; } static function par(){ return parent::$prot.self::$prot.static::$prot; } }
trait T { public static $ts=0; public $tp=0; static function ti(){ return ++self::$ts; } function pi(){ $this->tp++; $this->tp+=1; return [$this->tp,self::$ts]; } } class T1 { use T; } class T2 { use T; }
class Par { static $shared=[]; static function put($k,$v){ static::$shared[$k]=$v; self::$shared["s$k"]=$v; return static::$shared; } } class C1 extends Par {} class C2 extends Par { static $shared=['own'=>1]; }

check('static read', function() use($a){ return [A::$u,A::$n,A::$s,A::$f,A::$arr['a']['b'],A::$arr['a'],A::priv(),A::late(),B::late(),B::par(),A::$arr['zz']??'d',isset(A::$arr['a']['b']),isset(A::$arr['a']['c']),isset(A::$u),empty(A::$n)]; });
check('static missing', function(){ return [A::$arr['nope'],A::$arr['a']['nope'],A::$n['x'],A::$n['x']??1]; });
check('static uninit', function($i){ if($i==2) A::$un=5; return A::$un; });
check('static vis', function(){ return A::$priv; });
check('static prot', function(){ return A::$prot; });
check('static undeclared', function(){ return A::$zip; });
check('static write', function($i){ A::$u=$i; A::$n=$i; A::$s="s$i"; A::$f=$i; A::$is="x$i"; A::$is=$i; A::$arr['w'][$i]=$i; A::$arr['l'][]=$i; return [A::$u,A::$n,A::$s,A::$f,A::$is,A::$arr]; });
check('static type err', function(){ A::$n='abc'; });
check('static coerced', function(){ A::$n='12'; return A::$n; });
check('static null err', function(){ A::$arr=null; });
check('static ref', function($i){ $r=&A::$u; $r=[$i]; A::$u[]=1; A::$u['k']['z']=$i; $c=A::$u; $r='x'; return [$c,A::$u]; });
check('static typed ref', function($i){ $r=&A::$n; $r=$i; A::$n+=5; try{ $r='q'; }catch(TypeError $e){ echo $e->getMessage(),"\n"; } A::$n=9; return [$r,A::$n]; });
check('static incdec', function($i){ return A::sbump("k$i"); });
check('static overflow', function(){ A::$n=PHP_INT_MAX; A::$n++; return A::$n; });
check('static inc null', function(){ A::$u=null; A::$u++; $x=A::$u; A::$u--; A::$u.='z'; A::$s.='tail'; A::$f+=1; A::$f*=1.5; A::$n=5; A::$n/=2; return [$x,A::$u,A::$s,A::$f,A::$n]; });
check('static destructor', function($i){ A::$u=new D("a$i"); A::$u=new D("b$i"); echo "x\n"; A::$u=[new D("c$i")]; echo "y\n"; A::$u['q']=new D("d$i"); A::$u['q']=1; echo "z\n"; A::$u=null; echo "w\n"; });
check('static self assign', function($i){ A::$u=[1]; A::$u[]=A::$u; A::$u['s']=A::$u; $x=A::$u; A::$u[0]=2; return [$x,A::$u]; });
check('singleton', function(){ return get_class(A::g()) . (A::g()===A::g()?'same':'diff'); });
check('trait', function(){ T1::ti(); T1::ti(); T2::ti(); static $x,$y; $x??=new T1; $y??=new T2; return [T1::ti(),T2::ti(),$x->pi(),$y->pi(),T1::$ts]; });
check('late', function($i){ return [Par::put($i,1),C1::put("c$i",2),C2::put("d$i",3),Par::$shared,C2::$shared]; });
--EXPECT--
[2: Undefined variable $a]
== static read
array(15) {
  [0]=>
  NULL
  [1]=>
  int(1)
  [2]=>
  NULL
  [3]=>
  float(1.5)
  [4]=>
  int(1)
  [5]=>
  array(1) {
    ["b"]=>
    int(1)
  }
  [6]=>
  string(1) "A"
  [7]=>
  string(1) "p"
  [8]=>
  string(2) "pB"
  [9]=>
  string(5) "ppBpB"
  [10]=>
  string(1) "d"
  [11]=>
  bool(true)
  [12]=>
  bool(false)
  [13]=>
  bool(false)
  [14]=>
  bool(false)
}
== static missing
[2: Undefined array key "nope"]
[2: Undefined array key "nope"]
[2: Trying to access array offset on int]
array(4) {
  [0]=>
  NULL
  [1]=>
  NULL
  [2]=>
  NULL
  [3]=>
  int(1)
}
== static uninit
Error: Typed static property A::$un must not be accessed before initialization
-- run 2
int(5)
== static vis
Error: Cannot access private property A::$priv
== static prot
Error: Cannot access protected property A::$prot
== static undeclared
Error: Access to undeclared static property A::$zip
== static write
array(6) {
  [0]=>
  int(0)
  [1]=>
  int(0)
  [2]=>
  string(2) "s0"
  [3]=>
  float(0)
  [4]=>
  int(0)
  [5]=>
  array(3) {
    ["a"]=>
    array(1) {
      ["b"]=>
      int(1)
    }
    ["w"]=>
    array(1) {
      [0]=>
      int(0)
    }
    ["l"]=>
    array(1) {
      [0]=>
      int(0)
    }
  }
}
-- run 1
array(6) {
  [0]=>
  int(1)
  [1]=>
  int(1)
  [2]=>
  string(2) "s1"
  [3]=>
  float(1)
  [4]=>
  int(1)
  [5]=>
  array(3) {
    ["a"]=>
    array(1) {
      ["b"]=>
      int(1)
    }
    ["w"]=>
    array(2) {
      [0]=>
      int(0)
      [1]=>
      int(1)
    }
    ["l"]=>
    array(2) {
      [0]=>
      int(0)
      [1]=>
      int(1)
    }
  }
}
-- run 2
array(6) {
  [0]=>
  int(2)
  [1]=>
  int(2)
  [2]=>
  string(2) "s2"
  [3]=>
  float(2)
  [4]=>
  int(2)
  [5]=>
  array(3) {
    ["a"]=>
    array(1) {
      ["b"]=>
      int(1)
    }
    ["w"]=>
    array(3) {
      [0]=>
      int(0)
      [1]=>
      int(1)
      [2]=>
      int(2)
    }
    ["l"]=>
    array(3) {
      [0]=>
      int(0)
      [1]=>
      int(1)
      [2]=>
      int(2)
    }
  }
}
== static type err
TypeError: Cannot assign string to property A::$n of type int
== static coerced
int(12)
== static null err
TypeError: Cannot assign null to property A::$arr of type array
== static ref
array(2) {
  [0]=>
  array(3) {
    [0]=>
    int(0)
    [1]=>
    int(1)
    ["k"]=>
    array(1) {
      ["z"]=>
      int(0)
    }
  }
  [1]=>
  string(1) "x"
}
-- run 1
array(2) {
  [0]=>
  array(3) {
    [0]=>
    int(1)
    [1]=>
    int(1)
    ["k"]=>
    array(1) {
      ["z"]=>
      int(1)
    }
  }
  [1]=>
  string(1) "x"
}
-- run 2
array(2) {
  [0]=>
  array(3) {
    [0]=>
    int(2)
    [1]=>
    int(1)
    ["k"]=>
    array(1) {
      ["z"]=>
      int(2)
    }
  }
  [1]=>
  string(1) "x"
}
== static typed ref
Cannot assign string to reference held by property A::$n of type int
array(2) {
  [0]=>
  int(9)
  [1]=>
  int(9)
}
== static incdec
array(3) {
  [0]=>
  array(4) {
    ["a"]=>
    array(1) {
      ["b"]=>
      int(1)
    }
    ["w"]=>
    array(3) {
      [0]=>
      int(0)
      [1]=>
      int(1)
      [2]=>
      int(2)
    }
    ["l"]=>
    array(3) {
      [0]=>
      int(0)
      [1]=>
      int(1)
      [2]=>
      int(2)
    }
    ["k0"]=>
    int(4)
  }
  [1]=>
  int(13)
  [2]=>
  int(14)
}
-- run 1
array(3) {
  [0]=>
  array(5) {
    ["a"]=>
    array(1) {
      ["b"]=>
      int(1)
    }
    ["w"]=>
    array(3) {
      [0]=>
      int(0)
      [1]=>
      int(1)
      [2]=>
      int(2)
    }
    ["l"]=>
    array(3) {
      [0]=>
      int(0)
      [1]=>
      int(1)
      [2]=>
      int(2)
    }
    ["k0"]=>
    int(4)
    ["k1"]=>
    int(4)
  }
  [1]=>
  int(17)
  [2]=>
  int(18)
}
-- run 2
array(3) {
  [0]=>
  array(6) {
    ["a"]=>
    array(1) {
      ["b"]=>
      int(1)
    }
    ["w"]=>
    array(3) {
      [0]=>
      int(0)
      [1]=>
      int(1)
      [2]=>
      int(2)
    }
    ["l"]=>
    array(3) {
      [0]=>
      int(0)
      [1]=>
      int(1)
      [2]=>
      int(2)
    }
    ["k0"]=>
    int(4)
    ["k1"]=>
    int(4)
    ["k2"]=>
    int(4)
  }
  [1]=>
  int(21)
  [2]=>
  int(22)
}
== static overflow
TypeError: Cannot increment a reference held by property A::$n of type int past its maximal value
== static inc null
[8192: Implicit conversion from float 2.5 to int loses precision]
array(5) {
  [0]=>
  int(1)
  [1]=>
  string(2) "0z"
  [2]=>
  string(6) "s2tail"
  [3]=>
  float(4.5)
  [4]=>
  int(2)
}
-- run 1
[8192: Implicit conversion from float 2.5 to int loses precision]
array(5) {
  [0]=>
  int(1)
  [1]=>
  string(2) "0z"
  [2]=>
  string(10) "s2tailtail"
  [3]=>
  float(8.25)
  [4]=>
  int(2)
}
-- run 2
[8192: Implicit conversion from float 2.5 to int loses precision]
array(5) {
  [0]=>
  int(1)
  [1]=>
  string(2) "0z"
  [2]=>
  string(14) "s2tailtailtail"
  [3]=>
  float(13.875)
  [4]=>
  int(2)
}
== static destructor
~a0
x
~b0
y
~d0
z
~c0
w
NULL
-- run 1
~a1
x
~b1
y
~d1
z
~c1
w
NULL
-- run 2
~a2
x
~b2
y
~d2
z
~c2
w
NULL
== static self assign
array(2) {
  [0]=>
  array(3) {
    [0]=>
    int(1)
    [1]=>
    array(1) {
      [0]=>
      int(1)
    }
    ["s"]=>
    array(2) {
      [0]=>
      int(1)
      [1]=>
      array(1) {
        [0]=>
        int(1)
      }
    }
  }
  [1]=>
  array(3) {
    [0]=>
    int(2)
    [1]=>
    array(1) {
      [0]=>
      int(1)
    }
    ["s"]=>
    array(2) {
      [0]=>
      int(1)
      [1]=>
      array(1) {
        [0]=>
        int(1)
      }
    }
  }
}
== singleton
string(5) "Asame"
== trait
array(5) {
  [0]=>
  int(3)
  [1]=>
  int(2)
  [2]=>
  array(2) {
    [0]=>
    int(2)
    [1]=>
    int(3)
  }
  [3]=>
  array(2) {
    [0]=>
    int(2)
    [1]=>
    int(2)
  }
  [4]=>
  int(3)
}
-- run 1
array(5) {
  [0]=>
  int(6)
  [1]=>
  int(4)
  [2]=>
  array(2) {
    [0]=>
    int(4)
    [1]=>
    int(6)
  }
  [3]=>
  array(2) {
    [0]=>
    int(4)
    [1]=>
    int(4)
  }
  [4]=>
  int(6)
}
-- run 2
array(5) {
  [0]=>
  int(9)
  [1]=>
  int(6)
  [2]=>
  array(2) {
    [0]=>
    int(6)
    [1]=>
    int(9)
  }
  [3]=>
  array(2) {
    [0]=>
    int(6)
    [1]=>
    int(6)
  }
  [4]=>
  int(9)
}
== late
array(5) {
  [0]=>
  array(2) {
    [0]=>
    int(1)
    ["s0"]=>
    int(1)
  }
  [1]=>
  array(4) {
    [0]=>
    int(1)
    ["s0"]=>
    int(1)
    ["c0"]=>
    int(2)
    ["sc0"]=>
    int(2)
  }
  [2]=>
  array(2) {
    ["own"]=>
    int(1)
    ["d0"]=>
    int(3)
  }
  [3]=>
  array(5) {
    [0]=>
    int(1)
    ["s0"]=>
    int(1)
    ["c0"]=>
    int(2)
    ["sc0"]=>
    int(2)
    ["sd0"]=>
    int(3)
  }
  [4]=>
  array(2) {
    ["own"]=>
    int(1)
    ["d0"]=>
    int(3)
  }
}
-- run 1
array(5) {
  [0]=>
  array(7) {
    [0]=>
    int(1)
    ["s0"]=>
    int(1)
    ["c0"]=>
    int(2)
    ["sc0"]=>
    int(2)
    ["sd0"]=>
    int(3)
    [1]=>
    int(1)
    ["s1"]=>
    int(1)
  }
  [1]=>
  array(9) {
    [0]=>
    int(1)
    ["s0"]=>
    int(1)
    ["c0"]=>
    int(2)
    ["sc0"]=>
    int(2)
    ["sd0"]=>
    int(3)
    [1]=>
    int(1)
    ["s1"]=>
    int(1)
    ["c1"]=>
    int(2)
    ["sc1"]=>
    int(2)
  }
  [2]=>
  array(3) {
    ["own"]=>
    int(1)
    ["d0"]=>
    int(3)
    ["d1"]=>
    int(3)
  }
  [3]=>
  array(10) {
    [0]=>
    int(1)
    ["s0"]=>
    int(1)
    ["c0"]=>
    int(2)
    ["sc0"]=>
    int(2)
    ["sd0"]=>
    int(3)
    [1]=>
    int(1)
    ["s1"]=>
    int(1)
    ["c1"]=>
    int(2)
    ["sc1"]=>
    int(2)
    ["sd1"]=>
    int(3)
  }
  [4]=>
  array(3) {
    ["own"]=>
    int(1)
    ["d0"]=>
    int(3)
    ["d1"]=>
    int(3)
  }
}
-- run 2
array(5) {
  [0]=>
  array(12) {
    [0]=>
    int(1)
    ["s0"]=>
    int(1)
    ["c0"]=>
    int(2)
    ["sc0"]=>
    int(2)
    ["sd0"]=>
    int(3)
    [1]=>
    int(1)
    ["s1"]=>
    int(1)
    ["c1"]=>
    int(2)
    ["sc1"]=>
    int(2)
    ["sd1"]=>
    int(3)
    [2]=>
    int(1)
    ["s2"]=>
    int(1)
  }
  [1]=>
  array(14) {
    [0]=>
    int(1)
    ["s0"]=>
    int(1)
    ["c0"]=>
    int(2)
    ["sc0"]=>
    int(2)
    ["sd0"]=>
    int(3)
    [1]=>
    int(1)
    ["s1"]=>
    int(1)
    ["c1"]=>
    int(2)
    ["sc1"]=>
    int(2)
    ["sd1"]=>
    int(3)
    [2]=>
    int(1)
    ["s2"]=>
    int(1)
    ["c2"]=>
    int(2)
    ["sc2"]=>
    int(2)
  }
  [2]=>
  array(4) {
    ["own"]=>
    int(1)
    ["d0"]=>
    int(3)
    ["d1"]=>
    int(3)
    ["d2"]=>
    int(3)
  }
  [3]=>
  array(15) {
    [0]=>
    int(1)
    ["s0"]=>
    int(1)
    ["c0"]=>
    int(2)
    ["sc0"]=>
    int(2)
    ["sd0"]=>
    int(3)
    [1]=>
    int(1)
    ["s1"]=>
    int(1)
    ["c1"]=>
    int(2)
    ["sc1"]=>
    int(2)
    ["sd1"]=>
    int(3)
    [2]=>
    int(1)
    ["s2"]=>
    int(1)
    ["c2"]=>
    int(2)
    ["sc2"]=>
    int(2)
    ["sd2"]=>
    int(3)
  }
  [4]=>
  array(4) {
    ["own"]=>
    int(1)
    ["d0"]=>
    int(3)
    ["d1"]=>
    int(3)
    ["d2"]=>
    int(3)
  }
}
