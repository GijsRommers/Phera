--TEST--
The original of a clone is released before the variable it is assigned to
--FILE--
<?php
class D {
    public function __construct(public $n) {}
    public function __clone() { $this->n .= "'"; }
    public function __destruct() { echo "~{$this->n} "; }
}
function variable() { $b = new D('old'); $b = clone new D('new'); echo 'after '; }
function same() { $b = new D('old'); $b = clone $b; echo 'after '; }
function property() { $o = new stdClass; $o->b = new D('old'); $o->b = clone new D('new'); echo 'after '; }
function element() { $o = [new D('old')]; $o[0] = clone new D('new'); echo 'after '; }
function cast() { $b = new D('old'); $b = (bool) new D('new'); echo 'after '; }
function not() { $b = new D('old'); $b = !new D('new'); echo 'after '; }
function instance() { $b = new D('old'); $b = new D('new') instanceof D; echo 'after '; }
foreach (['variable', 'same', 'property', 'element', 'cast', 'not', 'instance'] as $f) { $f(); echo $f, "\n"; }
--EXPECT--
~new ~old after ~new' variable
~old after ~old' same
~new ~old after ~new' property
~new ~old after ~new' element
~new ~old after cast
~new ~old after not
~new ~old after instance
