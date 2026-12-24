<?php
// Between the caller and shapes.inc.
$unused = ['middle literal one', 'middle literal two', 'middle literal three', 8.125];
class Middle extends Shape {
    use Labels;
    public $shape;
    function __construct($shape) { $this->shape = $shape; }
    function pass($value, $k) { $own = 'middle own'; if ($k < 0) { return $own; } return $this->shape->same($value, $k); }
    function answer($k) { $own = 'middle own'; if ($k < 0) { return $own; } return $this->shape->text($k); }
    function both($k) { $own = 'middle own'; $s = $this->shape->same('middle sent', $k); if ($s === $own) { return $own; } return $s; }
    function three($value, $k) { $a = $this->shape->joined($value); $b = $this->shape->joined('middle joined'); $c = 'middle end'; if ($a === $b) { return $c; } return $a . $b . $c; }
    function back($other, $k) { $own = 'middle own'; $s = $other->called('middle calls', $k); if ($s === $own) { return $own; } return $s; }
    static function chain() { $a = Shape::make(); $b = 'middle static'; if ($a === $b) { return $b; } return $a . $b; }
    static function straight() { $x = 1; if ($x > 3) { return 'middle never'; } return Shape::make(); }
    function build($k) { $p = new Promoted('middle first'); $s = new Shape('middle name'); if ($k < 0) { return $p; } return [$p->first, $p->second, $s->name]; }
}
