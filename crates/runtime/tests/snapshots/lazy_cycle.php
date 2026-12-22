<?php
class Node {
    public int $n;
    public ?Node $next = null;
}
class Watch {
    public function __construct(public string $name) {}
    public function __destruct() { echo "drop $this->name "; }
}
$reflection = new ReflectionClass(Node::class);
$ghost = $reflection->newLazyGhost(function (Node $node) {
    echo 'init ';
    $node->n = 5;
});
$a = new Node;
$a->next = $a;
$first = new Watch('first');
$second = new Watch('second');
if (function_exists('Phera\\snapshot')) Phera\snapshot();
echo $a->next === $a ? 'cycle ' : 'broken ';
if (($_GET['mutate'] ?? getenv('MUTATE')) === '1') {
    $a->next = null;
    echo ++$ghost->n, ' ';
    unset($first);
}
echo $reflection->isUninitializedLazyObject($ghost) ? 'lazy ' : 'ready ';
echo 'end ';
