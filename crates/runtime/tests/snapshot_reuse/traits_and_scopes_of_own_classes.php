<?php
// Code of the snapshot runs for classes that a request made, anonymous ones included.
trait Counts
{
    private $n = 0;
    protected static int $all = 0;
    public function hit($other = null) { $this->n++; static::$all++; return $this->n . static::$all . $this->peek($other) . self::kind() . static::kind(); }
    private function peek($other) { try { return $other === null ? '-' : $other->secret(); } catch (Error $e) { return $e->getMessage(); } }
    public static function kind() { return strlen(static::class) > 30 ? 'anonymous' : static::class; }
    public function same($x) { return $x instanceof self ? 'self' : 'other'; }
}
class Base { public $list = []; protected function secret() { return 'secret'; } public function open($x) { return $x->hidden ?? 'none'; } }
class Known extends Base { use Counts; private $hidden = 'known'; }
class Runner
{
    public $log = [];
    public function run($x, $o) { $r = [$x->hit(), $x->hit($o), $x->same($o), $x->open($x)]; $x->list[] = 1; $x->extra = count($x->list); return implode(',', $r) . $x->extra; }
    public function bound($f, $x) { return Closure::bind($f, $x, get_class($x))(); }
}
#[AllowDynamicProperties] class Loose extends Known {}
$runner = new Runner;
$read = function () { return isset($this->hidden) ? $this->hidden : 'unset'; };
$known = new Loose;
Phera\snapshot();
$n = (int) $_GET['n'];
$make = [
    fn() => new Loose,
    fn() => new #[AllowDynamicProperties] class extends Base { use Counts; private $hidden = 'one'; },
    fn() => new #[AllowDynamicProperties] class { use Counts; public $list = [5]; private $hidden = 'two'; private function secret() { return 'own'; } public function open($x) { return $x->hidden; } },
    fn() => eval('return new #[AllowDynamicProperties] class extends Known { public $first = 1; public $hidden = "three"; protected function secret() { return "evaluated"; } };'),
][$n];
for ($i = 0; $i < 4; $i++) {
    $x = $make();
    foreach ([$x, $known] as $a) {
        foreach ([$x, $known, new Base] as $b) {
            echo $runner->run($a, $b), ' ';
        }
    }
    echo $runner->bound($read, $x), ' ', $runner->bound($read, $known), "\n";
}
