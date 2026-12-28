--TEST--
Method property arguments and packed results guard overrides, hooks, type conversions and references
--FILE--
<?php
class Reading {
    protected const START = 20;
    public $n = 3;
    protected function transform(int $n): int { return $n + 4; }
    public function adjust(): int { return static::START - $this->transform($this->n); }
    public function row(): array { return [$this->n, 'units']; }
}
class Child extends Reading {
    protected const START = 15;
    protected function transform(int $n): int { return $n - 2; }
}
class Traced extends Reading {
    protected function transform(int $n): int { echo "called\n"; return $n * 3; }
}
class Hooked {
    public $n { get { echo "read\n"; return 7; } }
    private function transform(int $n): int { return $n + 4; }
    public function adjust(): int { return $this->transform($this->n); }
    public function row(): array { return [$this->n, 'units']; }
}
class NeedsReference {
    public int $n = 6;
    private function increment(&$n) { return ++$n; }
    public function adjust(): int { return $this->increment($this->n); }
    public function row(): array { return [$this->n, 'units']; }
}
function show($reading) {
    try {
        $result = $reading->adjust();
        $out = $reading->row();
        echo $result, ':', implode(',', $out), "\n";
        $out[0] = 100;
    } catch (TypeError $e) {
        echo $e->getTrace()[0]['function'], "\n";
    }
}
$r = new Reading;
show($r);
$r->n = 4;
show($r);
show(new Child);
show(new Traced);
show(new Hooked);
show(new NeedsReference);
$n = 5;
$r->n =& $n;
show($r);
echo $n, "\n";
$n = '6';
show($r);
$n = [];
show($r);
?>
--EXPECT--
13:3,units
12:4,units
14:3,units
called
11:3,units
read
read
11:7,units
7:7,units
11:5,units
5
10:6,units
transform
