--TEST--
Methods that several classes inherit find each class's own property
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
class S0 { protected $a='a0'; private $pv='pv0'; public int $n=0; protected array $l=[]; protected $late; function rd(){ return [$this->a,$this->pv,$this->n,$this->l,$this->late??'unset',$this->sub??'nosub']; } function wr($i){ $this->a.=$i; $this->pv=$i; $this->n+=$i; $this->n++; $this->l[]=$i; $this->l['k']['j']=$i; unset($this->late); return $this->rd(); } function rn(){ return $this->n; } }
class S1 extends S0 { public $x1=1; protected $a='a1'; private $pv='pv1'; protected $sub='s1'; } class S2 extends S1 { public $zz=2; public $a='a2'; protected $sub='s2'; } class S3 extends S0 { function __get($n){ return "magic $n"; } }
class S4 extends S0 { public int $n=5 { get { echo "hook\n"; return $this->n*10; } } } class S5 extends S0 { public $n2=1; protected $sub='s5'; } class S6 extends S0 { function __set($n,$v){ echo "set $n\n"; } } class S7 extends S0 { public $q1=1,$q2=2,$q3,$q4,$q5,$q6,$q7,$q8,$q9; protected $sub='s7'; }
abstract class Q { function v(){ return $this->val; } function sv($x){ $this->val=$x; $this->arr[$x]=$x; return $this->arr; } } class Q1 extends Q { public $val='q1'; public $arr=[]; } class Q2 extends Q { public $o; public $val='q2'; public $arr=[]; } class Q3 extends Q { private $val='q3'; public $arr=[]; }

