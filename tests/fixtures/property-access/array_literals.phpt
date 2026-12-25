--TEST--
Array literals: keys, repeated keys, missing variables, nesting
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

check('literals', function($i){ $x='v'; $y=[1]; $u=&$y; $f=fn($q)=>[$q=>$q,'1'=>'s',1=>'t',-3=>$q,null=>1,true=>'b',1.7=>'f']; $e=['a'=>new D("dup$i"),'a'=>1,'b'=>$x,'c'=>[$x,$y,[$i,'k'=>$u]],'d'=>$i+1,'e'=>null,'f'=>false]; $m=[$i,'z'=>1,$i,5=>'five',$x,"$i"=>9]; return [$e,$m,$f('p'),[$undef,'k'=>$undef2],[...$y,...$m,2],[PHP_INT_MAX=>1,'n'=>2]]; });
check('literal full', function(){ return [PHP_INT_MAX=>1, 2]; });
check('literal bad key', function(){ $k=[]; return ['a'=>1,$k=>2]; });
--EXPECT--
== literals
~dup0
[8192: Using null as an array offset is deprecated, use an empty string instead]
[8192: Implicit conversion from float 1.7 to int loses precision]
[2: Undefined variable $undef]
[2: Undefined variable $undef2]
array(6) {
  [0]=>
  array(6) {
    ["a"]=>
    int(1)
    ["b"]=>
    string(1) "v"
    ["c"]=>
    array(3) {
      [0]=>
      string(1) "v"
      [1]=>
      array(1) {
        [0]=>
        int(1)
      }
      [2]=>
      array(2) {
        [0]=>
        int(0)
        ["k"]=>
        array(1) {
          [0]=>
          int(1)
        }
      }
    }
    ["d"]=>
    int(1)
    ["e"]=>
    NULL
    ["f"]=>
    bool(false)
  }
  [1]=>
  array(5) {
    [0]=>
    int(9)
    ["z"]=>
    int(1)
    [1]=>
    int(0)
    [5]=>
    string(4) "five"
    [6]=>
    string(1) "v"
  }
  [2]=>
  array(4) {
    ["p"]=>
    string(1) "p"
    [1]=>
    string(1) "f"
    [-3]=>
    string(1) "p"
    [""]=>
    int(1)
  }
  [3]=>
  array(2) {
    [0]=>
    NULL
    ["k"]=>
    NULL
  }
  [4]=>
  array(7) {
    [0]=>
    int(1)
    [1]=>
    int(9)
    ["z"]=>
    int(1)
    [2]=>
    int(0)
    [3]=>
    string(4) "five"
    [4]=>
    string(1) "v"
    [5]=>
    int(2)
  }
  [5]=>
  array(2) {
    [9223372036854775807]=>
    int(1)
    ["n"]=>
    int(2)
  }
}
-- run 1
~dup1
[8192: Using null as an array offset is deprecated, use an empty string instead]
[8192: Implicit conversion from float 1.7 to int loses precision]
[2: Undefined variable $undef]
[2: Undefined variable $undef2]
array(6) {
  [0]=>
  array(6) {
    ["a"]=>
    int(1)
    ["b"]=>
    string(1) "v"
    ["c"]=>
    array(3) {
      [0]=>
      string(1) "v"
      [1]=>
      array(1) {
        [0]=>
        int(1)
      }
      [2]=>
      array(2) {
        [0]=>
        int(1)
        ["k"]=>
        array(1) {
          [0]=>
          int(1)
        }
      }
    }
    ["d"]=>
    int(2)
    ["e"]=>
    NULL
    ["f"]=>
    bool(false)
  }
  [1]=>
  array(5) {
    [0]=>
    int(1)
    ["z"]=>
    int(1)
    [1]=>
    int(9)
    [5]=>
    string(4) "five"
    [6]=>
    string(1) "v"
  }
  [2]=>
  array(4) {
    ["p"]=>
    string(1) "p"
    [1]=>
    string(1) "f"
    [-3]=>
    string(1) "p"
    [""]=>
    int(1)
  }
  [3]=>
  array(2) {
    [0]=>
    NULL
    ["k"]=>
    NULL
  }
  [4]=>
  array(7) {
    [0]=>
    int(1)
    [1]=>
    int(1)
    ["z"]=>
    int(1)
    [2]=>
    int(9)
    [3]=>
    string(4) "five"
    [4]=>
    string(1) "v"
    [5]=>
    int(2)
  }
  [5]=>
  array(2) {
    [9223372036854775807]=>
    int(1)
    ["n"]=>
    int(2)
  }
}
-- run 2
~dup2
[8192: Using null as an array offset is deprecated, use an empty string instead]
[8192: Implicit conversion from float 1.7 to int loses precision]
[2: Undefined variable $undef]
[2: Undefined variable $undef2]
array(6) {
  [0]=>
  array(6) {
    ["a"]=>
    int(1)
    ["b"]=>
    string(1) "v"
    ["c"]=>
    array(3) {
      [0]=>
      string(1) "v"
      [1]=>
      array(1) {
        [0]=>
        int(1)
      }
      [2]=>
      array(2) {
        [0]=>
        int(2)
        ["k"]=>
        array(1) {
          [0]=>
          int(1)
        }
      }
    }
    ["d"]=>
    int(3)
    ["e"]=>
    NULL
    ["f"]=>
    bool(false)
  }
  [1]=>
  array(6) {
    [0]=>
    int(2)
    ["z"]=>
    int(1)
    [1]=>
    int(2)
    [5]=>
    string(4) "five"
    [6]=>
    string(1) "v"
    [2]=>
    int(9)
  }
  [2]=>
  array(4) {
    ["p"]=>
    string(1) "p"
    [1]=>
    string(1) "f"
    [-3]=>
    string(1) "p"
    [""]=>
    int(1)
  }
  [3]=>
  array(2) {
    [0]=>
    NULL
    ["k"]=>
    NULL
  }
  [4]=>
  array(8) {
    [0]=>
    int(1)
    [1]=>
    int(2)
    ["z"]=>
    int(1)
    [2]=>
    int(2)
    [3]=>
    string(4) "five"
    [4]=>
    string(1) "v"
    [5]=>
    int(9)
    [6]=>
    int(2)
  }
  [5]=>
  array(2) {
    [9223372036854775807]=>
    int(1)
    ["n"]=>
    int(2)
  }
}
== literal full
Error: Cannot add element to the array as the next element is already occupied
== literal bad key
TypeError: Cannot access offset of type array on array
