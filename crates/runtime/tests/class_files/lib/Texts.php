<?php class Texts { const A = Suit::Hearts; public $s = self::A; function show() { return $this->s->value . basename(__FILE__) . __LINE__; } }
