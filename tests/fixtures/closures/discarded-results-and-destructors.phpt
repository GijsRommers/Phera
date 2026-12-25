--TEST--
Unused results and frames are freed in PHP's order
--FILE--
<?php
// Results nobody uses go in PHP's order: a returned variable in its own
// place among the variables, a temporary one before them.
class Noisy
{
    public function __construct(public string $name) {}
    public function __destruct() { echo "~{$this->name} "; }
    public function own() { $a = new Noisy('a'); $b = new Noisy('b'); return $b; }
}
function first() { $a = new Noisy('a'); $b = new Noisy('b'); $c = new Noisy('c'); return $a; }
function middle() { $a = new Noisy('a'); $b = new Noisy('b'); $c = new Noisy('c'); return $b; }
function temporary() { $a = new Noisy('a'); $b = new Noisy('b'); return new Noisy('temporary'); }
function run(): void
{
    $captured = new Noisy('captured');
    $closure = function ($argument) use ($captured) { $local = new Noisy('local'); return $local; };
    for ($round = 0; $round < 2; $round++) {
        first(); echo "\n";
        middle(); echo "\n";
        temporary(); echo "\n";
        $kept = middle(); echo "kept\n";
        $kept = null; echo "\n";
        (new Noisy('this'))->own(); echo "\n";
        $closure(new Noisy('argument')); echo "\n";
        (function () { return new Noisy('from a temporary closure'); })(); echo "\n";
        [new Noisy('receiver'), 'own'](new Noisy('surplus')); echo "\n";
    }
    echo "end\n";
}
run();
--EXPECT--
~a ~b ~c 
~a ~b ~c 
~temporary ~a ~b 
~a ~c kept
~b 
~a ~b ~this 
~argument ~local 
~from a temporary closure 
~a ~b ~surplus ~receiver 
~a ~b ~c 
~a ~b ~c 
~temporary ~a ~b 
~a ~c kept
~b 
~a ~b ~this 
~argument ~local 
~from a temporary closure 
~a ~b ~surplus ~receiver 
end
~captured 