check('inherited', function($i){ $r=[]; foreach([S0::class,S1::class,S2::class,S3::class,S4::class,S5::class,S6::class,S7::class,S1::class] as $c){ $o=new $c; $r[$c]=[$o->rd(),$o->wr($i+1),$o->wr(2),$o->rn()]; } return $r; });
check('sub only', function($i){ $r=[]; foreach([new Q1,new Q2,new Q1,new Q2] as $o){ $r[]=[$o->v(),$o->sv($i),$o->v()]; } try{ (new Q3)->v(); }catch(Error $e){ $r[]=$e->getMessage(); } return $r; });
--EXPECT--
== inherited
hook
hook
hook
hook
hook
hook
hook
hook
array(8) {
  ["S0"]=>
  array(4) {
    [0]=>
    array(6) {
      [0]=>
      string(2) "a0"
      [1]=>
      string(3) "pv0"
      [2]=>
      int(0)
      [3]=>
      array(0) {
      }
      [4]=>
      string(5) "unset"
      [5]=>
      string(5) "nosub"
    }
    [1]=>
    array(6) {
      [0]=>
      string(3) "a01"
      [1]=>
      int(1)
      [2]=>
      int(2)
      [3]=>
      array(2) {
        [0]=>
        int(1)
        ["k"]=>
        array(1) {
          ["j"]=>
          int(1)
        }
      }
      [4]=>
      string(5) "unset"
      [5]=>
      string(5) "nosub"
    }
    [2]=>
    array(6) {
      [0]=>
      string(4) "a012"
      [1]=>
      int(2)
      [2]=>
      int(5)
      [3]=>
      array(3) {
        [0]=>
        int(1)
        ["k"]=>
        array(1) {
          ["j"]=>
          int(2)
        }
        [1]=>
        int(2)
      }
      [4]=>
      string(5) "unset"
      [5]=>
      string(5) "nosub"
    }
    [3]=>
    int(5)
  }
  ["S1"]=>
  array(4) {
    [0]=>
    array(6) {
      [0]=>
      string(2) "a1"
      [1]=>
      string(3) "pv0"
      [2]=>
      int(0)
      [3]=>
      array(0) {
      }
      [4]=>
      string(5) "unset"
      [5]=>
      string(2) "s1"
    }
    [1]=>
    array(6) {
      [0]=>
      string(3) "a11"
      [1]=>
      int(1)
      [2]=>
      int(2)
      [3]=>
      array(2) {
        [0]=>
        int(1)
        ["k"]=>
        array(1) {
          ["j"]=>
          int(1)
        }
      }
      [4]=>
      string(5) "unset"
      [5]=>
      string(2) "s1"
    }
    [2]=>
    array(6) {
      [0]=>
      string(4) "a112"
      [1]=>
      int(2)
      [2]=>
      int(5)
      [3]=>
      array(3) {
        [0]=>
        int(1)
        ["k"]=>
        array(1) {
          ["j"]=>
          int(2)
        }
        [1]=>
        int(2)
      }
      [4]=>
      string(5) "unset"
      [5]=>
      string(2) "s1"
    }
    [3]=>
    int(5)
  }
  ["S2"]=>
  array(4) {
    [0]=>
    array(6) {
      [0]=>
      string(2) "a2"
      [1]=>
      string(3) "pv0"
      [2]=>
      int(0)
      [3]=>
      array(0) {
      }
      [4]=>
      string(5) "unset"
      [5]=>
      string(2) "s2"
    }
    [1]=>
    array(6) {
      [0]=>
      string(3) "a21"
      [1]=>
      int(1)
      [2]=>
      int(2)
      [3]=>
      array(2) {
        [0]=>
        int(1)
        ["k"]=>
        array(1) {
          ["j"]=>
          int(1)
        }
      }
      [4]=>
      string(5) "unset"
      [5]=>
      string(2) "s2"
    }
    [2]=>
    array(6) {
      [0]=>
      string(4) "a212"
      [1]=>
      int(2)
      [2]=>
      int(5)
      [3]=>
      array(3) {
        [0]=>
        int(1)
        ["k"]=>
        array(1) {
          ["j"]=>
          int(2)
        }
        [1]=>
        int(2)
      }
      [4]=>
      string(5) "unset"
      [5]=>
      string(2) "s2"
    }
    [3]=>
    int(5)
  }
  ["S3"]=>
  array(4) {
    [0]=>
    array(6) {
      [0]=>
      string(2) "a0"
      [1]=>
      string(3) "pv0"
      [2]=>
      int(0)
      [3]=>
      array(0) {
      }
      [4]=>
      string(5) "unset"
      [5]=>
      string(9) "magic sub"
    }
    [1]=>
    array(6) {
      [0]=>
      string(3) "a01"
      [1]=>
      int(1)
      [2]=>
      int(2)
      [3]=>
      array(2) {
        [0]=>
        int(1)
        ["k"]=>
        array(1) {
          ["j"]=>
          int(1)
        }
      }
      [4]=>
      string(10) "magic late"
      [5]=>
      string(9) "magic sub"
    }
    [2]=>
    array(6) {
      [0]=>
      string(4) "a012"
      [1]=>
      int(2)
      [2]=>
      int(5)
      [3]=>
      array(3) {
        [0]=>
        int(1)
        ["k"]=>
        array(1) {
          ["j"]=>
          int(2)
        }
        [1]=>
        int(2)
      }
      [4]=>
      string(10) "magic late"
      [5]=>
      string(9) "magic sub"
    }
    [3]=>
    int(5)
  }
  ["S4"]=>
  array(4) {
    [0]=>
    array(6) {
      [0]=>
      string(2) "a0"
      [1]=>
      string(3) "pv0"
      [2]=>
      int(50)
      [3]=>
      array(0) {
      }
      [4]=>
      string(5) "unset"
      [5]=>
      string(5) "nosub"
    }
    [1]=>
    array(6) {
      [0]=>
      string(3) "a01"
      [1]=>
      int(1)
      [2]=>
      int(5110)
      [3]=>
      array(2) {
        [0]=>
        int(1)
        ["k"]=>
        array(1) {
          ["j"]=>
          int(1)
        }
      }
      [4]=>
      string(5) "unset"
      [5]=>
      string(5) "nosub"
    }
    [2]=>
    array(6) {
      [0]=>
      string(4) "a012"
      [1]=>
      int(2)
      [2]=>
      int(511210)
      [3]=>
      array(3) {
        [0]=>
        int(1)
        ["k"]=>
        array(1) {
          ["j"]=>
          int(2)
        }
        [1]=>
        int(2)
      }
      [4]=>
      string(5) "unset"
      [5]=>
      string(5) "nosub"
    }
    [3]=>
    int(511210)
  }
  ["S5"]=>
  array(4) {
    [0]=>
    array(6) {
      [0]=>
      string(2) "a0"
      [1]=>
      string(3) "pv0"
      [2]=>
      int(0)
      [3]=>
      array(0) {
      }
      [4]=>
      string(5) "unset"
      [5]=>
      string(2) "s5"
    }
    [1]=>
    array(6) {
      [0]=>
      string(3) "a01"
      [1]=>
      int(1)
      [2]=>
      int(2)
      [3]=>
      array(2) {
        [0]=>
        int(1)
        ["k"]=>
        array(1) {
          ["j"]=>
          int(1)
        }
      }
      [4]=>
      string(5) "unset"
      [5]=>
      string(2) "s5"
    }
    [2]=>
    array(6) {
      [0]=>
      string(4) "a012"
      [1]=>
      int(2)
      [2]=>
      int(5)
      [3]=>
      array(3) {
        [0]=>
        int(1)
        ["k"]=>
        array(1) {
          ["j"]=>
          int(2)
        }
        [1]=>
        int(2)
      }
      [4]=>
      string(5) "unset"
      [5]=>
      string(2) "s5"
    }
    [3]=>
    int(5)
  }
  ["S6"]=>
  array(4) {
    [0]=>
    array(6) {
      [0]=>
      string(2) "a0"
      [1]=>
      string(3) "pv0"
      [2]=>
      int(0)
      [3]=>
      array(0) {
      }
      [4]=>
      string(5) "unset"
      [5]=>
      string(5) "nosub"
    }
    [1]=>
    array(6) {
      [0]=>
      string(3) "a01"
      [1]=>
      int(1)
      [2]=>
      int(2)
      [3]=>
      array(2) {
        [0]=>
        int(1)
        ["k"]=>
        array(1) {
          ["j"]=>
          int(1)
        }
      }
      [4]=>
      string(5) "unset"
      [5]=>
      string(5) "nosub"
    }
    [2]=>
    array(6) {
      [0]=>
      string(4) "a012"
      [1]=>
      int(2)
      [2]=>
      int(5)
      [3]=>
      array(3) {
        [0]=>
        int(1)
        ["k"]=>
        array(1) {
          ["j"]=>
          int(2)
        }
        [1]=>
        int(2)
      }
      [4]=>
      string(5) "unset"
      [5]=>
      string(5) "nosub"
    }
    [3]=>
    int(5)
  }
  ["S7"]=>
  array(4) {
    [0]=>
    array(6) {
      [0]=>
      string(2) "a0"
      [1]=>
      string(3) "pv0"
      [2]=>
      int(0)
      [3]=>
      array(0) {
      }
      [4]=>
      string(5) "unset"
      [5]=>
      string(2) "s7"
    }
    [1]=>
    array(6) {
      [0]=>
      string(3) "a01"
      [1]=>
      int(1)
      [2]=>
      int(2)
      [3]=>
      array(2) {
        [0]=>
        int(1)
        ["k"]=>
        array(1) {
          ["j"]=>
          int(1)
        }
      }
      [4]=>
      string(5) "unset"
      [5]=>
      string(2) "s7"
    }
    [2]=>
    array(6) {
      [0]=>
      string(4) "a012"
      [1]=>
      int(2)
      [2]=>
      int(5)
      [3]=>
      array(3) {
        [0]=>
        int(1)
        ["k"]=>
        array(1) {
          ["j"]=>
          int(2)
        }
        [1]=>
        int(2)
      }
      [4]=>
      string(5) "unset"
      [5]=>
      string(2) "s7"
    }
    [3]=>
    int(5)
  }
}
-- run 1
hook
hook
hook
hook
hook
hook
hook
hook
array(8) {
  ["S0"]=>
  array(4) {
    [0]=>
    array(6) {
      [0]=>
      string(2) "a0"
      [1]=>
      string(3) "pv0"
      [2]=>
      int(0)
      [3]=>
      array(0) {
      }
      [4]=>
      string(5) "unset"
      [5]=>
      string(5) "nosub"
    }
    [1]=>
    array(6) {
      [0]=>
      string(3) "a02"
      [1]=>
      int(2)
      [2]=>
      int(3)
      [3]=>
      array(2) {
        [0]=>
        int(2)
        ["k"]=>
        array(1) {
          ["j"]=>
          int(2)
        }
      }
      [4]=>
      string(5) "unset"
      [5]=>
      string(5) "nosub"
    }
    [2]=>
    array(6) {
      [0]=>
      string(4) "a022"
      [1]=>
      int(2)
      [2]=>
      int(6)
      [3]=>
      array(3) {
        [0]=>
        int(2)
        ["k"]=>
        array(1) {
          ["j"]=>
          int(2)
        }
        [1]=>
        int(2)
      }
      [4]=>
      string(5) "unset"
      [5]=>
      string(5) "nosub"
    }
    [3]=>
    int(6)
  }
  ["S1"]=>
  array(4) {
    [0]=>
    array(6) {
      [0]=>
      string(2) "a1"
      [1]=>
      string(3) "pv0"
      [2]=>
      int(0)
      [3]=>
      array(0) {
      }
      [4]=>
      string(5) "unset"
      [5]=>
      string(2) "s1"
    }
    [1]=>
    array(6) {
      [0]=>
      string(3) "a12"
      [1]=>
      int(2)
      [2]=>
      int(3)
      [3]=>
      array(2) {
        [0]=>
        int(2)
        ["k"]=>
        array(1) {
          ["j"]=>
          int(2)
        }
      }
      [4]=>
      string(5) "unset"
      [5]=>
      string(2) "s1"
    }
    [2]=>
    array(6) {
      [0]=>
      string(4) "a122"
      [1]=>
      int(2)
      [2]=>
      int(6)
      [3]=>
      array(3) {
        [0]=>
        int(2)
        ["k"]=>
        array(1) {
          ["j"]=>
          int(2)
        }
        [1]=>
        int(2)
      }
      [4]=>
      string(5) "unset"
      [5]=>
      string(2) "s1"
    }
    [3]=>
    int(6)
  }
  ["S2"]=>
  array(4) {
    [0]=>
    array(6) {
      [0]=>
      string(2) "a2"
      [1]=>
      string(3) "pv0"
      [2]=>
      int(0)
      [3]=>
      array(0) {
      }
      [4]=>
      string(5) "unset"
      [5]=>
      string(2) "s2"
    }
    [1]=>
    array(6) {
      [0]=>
      string(3) "a22"
      [1]=>
      int(2)
      [2]=>
      int(3)
      [3]=>
      array(2) {
        [0]=>
        int(2)
        ["k"]=>
        array(1) {
          ["j"]=>
          int(2)
        }
      }
      [4]=>
      string(5) "unset"
      [5]=>
      string(2) "s2"
    }
    [2]=>
    array(6) {
      [0]=>
      string(4) "a222"
      [1]=>
      int(2)
      [2]=>
      int(6)
      [3]=>
      array(3) {
        [0]=>
        int(2)
        ["k"]=>
        array(1) {
          ["j"]=>
          int(2)
        }
        [1]=>
        int(2)
      }
      [4]=>
      string(5) "unset"
      [5]=>
      string(2) "s2"
    }
    [3]=>
    int(6)
  }
  ["S3"]=>
  array(4) {
    [0]=>
    array(6) {
      [0]=>
      string(2) "a0"
      [1]=>
      string(3) "pv0"
      [2]=>
      int(0)
      [3]=>
      array(0) {
      }
      [4]=>
      string(5) "unset"
      [5]=>
      string(9) "magic sub"
    }
    [1]=>
    array(6) {
      [0]=>
      string(3) "a02"
      [1]=>
      int(2)
      [2]=>
      int(3)
      [3]=>
      array(2) {
        [0]=>
        int(2)
        ["k"]=>
        array(1) {
          ["j"]=>
          int(2)
        }
      }
      [4]=>
      string(10) "magic late"
      [5]=>
      string(9) "magic sub"
    }
    [2]=>
    array(6) {
      [0]=>
      string(4) "a022"
      [1]=>
      int(2)
      [2]=>
      int(6)
      [3]=>
      array(3) {
        [0]=>
        int(2)
        ["k"]=>
        array(1) {
          ["j"]=>
          int(2)
        }
        [1]=>
        int(2)
      }
      [4]=>
      string(10) "magic late"
      [5]=>
      string(9) "magic sub"
    }
    [3]=>
    int(6)
  }
  ["S4"]=>
  array(4) {
    [0]=>
    array(6) {
      [0]=>
      string(2) "a0"
      [1]=>
      string(3) "pv0"
      [2]=>
      int(50)
      [3]=>
      array(0) {
      }
      [4]=>
      string(5) "unset"
      [5]=>
      string(5) "nosub"
    }
    [1]=>
    array(6) {
      [0]=>
      string(3) "a02"
      [1]=>
      int(2)
      [2]=>
      int(5210)
      [3]=>
      array(2) {
        [0]=>
        int(2)
        ["k"]=>
        array(1) {
          ["j"]=>
          int(2)
        }
      }
      [4]=>
      string(5) "unset"
      [5]=>
      string(5) "nosub"
    }
    [2]=>
    array(6) {
      [0]=>
      string(4) "a022"
      [1]=>
      int(2)
      [2]=>
      int(521210)
      [3]=>
      array(3) {
        [0]=>
        int(2)
        ["k"]=>
        array(1) {
          ["j"]=>
          int(2)
        }
        [1]=>
        int(2)
      }
      [4]=>
      string(5) "unset"
      [5]=>
      string(5) "nosub"
    }
    [3]=>
    int(521210)
  }
  ["S5"]=>
  array(4) {
    [0]=>
    array(6) {
      [0]=>
      string(2) "a0"
      [1]=>
      string(3) "pv0"
      [2]=>
      int(0)
      [3]=>
      array(0) {
      }
      [4]=>
      string(5) "unset"
      [5]=>
      string(2) "s5"
    }
    [1]=>
    array(6) {
      [0]=>
      string(3) "a02"
      [1]=>
      int(2)
      [2]=>
      int(3)
      [3]=>
      array(2) {
        [0]=>
        int(2)
        ["k"]=>
        array(1) {
          ["j"]=>
          int(2)
        }
      }
      [4]=>
      string(5) "unset"
      [5]=>
      string(2) "s5"
    }
    [2]=>
    array(6) {
      [0]=>
      string(4) "a022"
      [1]=>
      int(2)
      [2]=>
      int(6)
      [3]=>
      array(3) {
        [0]=>
        int(2)
        ["k"]=>
        array(1) {
          ["j"]=>
          int(2)
        }
        [1]=>
        int(2)
      }
      [4]=>
      string(5) "unset"
      [5]=>
      string(2) "s5"
    }
    [3]=>
    int(6)
  }
  ["S6"]=>
  array(4) {
    [0]=>
    array(6) {
      [0]=>
      string(2) "a0"
      [1]=>
      string(3) "pv0"
      [2]=>
      int(0)
      [3]=>
      array(0) {
      }
      [4]=>
      string(5) "unset"
      [5]=>
      string(5) "nosub"
    }
    [1]=>
    array(6) {
      [0]=>
      string(3) "a02"
      [1]=>
      int(2)
      [2]=>
      int(3)
      [3]=>
      array(2) {
        [0]=>
        int(2)
        ["k"]=>
        array(1) {
          ["j"]=>
          int(2)
        }
      }
      [4]=>
      string(5) "unset"
      [5]=>
      string(5) "nosub"
    }
    [2]=>
    array(6) {
      [0]=>
      string(4) "a022"
      [1]=>
      int(2)
      [2]=>
      int(6)
      [3]=>
      array(3) {
        [0]=>
        int(2)
        ["k"]=>
        array(1) {
          ["j"]=>
          int(2)
        }
        [1]=>
        int(2)
      }
      [4]=>
      string(5) "unset"
      [5]=>
      string(5) "nosub"
    }
    [3]=>
    int(6)
  }
  ["S7"]=>
  array(4) {
    [0]=>
    array(6) {
      [0]=>
      string(2) "a0"
      [1]=>
      string(3) "pv0"
      [2]=>
      int(0)
      [3]=>
      array(0) {
      }
      [4]=>
      string(5) "unset"
      [5]=>
      string(2) "s7"
    }
    [1]=>
    array(6) {
      [0]=>
      string(3) "a02"
      [1]=>
      int(2)
      [2]=>
      int(3)
      [3]=>
      array(2) {
        [0]=>
        int(2)
        ["k"]=>
        array(1) {
          ["j"]=>
          int(2)
        }
      }
      [4]=>
      string(5) "unset"
      [5]=>
      string(2) "s7"
    }
    [2]=>
    array(6) {
      [0]=>
      string(4) "a022"
      [1]=>
      int(2)
      [2]=>
      int(6)
      [3]=>
      array(3) {
        [0]=>
        int(2)
        ["k"]=>
        array(1) {
          ["j"]=>
          int(2)
        }
        [1]=>
        int(2)
      }
      [4]=>
      string(5) "unset"
      [5]=>
      string(2) "s7"
    }
    [3]=>
    int(6)
  }
}
-- run 2
hook
hook
hook
hook
hook
hook
hook
hook
array(8) {
  ["S0"]=>
  array(4) {
    [0]=>
    array(6) {
      [0]=>
      string(2) "a0"
      [1]=>
      string(3) "pv0"
      [2]=>
      int(0)
      [3]=>
      array(0) {
      }
      [4]=>
      string(5) "unset"
      [5]=>
      string(5) "nosub"
    }
    [1]=>
    array(6) {
      [0]=>
      string(3) "a03"
      [1]=>
      int(3)
      [2]=>
      int(4)
      [3]=>
      array(2) {
        [0]=>
        int(3)
        ["k"]=>
        array(1) {
          ["j"]=>
          int(3)
        }
      }
      [4]=>
      string(5) "unset"
      [5]=>
      string(5) "nosub"
    }
    [2]=>
    array(6) {
      [0]=>
      string(4) "a032"
      [1]=>
      int(2)
      [2]=>
      int(7)
      [3]=>
      array(3) {
        [0]=>
        int(3)
        ["k"]=>
        array(1) {
          ["j"]=>
          int(2)
        }
        [1]=>
        int(2)
      }
      [4]=>
      string(5) "unset"
      [5]=>
      string(5) "nosub"
    }
    [3]=>
    int(7)
  }
  ["S1"]=>
  array(4) {
    [0]=>
    array(6) {
      [0]=>
      string(2) "a1"
      [1]=>
      string(3) "pv0"
      [2]=>
      int(0)
      [3]=>
      array(0) {
      }
      [4]=>
      string(5) "unset"
      [5]=>
      string(2) "s1"
    }
    [1]=>
    array(6) {
      [0]=>
      string(3) "a13"
      [1]=>
      int(3)
      [2]=>
      int(4)
      [3]=>
      array(2) {
        [0]=>
        int(3)
        ["k"]=>
        array(1) {
          ["j"]=>
          int(3)
        }
      }
      [4]=>
      string(5) "unset"
      [5]=>
      string(2) "s1"
    }
    [2]=>
    array(6) {
      [0]=>
      string(4) "a132"
      [1]=>
      int(2)
      [2]=>
      int(7)
      [3]=>
      array(3) {
        [0]=>
        int(3)
        ["k"]=>
        array(1) {
          ["j"]=>
          int(2)
        }
        [1]=>
        int(2)
      }
      [4]=>
      string(5) "unset"
      [5]=>
      string(2) "s1"
    }
    [3]=>
    int(7)
  }
  ["S2"]=>
  array(4) {
    [0]=>
    array(6) {
      [0]=>
      string(2) "a2"
      [1]=>
      string(3) "pv0"
      [2]=>
      int(0)
      [3]=>
      array(0) {
      }
      [4]=>
      string(5) "unset"
      [5]=>
      string(2) "s2"
    }
    [1]=>
    array(6) {
      [0]=>
      string(3) "a23"
      [1]=>
      int(3)
      [2]=>
      int(4)
      [3]=>
      array(2) {
        [0]=>
        int(3)
        ["k"]=>
        array(1) {
          ["j"]=>
          int(3)
        }
      }
      [4]=>
      string(5) "unset"
      [5]=>
      string(2) "s2"
    }
    [2]=>
    array(6) {
      [0]=>
      string(4) "a232"
      [1]=>
      int(2)
      [2]=>
      int(7)
      [3]=>
      array(3) {
        [0]=>
        int(3)
        ["k"]=>
        array(1) {
          ["j"]=>
          int(2)
        }
        [1]=>
        int(2)
      }
      [4]=>
      string(5) "unset"
      [5]=>
      string(2) "s2"
    }
    [3]=>
    int(7)
  }
  ["S3"]=>
  array(4) {
    [0]=>
    array(6) {
      [0]=>
      string(2) "a0"
      [1]=>
      string(3) "pv0"
      [2]=>
      int(0)
      [3]=>
      array(0) {
      }
      [4]=>
      string(5) "unset"
      [5]=>
      string(9) "magic sub"
    }
    [1]=>
    array(6) {
      [0]=>
      string(3) "a03"
      [1]=>
      int(3)
      [2]=>
      int(4)
      [3]=>
      array(2) {
        [0]=>
        int(3)
        ["k"]=>
        array(1) {
          ["j"]=>
          int(3)
        }
      }
      [4]=>
      string(10) "magic late"
      [5]=>
      string(9) "magic sub"
    }
    [2]=>
    array(6) {
      [0]=>
      string(4) "a032"
      [1]=>
      int(2)
      [2]=>
      int(7)
      [3]=>
      array(3) {
        [0]=>
        int(3)
        ["k"]=>
        array(1) {
          ["j"]=>
          int(2)
        }
        [1]=>
        int(2)
      }
      [4]=>
      string(10) "magic late"
      [5]=>
      string(9) "magic sub"
    }
    [3]=>
    int(7)
  }
  ["S4"]=>
  array(4) {
    [0]=>
    array(6) {
      [0]=>
      string(2) "a0"
      [1]=>
      string(3) "pv0"
      [2]=>
      int(50)
      [3]=>
      array(0) {
      }
      [4]=>
      string(5) "unset"
      [5]=>
      string(5) "nosub"
    }
    [1]=>
    array(6) {
      [0]=>
      string(3) "a03"
      [1]=>
      int(3)
      [2]=>
      int(5310)
      [3]=>
      array(2) {
        [0]=>
        int(3)
        ["k"]=>
        array(1) {
          ["j"]=>
          int(3)
        }
      }
      [4]=>
      string(5) "unset"
      [5]=>
      string(5) "nosub"
    }
    [2]=>
    array(6) {
      [0]=>
      string(4) "a032"
      [1]=>
      int(2)
      [2]=>
      int(531210)
      [3]=>
      array(3) {
        [0]=>
        int(3)
        ["k"]=>
        array(1) {
          ["j"]=>
          int(2)
        }
        [1]=>
        int(2)
      }
      [4]=>
      string(5) "unset"
      [5]=>
      string(5) "nosub"
    }
    [3]=>
    int(531210)
  }
  ["S5"]=>
  array(4) {
    [0]=>
    array(6) {
      [0]=>
      string(2) "a0"
      [1]=>
      string(3) "pv0"
      [2]=>
      int(0)
      [3]=>
      array(0) {
      }
      [4]=>
      string(5) "unset"
      [5]=>
      string(2) "s5"
    }
    [1]=>
    array(6) {
      [0]=>
      string(3) "a03"
      [1]=>
      int(3)
      [2]=>
      int(4)
      [3]=>
      array(2) {
        [0]=>
        int(3)
        ["k"]=>
        array(1) {
          ["j"]=>
          int(3)
        }
      }
      [4]=>
      string(5) "unset"
      [5]=>
      string(2) "s5"
    }
    [2]=>
    array(6) {
      [0]=>
      string(4) "a032"
      [1]=>
      int(2)
      [2]=>
      int(7)
      [3]=>
      array(3) {
        [0]=>
        int(3)
        ["k"]=>
        array(1) {
          ["j"]=>
          int(2)
        }
        [1]=>
        int(2)
      }
      [4]=>
      string(5) "unset"
      [5]=>
      string(2) "s5"
    }
    [3]=>
    int(7)
  }
  ["S6"]=>
  array(4) {
    [0]=>
    array(6) {
      [0]=>
      string(2) "a0"
      [1]=>
      string(3) "pv0"
      [2]=>
      int(0)
      [3]=>
      array(0) {
      }
      [4]=>
      string(5) "unset"
      [5]=>
      string(5) "nosub"
    }
    [1]=>
    array(6) {
      [0]=>
      string(3) "a03"
      [1]=>
      int(3)
      [2]=>
      int(4)
      [3]=>
      array(2) {
        [0]=>
        int(3)
        ["k"]=>
        array(1) {
          ["j"]=>
          int(3)
        }
      }
      [4]=>
      string(5) "unset"
      [5]=>
      string(5) "nosub"
    }
    [2]=>
    array(6) {
      [0]=>
      string(4) "a032"
      [1]=>
      int(2)
      [2]=>
      int(7)
      [3]=>
      array(3) {
        [0]=>
        int(3)
        ["k"]=>
        array(1) {
          ["j"]=>
          int(2)
        }
        [1]=>
        int(2)
      }
      [4]=>
      string(5) "unset"
      [5]=>
      string(5) "nosub"
    }
    [3]=>
    int(7)
  }
  ["S7"]=>
  array(4) {
    [0]=>
    array(6) {
      [0]=>
      string(2) "a0"
      [1]=>
      string(3) "pv0"
      [2]=>
      int(0)
      [3]=>
      array(0) {
      }
      [4]=>
      string(5) "unset"
      [5]=>
      string(2) "s7"
    }
    [1]=>
    array(6) {
      [0]=>
      string(3) "a03"
      [1]=>
      int(3)
      [2]=>
      int(4)
      [3]=>
      array(2) {
        [0]=>
        int(3)
        ["k"]=>
        array(1) {
          ["j"]=>
          int(3)
        }
      }
      [4]=>
      string(5) "unset"
      [5]=>
      string(2) "s7"
    }
    [2]=>
    array(6) {
      [0]=>
      string(4) "a032"
      [1]=>
      int(2)
      [2]=>
      int(7)
      [3]=>
      array(3) {
        [0]=>
        int(3)
        ["k"]=>
        array(1) {
          ["j"]=>
          int(2)
        }
        [1]=>
        int(2)
      }
      [4]=>
      string(5) "unset"
      [5]=>
      string(2) "s7"
    }
    [3]=>
    int(7)
  }
}
== sub only
array(5) {
  [0]=>
  array(3) {
    [0]=>
    string(2) "q1"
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
    string(2) "q2"
    [1]=>
    array(1) {
      [0]=>
      int(0)
    }
    [2]=>
    int(0)
  }
  [2]=>
  array(3) {
    [0]=>
    string(2) "q1"
    [1]=>
    array(1) {
      [0]=>
      int(0)
    }
    [2]=>
    int(0)
  }
  [3]=>
  array(3) {
    [0]=>
    string(2) "q2"
    [1]=>
    array(1) {
      [0]=>
      int(0)
    }
    [2]=>
    int(0)
  }
  [4]=>
  string(39) "Cannot access private property Q3::$val"
}
-- run 1
array(5) {
  [0]=>
  array(3) {
    [0]=>
    string(2) "q1"
    [1]=>
    array(1) {
      [1]=>
      int(1)
    }
    [2]=>
    int(1)
  }
  [1]=>
  array(3) {
    [0]=>
    string(2) "q2"
    [1]=>
    array(1) {
      [1]=>
      int(1)
    }
    [2]=>
    int(1)
  }
  [2]=>
  array(3) {
    [0]=>
    string(2) "q1"
    [1]=>
    array(1) {
      [1]=>
      int(1)
    }
    [2]=>
    int(1)
  }
  [3]=>
  array(3) {
    [0]=>
    string(2) "q2"
    [1]=>
    array(1) {
      [1]=>
      int(1)
    }
    [2]=>
    int(1)
  }
  [4]=>
  string(39) "Cannot access private property Q3::$val"
}
-- run 2
array(5) {
  [0]=>
  array(3) {
    [0]=>
    string(2) "q1"
    [1]=>
    array(1) {
      [2]=>
      int(2)
    }
    [2]=>
    int(2)
  }
  [1]=>
  array(3) {
    [0]=>
    string(2) "q2"
    [1]=>
    array(1) {
      [2]=>
      int(2)
    }
    [2]=>
    int(2)
  }
  [2]=>
  array(3) {
    [0]=>
    string(2) "q1"
    [1]=>
    array(1) {
      [2]=>
      int(2)
    }
    [2]=>
    int(2)
  }
  [3]=>
  array(3) {
    [0]=>
    string(2) "q2"
    [1]=>
    array(1) {
      [2]=>
      int(2)
    }
    [2]=>
    int(2)
  }
  [4]=>
  string(39) "Cannot access private property Q3::$val"
}
