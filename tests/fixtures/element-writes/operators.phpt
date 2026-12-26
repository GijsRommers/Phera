--TEST--
Operators that change an element or a property in place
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
class S { function __construct(public $n){} function __toString(){ echo "str\n"; return "S{$this->n}"; } }
check('missing op', function(){ $a=[]; $o=new P; $a['x']+=1; $a['y'].='s'; $a['z']++; $a['w']--; $o->a['x']+=1; $o->a['y'].='s'; $o->a['z']++; $a['q']['r']+=1; $o->a['q']['r'].='1'; $o->a['q']['s']++; return [$a,$o->a]; });
check('missing prop op', function(){ $o=new stdClass; $o->x+=1; $o->y.='s'; $o->z++; return $o; });
check('concat kinds', function(){ $a=['s'=>'a','i'=>1,'f'=>1.5,'n'=>null,'b'=>true,'arr'=>[1],'e'=>'']; $r=[]; foreach(['x',5,2.5,null,true,''] as $v){ foreach(['s','i','f','n','b','e'] as $k){ $a[$k].=$v; } $r[]=$a; } $a['arr'].='x'; $r[]=$a; $a['s'].=[1]; $r[]=$a; return $r; });
check('concat prop kinds', function(){ $o=new P; $o->s.='x'; $o->str.=5; $o->str.=1.5; $o->i.=3; $o->is.='z'; $o->f.='1'; $o->u.='q'; return $o; });
check('concat prop bad', function(){ $o=new P; $o->i.='abc'; });
check('concat object', function(){ $a=['k'=>'x']; $o=new P; $a['k'].=new S(1); $o->str.=new S(2); $o->a['z']=''; $o->a['z'].=new S(3); return [$a,$o->str,$o->a]; });
check('concat shared', function(){ $a=['k'=>'long string that is kept on the heap']; $b=$a; $c=$a['k']; $a['k'].='!'; $a['k'].='?'; $d=$a['k'].='.'; $a['k'].='#'; return [$a,$b,$c,$d]; });
check('concat prop shared', function(){ $o=new P; $o->str='long string that is kept on the heap'; $p=clone $o; $c=$o->str; $o->str.='!'; $o->str.='?'; $d=$o->str.='.'; $o->str.='#'; return [$o->str,$p->str,$c,$d]; });
check('concat itself', function(){ $a=['k'=>'long string that is kept on the heap']; $a['k'].=$a['k']; $a['k'].=$a['k']; $o=new P; $o->str='xyz'; $o->str.=$o->str; return [$a,$o->str]; });
check('op results', function(){ $a=['i'=>1,'f'=>1.5]; $o=new P; $r=[$a['i']++,++$a['i'],$a['i']--,--$a['i'],$a['i']+=5,$a['f']++,$a['f']*=2,$a['i']/=4,$o->i+=3,$o->i++,$o->f-=1,$o->f++,++$o->f,$o->str.='b',$o->u??=5,$o->u**=2]; $r[]=$a; $r[]=$o; return $r; });
check('overflow', function(){ $a=[PHP_INT_MAX]; $a[0]++; $o=new P; $o->u=PHP_INT_MAX; $o->u++; $o->i=PHP_INT_MAX; try{$o->i++;}catch(Throwable $e){echo $e->getMessage(),"\n";} try{$o->i+=1;}catch(Throwable $e){echo $e->getMessage(),"\n";} $a[0]=PHP_INT_MIN; $a[0]--; return [$a,$o->u,$o->i]; });
check('div zero', function(){ $a=[1]; $a[0]/=0; });
check('mod zero prop', function(){ $o=new P; $o->i%=0; });
check('array union op', function(){ $a=['k'=>[1,2]]; $a['k']+=[5,6,7]; $o=new P; $o->a=[1]; $b=$o->a; $o->a+=[3,4]; $a['k']+=1; });
check('string inc', function(){ $a=['a'=>'Az','b'=>'5','c'=>null,'d'=>'zz','e'=>true]; foreach($a as $k=>$_){ $a[$k]++; } $b=['c'=>null,'b'=>'5.5']; foreach($b as $k=>$_) $b[$k]--; return [$a,$b]; });
check('chain prop op', function(){ $o=new P; $o->p=new P; $o->p->i+=4; $o->p->str.='zz'; $o->p->f*=2; $o->p->a['x']=1; $o->p->a['x']+=1; $o->p->a['x']++; $l=[$o]; $l[0]->i+=2; $l[0]->p->i-=1; $l[0]->str.='q'; $l[0]->a['z'][]=5; return $o; });
check('static', function(){ $v=3; P::$st['a']=$v; P::$st['a']+=1; P::$st['b']['c']=$v; P::$st['b']['c'].='x'; P::$st[]=$v; P::$sti=$v; P::$sti+=2; P::$sti++; P::$sts.='yz'; unset(P::$st['a'],P::$st['zz']); $r=&P::$st; $r['ref']=1; P::$st['after']=2; return [P::$st,P::$sti,P::$sts,$r]; });
--EXPECT--
== missing op
[2: Undefined array key "x"]
[2: Undefined array key "y"]
[2: Undefined array key "z"]
[2: Undefined array key "w"]
[2: Decrement on type null has no effect, this will change in the next major version of PHP]
[2: Undefined array key "x"]
[2: Undefined array key "y"]
[2: Undefined array key "z"]
[2: Undefined array key "q"]
[2: Undefined array key "r"]
[2: Undefined array key "q"]
[2: Undefined array key "r"]
[2: Undefined array key "s"]
array(2) {
  [0]=>
  array(5) {
    ["x"]=>
    int(1)
    ["y"]=>
    string(1) "s"
    ["z"]=>
    int(1)
    ["w"]=>
    NULL
    ["q"]=>
    array(1) {
      ["r"]=>
      int(1)
    }
  }
  [1]=>
  array(4) {
    ["x"]=>
    int(1)
    ["y"]=>
    string(1) "s"
    ["z"]=>
    int(1)
    ["q"]=>
    array(2) {
      ["r"]=>
      string(1) "1"
      ["s"]=>
      int(1)
    }
  }
}
== missing prop op
[2: Undefined property: stdClass::$x]
[2: Undefined property: stdClass::$y]
[2: Undefined property: stdClass::$z]
object(stdClass)(3) {
  ["x"]=>
  int(1)
  ["y"]=>
  string(1) "s"
  ["z"]=>
  int(1)
}
== concat kinds
[2: Array to string conversion]
[2: Array to string conversion]
array(8) {
  [0]=>
  array(7) {
    ["s"]=>
    string(2) "ax"
    ["i"]=>
    string(2) "1x"
    ["f"]=>
    string(4) "1.5x"
    ["n"]=>
    string(1) "x"
    ["b"]=>
    string(2) "1x"
    ["arr"]=>
    array(1) {
      [0]=>
      int(1)
    }
    ["e"]=>
    string(1) "x"
  }
  [1]=>
  array(7) {
    ["s"]=>
    string(3) "ax5"
    ["i"]=>
    string(3) "1x5"
    ["f"]=>
    string(5) "1.5x5"
    ["n"]=>
    string(2) "x5"
    ["b"]=>
    string(3) "1x5"
    ["arr"]=>
    array(1) {
      [0]=>
      int(1)
    }
    ["e"]=>
    string(2) "x5"
  }
  [2]=>
  array(7) {
    ["s"]=>
    string(6) "ax52.5"
    ["i"]=>
    string(6) "1x52.5"
    ["f"]=>
    string(8) "1.5x52.5"
    ["n"]=>
    string(5) "x52.5"
    ["b"]=>
    string(6) "1x52.5"
    ["arr"]=>
    array(1) {
      [0]=>
      int(1)
    }
    ["e"]=>
    string(5) "x52.5"
  }
  [3]=>
  array(7) {
    ["s"]=>
    string(6) "ax52.5"
    ["i"]=>
    string(6) "1x52.5"
    ["f"]=>
    string(8) "1.5x52.5"
    ["n"]=>
    string(5) "x52.5"
    ["b"]=>
    string(6) "1x52.5"
    ["arr"]=>
    array(1) {
      [0]=>
      int(1)
    }
    ["e"]=>
    string(5) "x52.5"
  }
  [4]=>
  array(7) {
    ["s"]=>
    string(7) "ax52.51"
    ["i"]=>
    string(7) "1x52.51"
    ["f"]=>
    string(9) "1.5x52.51"
    ["n"]=>
    string(6) "x52.51"
    ["b"]=>
    string(7) "1x52.51"
    ["arr"]=>
    array(1) {
      [0]=>
      int(1)
    }
    ["e"]=>
    string(6) "x52.51"
  }
  [5]=>
  array(7) {
    ["s"]=>
    string(7) "ax52.51"
    ["i"]=>
    string(7) "1x52.51"
    ["f"]=>
    string(9) "1.5x52.51"
    ["n"]=>
    string(6) "x52.51"
    ["b"]=>
    string(7) "1x52.51"
    ["arr"]=>
    array(1) {
      [0]=>
      int(1)
    }
    ["e"]=>
    string(6) "x52.51"
  }
  [6]=>
  array(7) {
    ["s"]=>
    string(7) "ax52.51"
    ["i"]=>
    string(7) "1x52.51"
    ["f"]=>
    string(9) "1.5x52.51"
    ["n"]=>
    string(6) "x52.51"
    ["b"]=>
    string(7) "1x52.51"
    ["arr"]=>
    string(6) "Arrayx"
    ["e"]=>
    string(6) "x52.51"
  }
  [7]=>
  array(7) {
    ["s"]=>
    string(12) "ax52.51Array"
    ["i"]=>
    string(7) "1x52.51"
    ["f"]=>
    string(9) "1.5x52.51"
    ["n"]=>
    string(6) "x52.51"
    ["b"]=>
    string(7) "1x52.51"
    ["arr"]=>
    string(6) "Arrayx"
    ["e"]=>
    string(6) "x52.51"
  }
}
== concat prop kinds
object(P)(13) {
  ["u"]=>
  string(1) "q"
  ["i"]=>
  int(3)
  ["s"]=>
  string(1) "x"
  ["str"]=>
  string(5) "a51.5"
  ["f"]=>
  float(1.51)
  ["a"]=>
  array(0) {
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
  string(2) "1z"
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
== concat prop bad
TypeError: Cannot assign string to property P::$i of type int
== concat object
str
str
str
array(3) {
  [0]=>
  array(1) {
    ["k"]=>
    string(3) "xS1"
  }
  [1]=>
  string(3) "aS2"
  [2]=>
  array(1) {
    ["z"]=>
    string(2) "S3"
  }
}
== concat shared
array(4) {
  [0]=>
  array(1) {
    ["k"]=>
    string(40) "long string that is kept on the heap!?.#"
  }
  [1]=>
  array(1) {
    ["k"]=>
    string(36) "long string that is kept on the heap"
  }
  [2]=>
  string(36) "long string that is kept on the heap"
  [3]=>
  string(39) "long string that is kept on the heap!?."
}
== concat prop shared
array(4) {
  [0]=>
  string(40) "long string that is kept on the heap!?.#"
  [1]=>
  string(36) "long string that is kept on the heap"
  [2]=>
  string(36) "long string that is kept on the heap"
  [3]=>
  string(39) "long string that is kept on the heap!?."
}
== concat itself
array(2) {
  [0]=>
  array(1) {
    ["k"]=>
    string(144) "long string that is kept on the heaplong string that is kept on the heaplong string that is kept on the heaplong string that is kept on the heap"
  }
  [1]=>
  string(6) "xyzxyz"
}
== op results
array(18) {
  [0]=>
  int(1)
  [1]=>
  int(3)
  [2]=>
  int(3)
  [3]=>
  int(1)
  [4]=>
  int(6)
  [5]=>
  float(1.5)
  [6]=>
  float(5)
  [7]=>
  float(1.5)
  [8]=>
  int(3)
  [9]=>
  int(3)
  [10]=>
  float(0.5)
  [11]=>
  float(0.5)
  [12]=>
  float(2.5)
  [13]=>
  string(2) "ab"
  [14]=>
  int(5)
  [15]=>
  int(25)
  [16]=>
  array(2) {
    ["i"]=>
    float(1.5)
    ["f"]=>
    float(5)
  }
  [17]=>
  object(P)(13) {
    ["u"]=>
    int(25)
    ["i"]=>
    int(4)
    ["s"]=>
    NULL
    ["str"]=>
    string(2) "ab"
    ["f"]=>
    float(2.5)
    ["a"]=>
    array(0) {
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
}
== overflow
Cannot increment property P::$i of type int past its maximal value
Cannot assign float to property P::$i of type int
array(3) {
  [0]=>
  array(1) {
    [0]=>
    float(-9.223372036854776E+18)
  }
  [1]=>
  float(9.223372036854776E+18)
  [2]=>
  int(9223372036854775807)
}
== div zero
DivisionByZeroError: Division by zero
== mod zero prop
DivisionByZeroError: Modulo by zero
== array union op
TypeError: Unsupported operand types: array + int
== string inc
[8192: Increment on non-numeric string is deprecated, use str_increment() instead]
[8192: Increment on non-numeric string is deprecated, use str_increment() instead]
[2: Increment on type bool has no effect, this will change in the next major version of PHP]
[2: Decrement on type null has no effect, this will change in the next major version of PHP]
array(2) {
  [0]=>
  array(5) {
    ["a"]=>
    string(2) "Ba"
    ["b"]=>
    int(6)
    ["c"]=>
    int(1)
    ["d"]=>
    string(3) "aaa"
    ["e"]=>
    bool(true)
  }
  [1]=>
  array(2) {
    ["c"]=>
    NULL
    ["b"]=>
    float(4.5)
  }
}
== chain prop op
object(P)(13) {
  ["u"]=>
  NULL
  ["i"]=>
  int(2)
  ["s"]=>
  NULL
  ["str"]=>
  string(2) "aq"
  ["f"]=>
  float(1.5)
  ["a"]=>
  array(1) {
    ["z"]=>
    array(1) {
      [0]=>
      int(5)
    }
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
  object(P)(13) {
    ["u"]=>
    NULL
    ["i"]=>
    int(3)
    ["s"]=>
    NULL
    ["str"]=>
    string(3) "azz"
    ["f"]=>
    float(3)
    ["a"]=>
    array(1) {
      ["x"]=>
      int(3)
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
  ["typed"]=>
  uninitialized(P)
  ["it"]=>
  array(0) {
  }
}
== static
array(4) {
  [0]=>
  array(4) {
    ["b"]=>
    array(1) {
      ["c"]=>
      string(2) "3x"
    }
    [0]=>
    int(3)
    ["ref"]=>
    int(1)
    ["after"]=>
    int(2)
  }
  [1]=>
  int(6)
  [2]=>
  string(3) "xyz"
  [3]=>
  array(4) {
    ["b"]=>
    array(1) {
      ["c"]=>
      string(2) "3x"
    }
    [0]=>
    int(3)
    ["ref"]=>
    int(1)
    ["after"]=>
    int(2)
  }
}
-- run 1 differs:
array(4) {
  [0]=>
  array(5) {
    ["b"]=>
    array(1) {
      ["c"]=>
      string(2) "3x"
    }
    [0]=>
    int(3)
    ["ref"]=>
    int(1)
    ["after"]=>
    int(2)
    [1]=>
    int(3)
  }
  [1]=>
  int(6)
  [2]=>
  string(5) "xyzyz"
  [3]=>
  array(5) {
    ["b"]=>
    array(1) {
      ["c"]=>
      string(2) "3x"
    }
    [0]=>
    int(3)
    ["ref"]=>
    int(1)
    ["after"]=>
    int(2)
    [1]=>
    int(3)
  }
}
-- run 2 differs:
array(4) {
  [0]=>
  array(6) {
    ["b"]=>
    array(1) {
      ["c"]=>
      string(2) "3x"
    }
    [0]=>
    int(3)
    ["ref"]=>
    int(1)
    ["after"]=>
    int(2)
    [1]=>
    int(3)
    [2]=>
    int(3)
  }
  [1]=>
  int(6)
  [2]=>
  string(7) "xyzyzyz"
  [3]=>
  array(6) {
    ["b"]=>
    array(1) {
      ["c"]=>
      string(2) "3x"
    }
    [0]=>
    int(3)
    ["ref"]=>
    int(1)
    ["after"]=>
    int(2)
    [1]=>
    int(3)
    [2]=>
    int(3)
  }
}
