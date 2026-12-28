--TEST--
A call with more arguments than Tier 2 has bits for lends only the first eight
--FILE--
<?php
class Loud { function __construct(public string $n) {} function __destruct() { echo "~{$this->n} "; } }
class C {
    function last($a,$b,$c,$d,$e,$f,$g,$h,$i,$j,$k,$l,$m,$n,$o,$p,$q) { return $q; }
    function clears($a,$b,$c,$d,$e,$f,$g,$h,$i,$j,$k,$l,$m,$n,$o,$p,$q) { $q = null; return $a; }
    function clearsFirst($a,$b,$c,$d,$e,$f,$g,$h,$i,$j,$k,$l,$m,$n,$o,$p,$q) { $a = null; return $q; }
    function asks($a,$b,$c,$d,$e,$f,$g,$h,$i,$j,$k,$l,$m,$n,$o,$p,$q) {
        if ($p == 50) { var_dump(func_get_arg(0), func_get_arg(16)); }
        return $a;
    }
    function ninth($a,$b,$c,$d,$e,$f,$g,$h,$i) { return $i; }
    function eighth($a,$b,$c,$d,$e,$f,$g,$h,$i) { $i = null; return $h; }
    function wider($a,$b,$c,$d,$e,$f,$g,$h,$i,$j,$k,$l,$m,$n,$o,$p,$q,$r,$s,$t,$u,$v,$w,$x,$y) { $y = null; return $x; }
    static function fixed($a,$b,$c,$d,$e,$f,$g,$h,$i,$j,$k,$l,$m,$n,$o,$p,$q) { $q = null; return $a; }

    function runLast($x) {
        for ($i = 0; $i < 55; $i++) $r = $this->last(1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,$x);
        return [$x, $r];
    }
    function runClears($x) {
        for ($i = 0; $i < 55; $i++) $r = $this->clears(1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,$x);
        return [$x, $r];
    }
    function runBoth($x) {
        for ($i = 0; $i < 55; $i++) $r = $this->last($x,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,$x);
        return [$x, $r];
    }
    function runBothClears($x) {
        for ($i = 0; $i < 55; $i++) $r = $this->clears($x,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,$x);
        return [$x, $r];
    }
    function runBothClearsFirst($x) {
        for ($i = 0; $i < 55; $i++) $r = $this->clearsFirst($x,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,$x);
        return [$x, $r];
    }
    function runAsks($x) {
        for ($i = 0; $i < 55; $i++) $r = $this->asks(1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,$i,$x);
        return [$x, $r];
    }
    function runEdge($x) {
        for ($i = 0; $i < 55; $i++) { $r = $this->ninth(1,2,3,4,5,6,7,8,$x); $s = $this->eighth(1,2,3,4,5,6,7,$x,$x); }
        return [$x, $r, $s];
    }
    function runWider($x) {
        for ($i = 0; $i < 55; $i++) $r = $this->wider(1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,19,20,21,22,23,$x,$x);
        return [$x, $r];
    }
    function runFixed($x) {
        for ($i = 0; $i < 55; $i++) $r = self::fixed($x,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,$x);
        return [$x, $r];
    }
}
function plain($a,$b,$c,$d,$e,$f,$g,$h,$i,$j,$k,$l,$m,$n,$o,$p,$q) { return $a; }
function run_plain($x) {
    for ($i = 0; $i < 55; $i++) $r = plain($x . '!',2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,$x . '?');
    return [$x, $r];
}
function run_loud() {
    for ($i = 0; $i < 3; $i++) {
        plain(new Loud("a$i"),2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,new Loud("q$i"));
        echo "called ";
    }
}
$values = [[7], str_repeat('ab', 2), new ArrayObject([1])];
foreach (['runLast', 'runClears', 'runBoth', 'runBothClears', 'runBothClearsFirst', 'runAsks', 'runEdge', 'runWider', 'runFixed'] as $run) {
    foreach ($values as $value) {
        echo $run, ' ', json_encode((new C)->$run($value)), "\n";
    }
}
echo json_encode(run_plain('text')), "\n";
run_loud();
echo "\n", json_encode($values), "\n";
?>
--EXPECTF--
runLast [[7],[7]]
runLast ["abab","abab"]
runLast [{"0":1},{"0":1}]
runClears [[7],1]
runClears ["abab",1]
runClears [{"0":1},1]
runBoth [[7],[7]]
runBoth ["abab","abab"]
runBoth [{"0":1},{"0":1}]
runBothClears [[7],[7]]
runBothClears ["abab","abab"]
runBothClears [{"0":1},{"0":1}]
runBothClearsFirst [[7],[7]]
runBothClearsFirst ["abab","abab"]
runBothClearsFirst [{"0":1},{"0":1}]
runAsks int(1)
array(1) {
  [0]=>
  int(7)
}
[[7],1]
runAsks int(1)
string(4) "abab"
["abab",1]
runAsks int(1)
object(ArrayObject)#%d (1) {
  ["storage":"ArrayObject":private]=>
  array(1) {
    [0]=>
    int(1)
  }
}
[{"0":1},1]
runEdge [[7],[7],[7]]
runEdge ["abab","abab","abab"]
runEdge [{"0":1},{"0":1},{"0":1}]
runWider [[7],[7]]
runWider ["abab","abab"]
runWider [{"0":1},{"0":1}]
runFixed [[7],[7]]
runFixed ["abab","abab"]
runFixed [{"0":1},{"0":1}]
["text","text!"]
~a0 ~q0 called ~a1 ~q1 called ~a2 ~q2 called 
[[7],"abab",{"0":1}]
