<?php
enum Suit: string { case H = 'h'; case S = 's'; const Best = self::S; static function pick($x) { return self::from($x); } } enum U { case A; case B; }
class Cfg { const SUIT = Suit::H; const LIST = ['u' => U::A, 'n' => [Suit::S]]; public $s = Suit::H; public function __construct(public readonly U $u = U::B) {} }
define('OBJ', new Cfg); $c = new Cfg(U::A); $map = [Suit::H->value => Suit::H, 'x' => Cfg::LIST]; $w = new WeakMap; $w[U::A] = 1;
Phera\snapshot();
$n = $_GET['n'];
if ($n == 1) { $c->s = Suit::S; $w[Suit::from('s')] = 2; } if ($n == 2) { $c = null; $map = null; } if ($n == 3) { $obj = OBJ; $obj->s = U::B; $w[U::A]++; }
print_r([OBJ, $c, $map]); var_dump(Suit::tryFrom('s') === Suit::pick('s'), Suit::Best, U::cases(), Cfg::SUIT === ($c->s ?? 0), count($w), $w[U::A]);
