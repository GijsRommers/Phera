<?php
// Each `mutate` value changes the boot's objects in another way. The report
// at the end shows everything a later request could wrongly inherit.
enum Level { case Low; case High; }
class Leaf {
    public int $int = 1;
    public string $text = 'boot';
    public bool $flag = false;
}
class Wide {
    public int $a = 1; public float $b = 1.5; public string $c = 'c';
    public array $d = ['k' => ['n' => 1]]; public bool $e = true; public ?string $f = null;
    private string $secret = 'none';
    public function keep(string $secret): void { $this->secret = $secret; }
}
class Pair {
    public ?Leaf $left = null; public ?Pair $peer = null; public mixed $any = null;
}
class Lists { public array $items = [1, 2, 3]; public array $map = ['x' => ['y' => 'z']]; public float $f = 0.0; }
#[AllowDynamicProperties] class Open { public int $known = 1; public int $unset; }
final class Fixed { public function __construct(public readonly string $name) {} }

$leaf = new Leaf; $other = new Leaf; $wide = new Wide; $lists = new Lists; $open = new Open;
$open->extra = 'boot';
$first = new Pair; $second = new Pair;
$first->left = $leaf; $first->peer = $second; $second->peer = $first;
$fixed = new Fixed('boot');
$all = [$leaf, $other, $wide, $lists, $open, $first, $second, $fixed];
$byName = ['leaf' => $leaf, 'wide' => $wide, 'n' => 1];
$map = new WeakMap; $map[$leaf] = 'boot'; $map[$wide] = ['v' => 1];
$weak = WeakReference::create($other);
$storage = new SplObjectStorage; $storage[$leaf] = 'boot';
$plain = [];
for ($i = 0; $i < 20; $i++) { $plain[] = new Leaf; }

if (function_exists('Phera\\snapshot')) Phera\snapshot();

function report(): void {
    global $leaf, $other, $wide, $lists, $open, $first, $second, $fixed, $all, $byName, $map, $weak, $storage, $plain;
    var_dump($all, $byName);
    foreach ($map as $key => $value) { echo spl_object_id($key), '=', json_encode($value), "\n"; }
    echo count($map), count($storage), json_encode($storage[$first->left] ?? null), "\n";
    var_dump($weak->get() === $all[1], $first->peer?->peer === $first, $first->left === $leaf);
    foreach ($plain as $p) { echo spl_object_id($p), $p->int, $p->text, (int) $p->flag, ' '; }
    echo spl_object_id(new stdClass), "\n";
}
function deep(int $n): never { if ($n > 0) deep($n - 1); throw new LogicException('stop'); }

$mutate = (int) ($_GET['mutate'] ?? getenv('MUTATE'));
switch ($mutate) {
    case 1: $leaf->text = 'private'; break;
    case 2: $leaf->text .= ' private'; break;
    case 3: $leaf->text[0] = 'X'; break;
    case 4: $leaf->flag = true; $wide->e = false; break;
    case 5: $wide->f = 'private'; $wide->c .= '!'; break;
    case 6: $wide->d['k']['n']++; $wide->d[] = 'private'; break;
    case 7: $lists->items[] = 4; $lists->map['x']['y'] .= 'private'; break;
    case 8: sort($lists->items); array_pop($lists->items); break;
    case 9: $wide->keep('private'); break;
    case 10: $open->extra = 'private'; break;
    case 11: $open->added = 'private'; break;
    case 12: unset($open->extra); break;
    case 13: unset($open->known); break;
    case 14: $open->unset = 7; break;
    case 15: $r = &$leaf->text; $r = 'private'; break;
    case 16: $r = &$wide->a; $r += 41; unset($r); break;
    case 17: $first->left = $other; break;
    case 18: $first->peer = null; $second->any = new Leaf; break;
    case 19: $second->any = ['held' => $leaf]; break;
    case 20: $all[] = new Leaf; $all[1] = null; $other = null; break;
    case 21: $byName['leaf'] = 'private'; next($byName); break;
    case 22: $map[$leaf] = 'private'; $map[$wide]['v']++; break;
    case 23: unset($map[$leaf]); $map[$fixed] = 'private'; break;
    case 24: $storage[$leaf] = 'private'; $storage[$wide] = 'private'; break;
    case 25: $lists->f = -0.0; $wide->b *= 2; $wide->a--; break;
    case 26: foreach ($plain as $p) { $p->int++; } break;
    case 27: foreach ($plain as $i => $p) { if ($i % 2) { $p->text = "private$i"; } } unset($plain[3], $p); break;
    case 28: foreach ($wide as $k => &$v) { if (is_string($v)) { $v = 'private'; } } unset($v); break;
    case 29: $leaf->text = 'private'; report(); exit(3);
    case 30: $leaf->int = 99; $first->any = 'private'; deep(5); 
    case 31: set_error_handler(function () use ($leaf) { $leaf->text = 'handler'; return true; }); echo $undefined; break;
    case 32: register_shutdown_function(function () use ($leaf, $wide) { $leaf->int = 77; $wide->c = 'private'; echo $leaf->int; }); break;
    case 33: $p = new ReflectionProperty(Wide::class, 'secret'); $p->setValue($wide, 'private'); break;
    case 34: (function () { $this->secret = 'private'; })->call($wide); break;
    case 35: $copy = clone $leaf; $copy->text = 'copy'; $leaf->int += 3; array_walk($lists->items, function (&$v) { $v = 'private'; }); break;
    case 36: $gen = (function () use ($leaf) { $leaf->text = 'generator'; yield $leaf; yield 1; })(); $gen->current(); $GLOBALS['gen'] = $gen; break;
    case 37: $fiber = new Fiber(function () use ($leaf) { $leaf->int = 5; Fiber::suspend($leaf); }); $fiber->start(); break;
    case 38: try { $fixed->name = 'private'; } catch (Error $e) { $second->any = $e->getMessage(); } break;
    case 39: static $kept; $kept = $leaf; $GLOBALS['stay'] = [$leaf, $first]; $leaf->text = "kept"; break;
}
report();
