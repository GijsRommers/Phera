<?php
// The innermost of many nested calls needs the outer loop: a built-in
// function that waits, or a class to load. Every body below it hands over
// its frame, and goes on in the interpreter as what it was: a getter with
// its guard, a clone that returns the copy, a constructor.

class Chain {
    public $guarded = [];
    function __construct(public ?Chain $next, public int $level) {}
    function __get($name) {
        if ($this->next === null) {
            usleep(1);
            return 5;
        }
        $value = $this->next->$name + 1;
        if ($this->level % 20 === 0) {
            // The getter runs, so this reads the property itself.
            $this->guarded[] = @$this->$name;
        }
        return $value;
    }
}

class Copied {
    public $copies = 0;
    public $at = 0;
    public ?Copied $inner = null;
    function __clone() {
        $this->copies++;
        if ($this->inner) {
            $this->inner = clone $this->inner;
        } else {
            usleep(1);
            $this->at = 7;
        }
    }
}

class Built {
    public $inner;
    public $levels = 0;
    function __construct(int $level) {
        if ($level === 0) {
            usleep(1);
            return;
        }
        $this->inner = new Built($level - 1);
        $this->levels = $this->inner->levels + 1;
    }
}

class Failing {
    function __construct(public $level) {}
    function __get($name) {
        if ($this->level === 0) {
            throw new Late('late');
        }
        try {
            return (new Failing($this->level - 1))->$name;
        } finally {
            if ($this->level % 30 === 0) {
                echo $this->level, ' ';
            }
        }
    }
}

function nested(int $depth) {
    $chain = null;
    for ($i = 0; $i < $depth; $i++) {
        $chain = new Chain($chain, $i);
    }
    echo $chain->name, ' ', $chain->name, ' ', $chain->other, ' ';
    $guarded = 0;
    for ($link = $chain; $link; $link = $link->next) {
        foreach ($link->guarded as $value) {
            $guarded += $value === null ? 1 : 1000;
        }
    }
    echo $guarded, "\n";

    $original = new Copied;
    for ($i = 1; $i < $depth; $i++) {
        $outer = new Copied;
        $outer->inner = $original;
        $original = $outer;
    }
    $copy = clone $original;
    $right = 0;
    while ($copy) {
        $right += (int) ($copy !== $original && $copy->copies === 1 && $original->copies === 0);
        $at = $copy->at;
        $copy = $copy->inner;
        $original = $original->inner;
    }
    echo $right, ' ', $at, "\n";

    echo (new Built($depth))->levels, "\n";
}

for ($i = 0; $i < 3; $i++) {
    nested(3);
    nested(60);
}

spl_autoload_register(function ($name) {
    echo "load $name ";
    eval("class $name extends Exception {}");
});
for ($i = 0; $i < 2; $i++) {
    try {
        (new Failing(60))->name;
    } catch (Exception $error) {
        echo get_class($error), ' ', count($error->getTrace()), "\n";
    }
}
