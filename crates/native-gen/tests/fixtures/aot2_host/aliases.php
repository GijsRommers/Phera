<?php

// Classes with an old name that only tools read: the name means the new
// class, in compiled code as well.

namespace Lib;

class Node
{
    public function __construct(public int $value) {}

    public function twice(): int
    {
        return $this->value * 2;
    }
}
\class_alias(Node::class, 'Lib\Leaf');

if (false) {
    /** @deprecated */
    class Leaf extends Node
    {
        public int $extra = 1;

        public function twice(): int
        {
            return 0;
        }
    }
}
if (\false) {
    class Old extends Node {}
}

function of_old_name(Leaf $leaf, ?Old $none = null): string
{
    $made = new Leaf($leaf->twice());
    $kinds = [
        $leaf instanceof Leaf,
        $made instanceof Node,
        $made instanceof Old,
        $made::class,
        Leaf::class,
        $none === null,
    ];

    return json_encode($kinds) . $made->twice() . (isset($made->extra) ? 'extra' : '');
}

function refused(): string
{
    try {
        return of_old_name(new Node(1), new Node(2));
    } catch (\TypeError $e) {
        return substr($e->getMessage(), 0, 80);
    }
}

function missing(): string
{
    try {
        return (new Old(1))->twice();
    } catch (\Error $e) {
        return $e->getMessage();
    }
}

for ($i = 0; $i < 20; $i++) {
    $last = of_old_name($i % 2 ? new Node($i) : new Leaf($i));
}
echo $last, "\n", refused(), "\n", missing(), "\n";
