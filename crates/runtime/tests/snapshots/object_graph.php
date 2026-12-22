<?php
class Link {
    public int $n = 1;
    public ?Link $next = null;
    public function counter(): Closure {
        return function () { static $count = 0; return [$this, ++$count]; };
    }
}
enum Mode { case Idle; case Busy; }
$head = new Link;
$head->next = new Link;
$nodes = [$head, $head->next, new Link, new Link, new Link];
$alias =& $nodes[2]->n;
$map = new WeakMap;
$map[$head] = ['n' => 4];
$weak = WeakReference::create($nodes[3]);
$bound = $head->counter();
$mode = Mode::Idle;
$native = new ArrayObject(['n' => 0]);
if (function_exists('Phera\\snapshot')) Phera\snapshot();
if (($_GET['mutate'] ?? getenv('MUTATE')) === '1') {
    $nodes[1]->n++;
    $alias += 2;
    $map[$head]['n']++;
    unset($nodes[3]);
    $bound();
    $mode = Mode::Busy;
    $native['n']++;
}
[$self, $calls] = $bound();
echo json_encode([$nodes[0] === $head, $head->next === $nodes[1], spl_object_id($head),
    $head->next->n, $nodes[2]->n, $alias, $map[$head]['n'], $weak->get() === null,
    $self === $head, $calls, $mode === Mode::Idle, $native['n']]);
