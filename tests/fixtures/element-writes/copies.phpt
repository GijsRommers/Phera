--TEST--
Writes to arrays with several owners, and while a loop walks them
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
check('assign array into itself', function(){ $a=[1,'n'=>[2]]; $a['me']=$a; $a['n']['me']=$a; $a['n'][0]=$a['n']; return $a; });
check('cow', function(){ $a=['x'=>['y'=>[1,2]],'z'=>1]; $b=$a; $c=$a['x']; $a['x']['y'][]=3; $b['x']['y'][0]=9; $a['z']++; $c['y']='gone'; return [$a,$b,$c]; });
check('cow object', function(){ $o=new P; $o->a=['x'=>['y'=>1]]; $p=clone $o; $k=$o->a; $o->a['x']['y']=2; $o->a['x']['y']+=2; $p->a['x'][]=5; unset($o->a['x']['q']); unset($k['x']['y']); return [$o->a,$p->a,$k]; });
check('foreach change', function(){ $a=[1,2,3]; foreach($a as $k=>$v){ $a[$k]=$v*2; $a[]=$v; unset($a[0]); } $o=new P; $o->a=['a'=>1,'b'=>2]; foreach($o->a as $k=>$v){ $o->a[$k].='x'; $o->a[$k.'n']=$v; unset($o->a['b']); } return [$a,$o->a]; });
check('foreach ref change', function(){ $a=[1,2,3]; foreach($a as $k=>&$v){ if($k<3){ $a[]=$k; $a[$k]=$v+10; } unset($a[1]); } unset($v); return $a; });
--EXPECT--
== assign array into itself
array(3) {
  [0]=>
  int(1)
  ["n"]=>
  array(2) {
    [0]=>
    array(2) {
      [0]=>
      int(2)
      ["me"]=>
      array(3) {
        [0]=>
        int(1)
        ["n"]=>
        array(1) {
          [0]=>
          int(2)
        }
        ["me"]=>
        array(2) {
          [0]=>
          int(1)
          ["n"]=>
          array(1) {
            [0]=>
            int(2)
          }
        }
      }
    }
    ["me"]=>
    array(3) {
      [0]=>
      int(1)
      ["n"]=>
      array(1) {
        [0]=>
        int(2)
      }
      ["me"]=>
      array(2) {
        [0]=>
        int(1)
        ["n"]=>
        array(1) {
          [0]=>
          int(2)
        }
      }
    }
  }
  ["me"]=>
  array(2) {
    [0]=>
    int(1)
    ["n"]=>
    array(1) {
      [0]=>
      int(2)
    }
  }
}
== cow
array(3) {
  [0]=>
  array(2) {
    ["x"]=>
    array(1) {
      ["y"]=>
      array(3) {
        [0]=>
        int(1)
        [1]=>
        int(2)
        [2]=>
        int(3)
      }
    }
    ["z"]=>
    int(2)
  }
  [1]=>
  array(2) {
    ["x"]=>
    array(1) {
      ["y"]=>
      array(2) {
        [0]=>
        int(9)
        [1]=>
        int(2)
      }
    }
    ["z"]=>
    int(1)
  }
  [2]=>
  array(1) {
    ["y"]=>
    string(4) "gone"
  }
}
== cow object
array(3) {
  [0]=>
  array(1) {
    ["x"]=>
    array(1) {
      ["y"]=>
      int(4)
    }
  }
  [1]=>
  array(1) {
    ["x"]=>
    array(2) {
      ["y"]=>
      int(1)
      [0]=>
      int(5)
    }
  }
  [2]=>
  array(1) {
    ["x"]=>
    array(0) {
    }
  }
}
== foreach change
[2: Undefined array key "b"]
array(2) {
  [0]=>
  array(5) {
    [1]=>
    int(4)
    [2]=>
    int(6)
    [3]=>
    int(1)
    [4]=>
    int(2)
    [5]=>
    int(3)
  }
  [1]=>
  array(3) {
    ["a"]=>
    string(2) "1x"
    ["an"]=>
    int(1)
    ["bn"]=>
    int(2)
  }
}
== foreach ref change
array(4) {
  [0]=>
  int(11)
  [2]=>
  int(13)
  [3]=>
  int(0)
  [4]=>
  int(2)
}
