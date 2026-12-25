--TEST--
Declared properties: scopes, types, readonly, hooks, references and nested elements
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
class H { private $d=['a'=>['x'=>5]]; function __get($n){ echo "get $n\n"; return $this->d[$n]??null; } function __set($n,$v){ echo "set $n\n"; $this->d[$n]=$v; } function __isset($n){ echo "isset $n\n"; return isset($this->d[$n]); } function __unset($n){ echo "unset $n\n"; unset($this->d[$n]); } }
class HK { private $b=['k'=>1]; public array $h { get { echo "hget\n"; return $this->b; } set { echo "hset\n"; $this->b=$value; } } public int $v=1 { set { echo "vset\n"; $this->v=$value*2; } } public private(set) int $as=3; function inc(){ $this->as++; return $this->as; } }
$a=new A; $b=new B;
function loopy($o,$n){ $s=0; for($i=0;$i<$n;$i++){ $o->i=$i; $s+=$o->i; $o->list[$i&3]=$i; $s+=$o->list[$i&3]; A::$n=$i; $s+=A::$n; A::$arr['c']=$i; $s+=A::$arr['c']; if(isset($o->nested['x']['y'])) $s++; } return $s; }
check('prop read', function() use($a,$b){ return [$a->p,$b->p,$a->i,$b->i,$a->r(),$b->r(),$b->br(),$a->q(),$b->q(),$a->nested['x']['y'],$a->nested['x']['y']['z'],$b->nested['x']['n']??'d',$a->idx('x'),$b->idx('w'),$a->m['k']??'mm',isset($a->m['k']),isset($a->next->p),$a->next?->p]; });
check('prop missing', function() use($a){ return [$a->nope,$a->idxr('w'),$a->m['k'],$a->nested['x']['y']['q'],$a->p['x'],$a->str['x']??'sd',$a->str[0],isset($a->str[0]),$a->str[9]]; });
check('prop prot', function() use($a){ return $a->q; });
check('prop priv', function() use($b){ return $b->r; });
check('prop write', function($i) use($a,$b){ $a->p=$i; $b->p="s$i"; $a->i=$i; $a->fl=$i; $a->m=['k'=>$i]; $a->m['l'][]=$i; $b->list[$i]=$i; $a->next=$b; $a->next->p.='x'; $a->next->i+=4; return [$a->setr("r$i"),$b->setr("rr$i"),$b->br(),$a->fl,$a->m,$b->list,$b->p,$b->i,$a->add('u',$i),$b->add("k$i",$i)]; });
check('prop type err', function() use($a){ $a->i='abc'; });
check('prop type err2', function() use($a){ $a->i=null; });
check('prop coerce', function() use($a){ $a->i='7'; $a->str=5; $a->i=7.0; return [$a->i,$a->str]; });
check('prop inc', function($i) use($a){ $a->i=PHP_INT_MAX-1; $x=$a->i++; $a->p=null; $a->p++; $a->p+=1.5; $a->fl++; $a->str='a'; $a->str.=$i; $a->i--; return [$x,$a->i,$a->p,$a->fl,$a->str,$a->bump('n')]; });
check('prop overflow', function() use($a){ $a->i=PHP_INT_MAX; $a->i++; });
check('readonly', function() use($a){ echo $a->ro('k'),"\n"; $a->setro(); });
check('readonly2', function() use($a){ $a->ro=[]; });
check('ref prop', function($i) use($a){ $r=&$a->p; $r=[$i]; $a->p[]=2; $c=$a->p; $r='z'; $a->p=$i; $q=&$a->i; $q=4; $a->i++; try{ $q='no'; }catch(TypeError $e){ echo $e->getMessage(),"\n"; } $l=&$a->list['re']; $l=$i; $a->list['re']++; $a->list['re'].='s'; $cc=$a->list; $l='late'; return [$c,$r,$q,$a->p,$cc['re'],$a->list['re']]; });
check('cow', function($i) use($a){ $a->list=[1,2,3]; $c=$a->list; $a->list[]=4; $a->list[0]=$c; $d=$a; $d->list['z']=1; unset($a->list[1]); unset($a->list['none']); return [$c,$a->list]; });
check('unset prop', function($i){ $o=new A; unset($o->p); $r=[isset($o->p),$o->p??'dflt']; echo $o->p; $o->p=3; unset($o->i); try{ echo $o->i; }catch(Error $e){ echo $e->getMessage(),"\n"; } $o->i=2; return [$r,$o->p,$o->i]; });
check('magic', function(){ $h=new H; $r=[$h->a,$h->a['x'],$h->a['nn']??'dd',isset($h->a['x']),isset($h->zz),$h->zz]; $h->b=1; $h->a['x']=9; $h->c['x']=1; $h->b++; unset($h->b); return [$r,$h->a]; });
check('hooks', function($i){ $h=new HK; $r=[$h->h,$h->h['k'],isset($h->h['k']),$h->h['z']??'nz',$h->v]; $h->h=['z'=>$i]; $h->v=5; $h->v++; try{ $h->h['q']=1; }catch(Error $e){ echo $e->getMessage(),"\n"; } try{ $h->as=1; }catch(Error $e){ echo $e->getMessage(),"\n"; } try{ $h->as++; }catch(Error $e){ echo $e->getMessage(),"\n"; } return [$r,$h->h,$h->v,$h->as,$h->inc()]; });
check('destruct prop', function($i) use($a){ $a->p=new D("p$i"); $a->p=1; echo "1\n"; $a->list=[new D("l$i")]; $a->list[0]=2; echo "2\n"; $a->list['k']=new D("k$i"); unset($a->list['k']); echo "3\n"; $a->m=['d'=>new D("m$i")]; $a->m=null; echo "4\n"; });
check('closure scope', function($i) use($a,$b){ $f=$a->cl(); $g=$b->cl(); $h=Closure::bind(function(){ return $this->r; },$b,B::class); return [$f($i),$g("g$i"),$h()]; });
check('object key', function() use($a){ return [$a->nested[1.7]??'f',$a->nested[true]??'t',$a->nested[null]??'n',isset($a->nested[[]])]; });
check('illegal key', function() use($a){ return $a->nested[[]]; });
check('poly', function($i) use($a,$b){ $o=[]; foreach([$a,$b,new A,new B,new H,new HK] as $x){ $o[]=$x->p??'none'; $o[]=$x->list['k']??'nl'; } return $o; });
check('loop', function() use($a,$b){ return [loopy($a,500),loopy($b,500)]; });
--EXPECT--
== prop read
array(18) {
  [0]=>
  int(1)
  [1]=>
  int(1)
  [2]=>
  int(1)
  [3]=>
  int(1)
  [4]=>
  string(2) "Ar"
  [5]=>
  string(2) "Ar"
  [6]=>
  string(2) "Br"
  [7]=>
  string(1) "q"
  [8]=>
  string(2) "qB"
  [9]=>
  array(1) {
    ["z"]=>
    int(1)
  }
  [10]=>
  int(1)
  [11]=>
  string(1) "d"
  [12]=>
  array(1) {
    ["z"]=>
    int(1)
  }
  [13]=>
  string(4) "none"
  [14]=>
  string(2) "mm"
  [15]=>
  bool(false)
  [16]=>
  bool(false)
  [17]=>
  NULL
}
== prop missing
[2: Undefined property: A::$nope]
[2: Undefined array key "w"]
[2: Trying to access array offset on null]
[2: Trying to access array offset on null]
[2: Undefined array key "q"]
[2: Trying to access array offset on int]
[2: Uninitialized string offset 9]
array(9) {
  [0]=>
  NULL
  [1]=>
  NULL
  [2]=>
  NULL
  [3]=>
  NULL
  [4]=>
  NULL
  [5]=>
  string(2) "sd"
  [6]=>
  string(1) "s"
  [7]=>
  bool(true)
  [8]=>
  string(0) ""
}
== prop prot
Error: Cannot access protected property A::$q
== prop priv
Error: Cannot access private property B::$r
== prop write
array(10) {
  [0]=>
  string(2) "r0"
  [1]=>
  string(3) "rr0"
  [2]=>
  string(2) "Br"
  [3]=>
  float(0)
  [4]=>
  array(2) {
    ["k"]=>
    int(0)
    ["l"]=>
    array(1) {
      [0]=>
      int(0)
    }
  }
  [5]=>
  array(1) {
    [0]=>
    int(0)
  }
  [6]=>
  string(3) "s0x"
  [7]=>
  int(5)
  [8]=>
  array(1) {
    ["u"]=>
    array(1) {
      [0]=>
      int(0)
    }
  }
  [9]=>
  array(2) {
    [0]=>
    int(0)
    ["k0"]=>
    array(1) {
      [0]=>
      int(0)
    }
  }
}
-- run 1
array(10) {
  [0]=>
  string(2) "r1"
  [1]=>
  string(3) "rr1"
  [2]=>
  string(2) "Br"
  [3]=>
  float(1)
  [4]=>
  array(2) {
    ["k"]=>
    int(1)
    ["l"]=>
    array(1) {
      [0]=>
      int(1)
    }
  }
  [5]=>
  array(3) {
    [0]=>
    int(0)
    ["k0"]=>
    array(1) {
      [0]=>
      int(0)
    }
    [1]=>
    int(1)
  }
  [6]=>
  string(3) "s1x"
  [7]=>
  int(9)
  [8]=>
  array(1) {
    ["u"]=>
    array(2) {
      [0]=>
      int(0)
      [1]=>
      int(1)
    }
  }
  [9]=>
  array(4) {
    [0]=>
    int(0)
    ["k0"]=>
    array(1) {
      [0]=>
      int(0)
    }
    [1]=>
    int(1)
    ["k1"]=>
    array(1) {
      [0]=>
      int(1)
    }
  }
}
-- run 2
array(10) {
  [0]=>
  string(2) "r2"
  [1]=>
  string(3) "rr2"
  [2]=>
  string(2) "Br"
  [3]=>
  float(2)
  [4]=>
  array(2) {
    ["k"]=>
    int(2)
    ["l"]=>
    array(1) {
      [0]=>
      int(2)
    }
  }
  [5]=>
  array(5) {
    [0]=>
    int(0)
    ["k0"]=>
    array(1) {
      [0]=>
      int(0)
    }
    [1]=>
    int(1)
    ["k1"]=>
    array(1) {
      [0]=>
      int(1)
    }
    [2]=>
    int(2)
  }
  [6]=>
  string(3) "s2x"
  [7]=>
  int(13)
  [8]=>
  array(1) {
    ["u"]=>
    array(3) {
      [0]=>
      int(0)
      [1]=>
      int(1)
      [2]=>
      int(2)
    }
  }
  [9]=>
  array(6) {
    [0]=>
    int(0)
    ["k0"]=>
    array(1) {
      [0]=>
      int(0)
    }
    [1]=>
    int(1)
    ["k1"]=>
    array(1) {
      [0]=>
      int(1)
    }
    [2]=>
    int(2)
    ["k2"]=>
    array(1) {
      [0]=>
      int(2)
    }
  }
}
== prop type err
TypeError: Cannot assign string to property A::$i of type int
== prop type err2
TypeError: Cannot assign null to property A::$i of type int
== prop coerce
array(2) {
  [0]=>
  int(7)
  [1]=>
  string(1) "5"
}
== prop inc
array(6) {
  [0]=>
  int(9223372036854775806)
  [1]=>
  int(9223372036854775806)
  [2]=>
  float(2.5)
  [3]=>
  float(3)
  [4]=>
  string(2) "a0"
  [5]=>
  int(3)
}
-- run 1
array(6) {
  [0]=>
  int(9223372036854775806)
  [1]=>
  int(9223372036854775806)
  [2]=>
  float(2.5)
  [3]=>
  float(4)
  [4]=>
  string(2) "a1"
  [5]=>
  int(6)
}
-- run 2
array(6) {
  [0]=>
  int(9223372036854775806)
  [1]=>
  int(9223372036854775806)
  [2]=>
  float(2.5)
  [3]=>
  float(5)
  [4]=>
  string(2) "a2"
  [5]=>
  int(9)
}
== prop overflow
TypeError: Cannot increment property A::$i of type int past its maximal value
== readonly
1
Error: Cannot indirectly modify readonly property A::$ro
== readonly2
Error: Cannot modify readonly property A::$ro
== ref prop
Cannot assign string to reference held by property A::$i of type int
array(6) {
  [0]=>
  array(2) {
    [0]=>
    int(0)
    [1]=>
    int(2)
  }
  [1]=>
  int(0)
  [2]=>
  int(5)
  [3]=>
  int(0)
  [4]=>
  string(4) "late"
  [5]=>
  string(4) "late"
}
-- run 1
Cannot assign string to reference held by property A::$i of type int
array(6) {
  [0]=>
  array(2) {
    [0]=>
    int(1)
    [1]=>
    int(2)
  }
  [1]=>
  int(1)
  [2]=>
  int(5)
  [3]=>
  int(1)
  [4]=>
  string(4) "late"
  [5]=>
  string(4) "late"
}
-- run 2
Cannot assign string to reference held by property A::$i of type int
array(6) {
  [0]=>
  array(2) {
    [0]=>
    int(2)
    [1]=>
    int(2)
  }
  [1]=>
  int(2)
  [2]=>
  int(5)
  [3]=>
  int(2)
  [4]=>
  string(4) "late"
  [5]=>
  string(4) "late"
}
== cow
array(2) {
  [0]=>
  array(3) {
    [0]=>
    int(1)
    [1]=>
    int(2)
    [2]=>
    int(3)
  }
  [1]=>
  array(4) {
    [0]=>
    array(3) {
      [0]=>
      int(1)
      [1]=>
      int(2)
      [2]=>
      int(3)
    }
    [2]=>
    int(3)
    [3]=>
    int(4)
    ["z"]=>
    int(1)
  }
}
== unset prop
[2: Undefined property: A::$p]
Typed property A::$i must not be accessed before initialization
array(3) {
  [0]=>
  array(2) {
    [0]=>
    bool(false)
    [1]=>
    string(4) "dflt"
  }
  [1]=>
  int(3)
  [2]=>
  int(2)
}
== magic
get a
get a
isset a
get a
isset a
get a
isset zz
get zz
set b
get a
[8: Indirect modification of overloaded property H::$a has no effect]
get c
[8: Indirect modification of overloaded property H::$c has no effect]
get b
set b
unset b
get a
array(2) {
  [0]=>
  array(6) {
    [0]=>
    array(1) {
      ["x"]=>
      int(5)
    }
    [1]=>
    int(5)
    [2]=>
    string(2) "dd"
    [3]=>
    bool(true)
    [4]=>
    bool(false)
    [5]=>
    NULL
  }
  [1]=>
  array(1) {
    ["x"]=>
    int(5)
  }
}
== hooks
hget
hget
hget
hget
hset
vset
vset
hget
Indirect modification of HK::$h is not allowed
Cannot modify private(set) property HK::$as from global scope
Cannot modify private(set) property HK::$as from global scope
hget
array(5) {
  [0]=>
  array(5) {
    [0]=>
    array(1) {
      ["k"]=>
      int(1)
    }
    [1]=>
    int(1)
    [2]=>
    bool(true)
    [3]=>
    string(2) "nz"
    [4]=>
    int(1)
  }
  [1]=>
  array(1) {
    ["z"]=>
    int(0)
  }
  [2]=>
  int(22)
  [3]=>
  int(3)
  [4]=>
  int(4)
}
-- run 1
hget
hget
hget
hget
hset
vset
vset
hget
Indirect modification of HK::$h is not allowed
Cannot modify private(set) property HK::$as from global scope
Cannot modify private(set) property HK::$as from global scope
hget
array(5) {
  [0]=>
  array(5) {
    [0]=>
    array(1) {
      ["k"]=>
      int(1)
    }
    [1]=>
    int(1)
    [2]=>
    bool(true)
    [3]=>
    string(2) "nz"
    [4]=>
    int(1)
  }
  [1]=>
  array(1) {
    ["z"]=>
    int(1)
  }
  [2]=>
  int(22)
  [3]=>
  int(3)
  [4]=>
  int(4)
}
-- run 2
hget
hget
hget
hget
hset
vset
vset
hget
Indirect modification of HK::$h is not allowed
Cannot modify private(set) property HK::$as from global scope
Cannot modify private(set) property HK::$as from global scope
hget
array(5) {
  [0]=>
  array(5) {
    [0]=>
    array(1) {
      ["k"]=>
      int(1)
    }
    [1]=>
    int(1)
    [2]=>
    bool(true)
    [3]=>
    string(2) "nz"
    [4]=>
    int(1)
  }
  [1]=>
  array(1) {
    ["z"]=>
    int(2)
  }
  [2]=>
  int(22)
  [3]=>
  int(3)
  [4]=>
  int(4)
}
== destruct prop
~p0
1
~l0
2
~k0
3
~m0
4
NULL
-- run 1
~p1
1
~l1
2
~k1
3
~m1
4
NULL
-- run 2
~p2
1
~l2
2
~k2
3
~m2
4
NULL
== closure scope
array(3) {
  [0]=>
  array(3) {
    [0]=>
    int(0)
    [1]=>
    array(1) {
      [0]=>
      int(0)
    }
    [2]=>
    int(0)
  }
  [1]=>
  array(3) {
    [0]=>
    string(2) "g0"
    [1]=>
    array(1) {
      [0]=>
      string(2) "g0"
    }
    [2]=>
    string(2) "g0"
  }
  [2]=>
  string(2) "Br"
}
-- run 1
array(3) {
  [0]=>
  array(3) {
    [0]=>
    int(1)
    [1]=>
    array(2) {
      [0]=>
      int(0)
      [1]=>
      int(1)
    }
    [2]=>
    int(1)
  }
  [1]=>
  array(3) {
    [0]=>
    string(2) "g1"
    [1]=>
    array(2) {
      [0]=>
      string(2) "g0"
      [1]=>
      string(2) "g1"
    }
    [2]=>
    string(2) "g1"
  }
  [2]=>
  string(2) "Br"
}
-- run 2
array(3) {
  [0]=>
  array(3) {
    [0]=>
    int(2)
    [1]=>
    array(3) {
      [0]=>
      int(0)
      [1]=>
      int(1)
      [2]=>
      int(2)
    }
    [2]=>
    int(2)
  }
  [1]=>
  array(3) {
    [0]=>
    string(2) "g2"
    [1]=>
    array(3) {
      [0]=>
      string(2) "g0"
      [1]=>
      string(2) "g1"
      [2]=>
      string(2) "g2"
    }
    [2]=>
    string(2) "g2"
  }
  [2]=>
  string(2) "Br"
}
== object key
[8192: Implicit conversion from float 1.7 to int loses precision]
[8192: Using null as an array offset is deprecated, use an empty string instead]
TypeError: Cannot access offset of type array in isset or empty
== illegal key
TypeError: Cannot access offset of type array on array
== poly
isset p
isset list
array(12) {
  [0]=>
  int(1)
  [1]=>
  string(2) "nl"
  [2]=>
  string(3) "s2x"
  [3]=>
  string(2) "nl"
  [4]=>
  int(1)
  [5]=>
  string(2) "nl"
  [6]=>
  int(1)
  [7]=>
  string(2) "nl"
  [8]=>
  string(4) "none"
  [9]=>
  string(2) "nl"
  [10]=>
  string(4) "none"
  [11]=>
  string(2) "nl"
}
== loop
array(2) {
  [0]=>
  int(499500)
  [1]=>
  int(499500)
}
