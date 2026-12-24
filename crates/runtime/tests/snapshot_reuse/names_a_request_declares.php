<?php
// The same code meets classes, aliases and functions that only some requests declare.
namespace App;

interface Named { public function name(): string; }
class Known implements Named
{
    public $loose = 1;
    public ?Named $child = null;
    public Later|Known|null $typed = null;
    public ?Other $other = null;
    public static int $made = 0;
    public function name(): string { return 'known'; }
    public static function make(): static { static::$made++; return new static; }
}
class Box
{
    public array $items = [];
    public function put(object $x) { $this->items[] = $x; return $x->loose; }
    public function set($x, $y) { $x->child = $y; return $x->child->name(); }
    public function typed($x, $y) { try { $x->typed = $y; return get_class($x->typed); } catch (\TypeError $e) { return $e->getMessage(); } }
    public function other($x, $y) { try { $x->other = $y; return get_class($x->other); } catch (\TypeError $e) { return $e->getMessage(); } }
    public function is($x) { return $x instanceof Later ? 'later' : 'not later'; }
    public function make($class) { return $class::make(); }
    public function find() { return class_exists('App\Later', false) ? Later::make()->name() : 'none'; }
    public function catch($x) { try { throw $x; } catch (LaterError $e) { return 'later error'; } catch (\Exception $e) { return 'exception'; } }
}
$box = new Box;
\Phera\snapshot();
$n = (int) $_GET['n'];
$use = function () use ($box) {
    $class = class_exists('App\Later', false) ? 'App\Later' : Known::class;
    for ($i = 0; $i < 3; $i++) {
        $x = $box->make($class);
        echo $box->put($x), ' ', $box->set($x, new Known), ' ', $box->set(new Known, $x), ' ', $box->is($x), ' ', $box->find(), ' ';
        echo $box->typed(new Known, $x), ' ', $box->other(new Known, $x), ' ', $box->catch(new \RuntimeException), "\n";
    }
    echo Known::$made, count($box->items), "\n";
};
if ($n === 1) {
    eval('namespace App; class Later extends Known { public $first = 0; public $loose = 2; public function name(): string { return "later"; } } class LaterError extends \RuntimeException {}');
    echo $box->catch(new LaterError), "\n";
} elseif ($n === 2) {
    eval('namespace App; class Unrelated {} class Later extends Known { public $loose = 3; private $x = 5; public function name(): string { return "other later"; } public function __get($n) { return "magic"; } }');
} elseif ($n === 3) {
    class_alias(Known::class, 'App\Later');
    class_alias(Known::class, 'App\Other');
    class_alias('RuntimeException', 'App\LaterError');
}
$use();
