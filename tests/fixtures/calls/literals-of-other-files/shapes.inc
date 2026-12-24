<?php
// The literals of this file, in its own order: the callers count others.
const SHAPES = ['shapes', 1.25];
trait Labels {
    public $label = 'trait default';
    function traitLabel($k) { $own = 'trait own'; if ($k < 0) { return $own; } return 'trait label'; }
    function traitKeep($value) { $old = 'trait old'; if ($value === $old) { return 1; } $this->label = $value; return $this->label; }
    static function traitStatic() { $x = 1; if ($x > 3) { return 'trait never'; } return 'trait static'; }
}
class Shape {
    public $name; public $list = [];
    function __construct($name = 'shape unnamed') { $own = 'shape own'; if ($name === $own) { $name = 'shape same'; } $this->name = $name; }
    function text($k) { if ($k < 0) { return 'shape early'; } return 'shape text'; }
    function number($k) { if ($k < 0) { return 0.5; } return 6.75; }
    function big($k) { if ($k < 0) { return 1; } return 9007199254740993; }
    function table($k) { if ($k < 0) { return ['shape', 'early']; } return ['shape', ['table', 2.5]]; }
    function same($value, $k) { $own = 'shape other'; if ($k < 0) { return $own; } return $value; }
    function typed(string $value, int $k): string { $own = 'shape typed'; if ($k < 0) { return $own; } return $value; }
    function optional($k, $value = 'shape optional') { $own = 'shape other'; if ($k < 0) { return $own; } return $value; }
    function keep($value) { $own = 'shape kept'; if ($value === $own) { return 0; } $this->name = $value; return 1; }
    function add($value) { $own = 'shape added'; if ($value === $own) { return 0; } $this->list[] = $value; return 1; }
    function put($value) { $list = ['shape first', 'x']; $list[1] = $value; return $list; }
    function joined($value) { $own = 'shape joined '; if ($value === $own) { return $own; } return $own . $value; }
    function getter() { return 'shape getter'; }
    function nothing() { return; }
    static function make() { $x = 1; if ($x > 3) { return 'shape never'; } return 'shape made'; }
    static function leaf() { return 'shape leaf'; }
    static function values() { $x = 1; if ($x > 3) { return []; } return ['shape' => 'values']; }
    function fails($value, $k) { $own = 'shape failing'; if ($k === 390) { return $this->thrower($value, $own); } return $own; }
    private function thrower($value, $own) { throw new RuntimeException("$value and $own"); }
    function warns($value, $k) { $own = 'shape warns'; $list = [1]; if ($k === 390) { $x = $list[7]; } return $own; }
    function leaves($value, $k) { $own = 'shape leaves'; if ($k === 390) { $value = strrev($value) . $value; } return $value; }
}
class Promoted { function __construct(public $first, public string $second = 'promoted default', public $third = ['promoted']) {} }
