<?php
declare(strict_types=1);

namespace Training\View;

use Countable;
use IteratorAggregate;
use Traversable;

/** Where a template is in its list. */
final class Loop implements IteratorAggregate
{
    public int $index = -1;
    public readonly int $count;
    public bool $first = true;
    public bool $last = false;

    public function __construct(private readonly iterable $list, public readonly ?self $outer)
    {
        $this->count = is_array($list) || $list instanceof Countable ? count($list) : iterator_count($list);
    }

    public function getIterator(): Traversable
    {
        foreach ($this->list as $key => $value) {
            $this->index++;
            $this->first = $this->index === 0;
            $this->last = $this->index === $this->count - 1;
            yield $key => $value;
        }
    }

    public function __get(string $name): mixed
    {
        return match ($name) {
            'number' => $this->index + 1,
            'even' => $this->index % 2 === 1,
            'depth' => 1 + ($this->outer?->depth ?? 0),
        };
    }
}
