--TEST--
Destructors and error handlers that change the array halfway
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
class D { function __construct(public $n){} function __destruct(){ echo "destroy {$this->n}\n"; } }
class G { public $t; public $k=[]; function __destruct(){ echo "G\n"; $GLOBALS['holder']->a['from']='destructor'; $GLOBALS['holder']->u='late'; } }
check('destructor order', function(){ $a=['x'=>new D(1)]; $v=new D(2); $a['x']=$v; echo "after\n"; $v=5; $a['x']=$v; echo "after2\n"; $o=new P; $w=new D(3); $o->u=$w; unset($w); $z=1; $o->u=$z; echo "after3\n"; $o->a['l'][]=new D(4); $o->a['l']=$z; echo "after4\n"; $o->a['m']=new D(5); unset($o->a['m']); echo "after5\n"; unset($a['x']); $a['y']=new D(6); unset($a['y']); echo "after6\n"; });
$holder=new P; check('destructor writes same place', function() use($holder){ $v=1; $holder->a['g']=new G; $holder->a['g']=$v; $holder->u=new G; $holder->u=$v; return [$holder->a,$holder->u]; });
set_error_handler(function($n,$m){ echo "[$n:$m]\n"; $GLOBALS['holder']->a=['handler']; $GLOBALS['loc']='h'; return true; });
check('handler changes array', function() use($holder){ $holder->a=['z'=>1]; $holder->a['missing']+=5; $holder->a['m2'].='x'; return $holder->a[0]; });
--EXPECT--
== destructor order
destroy 1
after
destroy 2
after2
destroy 3
after3
destroy 4
after4
destroy 5
after5
destroy 6
after6
NULL
== destructor writes same place
G
G
array(2) {
  [0]=>
  array(2) {
    ["g"]=>
    int(1)
    ["from"]=>
    string(10) "destructor"
  }
  [1]=>
  string(4) "late"
}
== handler changes array
[2:Undefined array key "missing"]
[2:Undefined array key "m2"]
string(7) "handler"
