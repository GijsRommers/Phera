--TEST--
Keys that PHP converts, and keys it refuses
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
$keys=['1',1,'01',1.7,true,false,null,'','-5','-0',-5,'9223372036854775807','9223372036854775808',PHP_INT_MAX,'a',"a\tb",'é',' 1','1 ','1e1'];
check('key conversion write', function() use($keys){ $a=[]; $o=new P; foreach($keys as $i=>$k){ $a[$k]=$i; $o->a[$k]=$i; $o->a['n'][$k]=$i; $a[$k]??=7; } return [$a,$o->a]; });
check('key conversion rest', function() use($keys){ $a=[]; foreach($keys as $k){ $a[$k]=1; $a[$k]++; $a[$k].='x'; echo $a[$k], isset($a[$k])?'y':'n', "\n"; } foreach($keys as $k) unset($a[$k]); return $a; });
check('bad key types', function(){ $a=[1]; foreach([[],new stdClass] as $k){ foreach([fn()=>$a[$k],function() use($a,$k){$a[$k]=1;},function() use($a,$k){$a[$k]++;},function() use($a,$k){unset($a[$k]);},fn()=>isset($a[$k]),fn()=>$a[$k]??1] as $f) try{ var_dump($f()); }catch(Throwable $e){echo get_class($e),$e->getMessage(),"\n";} } });
--EXPECT--
== key conversion write
[8192: Implicit conversion from float 1.7 to int loses precision]
[8192: Implicit conversion from float 1.7 to int loses precision]
[8192: Implicit conversion from float 1.7 to int loses precision]
[8192: Implicit conversion from float 1.7 to int loses precision]
[8192: Using null as an array offset is deprecated, use an empty string instead]
[8192: Using null as an array offset is deprecated, use an empty string instead]
[8192: Using null as an array offset is deprecated, use an empty string instead]
[8192: Using null as an array offset is deprecated, use an empty string instead]
array(2) {
  [0]=>
  array(14) {
    [1]=>
    int(4)
    ["01"]=>
    int(2)
    [0]=>
    int(5)
    [""]=>
    int(7)
    [-5]=>
    int(10)
    ["-0"]=>
    int(9)
    [9223372036854775807]=>
    int(13)
    ["9223372036854775808"]=>
    int(12)
    ["a"]=>
    int(14)
    ["a	b"]=>
    int(15)
    ["é"]=>
    int(16)
    [" 1"]=>
    int(17)
    ["1 "]=>
    int(18)
    ["1e1"]=>
    int(19)
  }
  [1]=>
  array(15) {
    [1]=>
    int(4)
    ["n"]=>
    array(14) {
      [1]=>
      int(4)
      ["01"]=>
      int(2)
      [0]=>
      int(5)
      [""]=>
      int(7)
      [-5]=>
      int(10)
      ["-0"]=>
      int(9)
      [9223372036854775807]=>
      int(13)
      ["9223372036854775808"]=>
      int(12)
      ["a"]=>
      int(14)
      ["a	b"]=>
      int(15)
      ["é"]=>
      int(16)
      [" 1"]=>
      int(17)
      ["1 "]=>
      int(18)
      ["1e1"]=>
      int(19)
    }
    ["01"]=>
    int(2)
    [0]=>
    int(5)
    [""]=>
    int(7)
    [-5]=>
    int(10)
    ["-0"]=>
    int(9)
    [9223372036854775807]=>
    int(13)
    ["9223372036854775808"]=>
    int(12)
    ["a"]=>
    int(14)
    ["a	b"]=>
    int(15)
    ["é"]=>
    int(16)
    [" 1"]=>
    int(17)
    ["1 "]=>
    int(18)
    ["1e1"]=>
    int(19)
  }
}
== key conversion rest
2xy
2xy
2xy
[8192: Implicit conversion from float 1.7 to int loses precision]
[8192: Implicit conversion from float 1.7 to int loses precision]
[8192: Implicit conversion from float 1.7 to int loses precision]
[8192: Implicit conversion from float 1.7 to int loses precision]
2x[8192: Implicit conversion from float 1.7 to int loses precision]
y
2xy
2xy
[8192: Using null as an array offset is deprecated, use an empty string instead]
[8192: Using null as an array offset is deprecated, use an empty string instead]
[8192: Using null as an array offset is deprecated, use an empty string instead]
[8192: Using null as an array offset is deprecated, use an empty string instead]
2x[8192: Using null as an array offset is deprecated, use an empty string instead]
y
2xy
2xy
2xy
2xy
2xy
2xy
2xy
2xy
2xy
2xy
2xy
2xy
2xy
[8192: Implicit conversion from float 1.7 to int loses precision]
array(0) {
}
== bad key types
TypeErrorCannot access offset of type array on array
TypeErrorCannot access offset of type array on array
TypeErrorCannot access offset of type array on array
TypeErrorCannot unset offset of type array on array
TypeErrorCannot access offset of type array in isset or empty
TypeErrorCannot access offset of type array on array
TypeErrorCannot access offset of type stdClass on array
TypeErrorCannot access offset of type stdClass on array
TypeErrorCannot access offset of type stdClass on array
TypeErrorCannot unset offset of type stdClass on array
TypeErrorCannot access offset of type stdClass in isset or empty
TypeErrorCannot access offset of type stdClass on array
NULL
