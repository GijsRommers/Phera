--TEST--
Assignments to properties: declared, typed, readonly, private, dynamic and missing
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
check('undefined value to property', function(){ $o=new P; $o->u=$undef; return $o->u; });
check('undefined value to typed', function(){ $o=new P; $o->i=$undef; return $o->i; });
check('undefined value on null object', function(){ $o=null; $o->u=$undef; });
check('undefined value undefined object', function(){ $oo->u=$undef; });
check('undefined value chain', function(){ $o=new P; $o->p->u=$undef; return 1; });
check('coerce leaves variable', function(){ $o=new P; $v="12"; $o->i=$v; $w=7; $o->s=$w; $x=3; $o->f=$x; $y=1; $o->b=$y; return [$v,$w,$x,$y,$o->i,$o->s,$o->f,$o->b]; });
check('coerce fails', function(){ $o=new P; $v="abc"; $o->i=$v; });
check('coerce array fails', function(){ $o=new P; $v=[1]; $o->str=$v; });
check('float to int deprecated', function(){ $o=new P; $v=1.5; $o->i=$v; return $o->i; });
check('readonly', function(){ $o=new P; $v=1; $o->ro=$v; });
check('private outside', function(){ $o=new P; $v=2; $o->priv=$v; });
check('private op outside', function(){ $o=new P; $o->priv.='x'; });
check('dynamic property', function(){ $o=new P; $v=2; $o->dyn=$v; $o->dyn=$v; return $o->dyn; });
check('std', function(){ $o=new stdClass; $v=2; $o->a=$v; $o->b['x'][]=$v; $o->b['x'][]=$v; $o->{'5'}=$v; return $o; });
check('object self', function(){ $o=new P; $o->u=$o; $o->a['self']=$o; return $o->a['self']===$o->u; });
check('int prop gets float', function(){ $o=new P; $o->i=5; $o->i/=2; return $o->i; });
check('int prop gets whole float', function(){ $o=new P; $o->i=6; $o->i/=2; $o->i*=1.0; return $o->i; });
check('static bad', function(){ $v='abc'; P::$sti=$v; });
--EXPECT--
== undefined value to property
[2: Undefined variable $undef]
NULL
== undefined value to typed
[2: Undefined variable $undef]
TypeError: Cannot assign null to property P::$i of type int
== undefined value on null object
[2: Undefined variable $undef]
Error: Attempt to assign property "u" on null
== undefined value undefined object
[2: Undefined variable $undef]
Error: Attempt to assign property "u" on null
== undefined value chain
[2: Undefined variable $undef]
Error: Attempt to assign property "u" on null
== coerce leaves variable
array(8) {
  [0]=>
  string(2) "12"
  [1]=>
  int(7)
  [2]=>
  int(3)
  [3]=>
  int(1)
  [4]=>
  int(12)
  [5]=>
  string(1) "7"
  [6]=>
  float(3)
  [7]=>
  bool(true)
}
== coerce fails
TypeError: Cannot assign string to property P::$i of type int
== coerce array fails
TypeError: Cannot assign array to property P::$str of type string
== float to int deprecated
[8192: Implicit conversion from float 1.5 to int loses precision]
int(1)
== readonly
Error: Cannot modify protected(set) readonly property P::$ro from global scope
== private outside
Error: Cannot access private property P::$priv
== private op outside
Error: Cannot access private property P::$priv
== dynamic property
[8192: Creation of dynamic property P::$dyn is deprecated]
int(2)
== std
object(stdClass)(3) {
  ["a"]=>
  int(2)
  ["b"]=>
  array(1) {
    ["x"]=>
    array(2) {
      [0]=>
      int(2)
      [1]=>
      int(2)
    }
  }
  ["5"]=>
  int(2)
}
== object self
bool(true)
== int prop gets float
[8192: Implicit conversion from float 2.5 to int loses precision]
int(2)
== int prop gets whole float
int(3)
== static bad
TypeError: Cannot assign string to property P::$sti of type int
