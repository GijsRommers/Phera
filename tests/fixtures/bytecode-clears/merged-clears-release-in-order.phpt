--TEST--
Temporaries released together at a statement's end or a condition's exits: each destructor runs before the next is released, in the loop and in a frame wider than its window
--FILE--
<?php
// Temporaries released together at the end of a statement or a condition:
// each destructor runs before the next temporary is released, and sees
// which of the others are still alive.
class D
{
    /** @var array<string, WeakReference> */
    public static array $all = [];
    public function __construct(public string $name) { self::$all[$name] = WeakReference::create($this); }
    public function __destruct()
    {
        $alive = [];
        foreach (self::$all as $name => $weak) {
            if ($name !== $this->name && $weak->get() !== null) {
                $alive[] = $name;
            }
        }
        echo "~{$this->name} sees [", implode(',', $alive), "]\n";
    }
    public function ok(): bool { return true; }
    public function no(): bool { return false; }
    public function self(): static { return $this; }
    public function name(): string { return $this->name; }
    public function list(): array { return [new D($this->name . '.item')]; }
}
function make(string $name): D { return new D($name); }
function both(D $a, D $b): string { return $a->name . '+' . $b->name; }
function pick(bool $which, D $a, D $b): D { return $which ? $a : $b; }

function run(int $round): void
{
    echo "round $round\n";
    echo make('a')->self()->name() . make('b')->self()->name(), "\n";
    if (make('c')->ok() && make('d')->ok() && make('e')->no()) {
        echo "never\n";
    }
    while (make('f')->no() || make('g')->no()) {
        echo "never\n";
    }
    $x = both(make('h')->self(), make('i')->self()) . pick(true, make('j'), make('k'))->name();
    echo $x, "\n";
    $items = make('l')->list()[0]->name() . make('m')->list()[0]->name();
    echo $items, "\n";
    echo strlen(make('n')->self()->name()) + strlen(make('o')->self()->name() . make('p')->name()), "\n";
    $kept = make('q');
    echo pick(false, make('r'), $kept)->name(), "\n";
    try {
        echo make('s')->self()->name() . throw new Exception('t');
    } catch (Exception $e) {
        echo "caught ", $e->getMessage(), "\n";
    }
    echo "end $round\n";
}

for ($round = 0; $round < 2; $round++) {
    run($round);
}
echo "done\n";
// A frame with more registers than the loop's window runs every
// instruction through the general handlers.
$locals = implode('', array_map(fn ($i) => "\$v$i = $i;", range(0, 299)));
eval('function wide(): void { ' . $locals . '
    echo make("w1")->self()->name() . make("w2")->self()->name(), "\n";
    if (make("w3")->ok() && make("w4")->ok() && make("w5")->no()) {
        echo "never\n";
    }
    echo $v0 + $v299, "\n";
}');
wide();
echo "wide done\n";
--EXPECT--
round 0
~a sees []
~b sees []
ab
~c sees []
~d sees []
~e sees []
~f sees []
~g sees []
~h sees [i]
~i sees []
~k sees [j]
~j sees []
h+ij
~l sees [l.item]
~l.item sees []
~m sees [m.item]
~m.item sees []
l.itemm.item
~n sees []
~o sees []
~p sees []
3
~r sees [q]
q
~s sees [q]
caught t
end 0
~q sees []
round 1
~a sees []
~b sees []
ab
~c sees []
~d sees []
~e sees []
~f sees []
~g sees []
~h sees [i]
~i sees []
~k sees [j]
~j sees []
h+ij
~l sees [l.item]
~l.item sees []
~m sees [m.item]
~m.item sees []
l.itemm.item
~n sees []
~o sees []
~p sees []
3
~r sees [q]
q
~s sees [q]
caught t
end 1
~q sees []
done
~w1 sees []
~w2 sees []
w1w2
~w3 sees []
~w4 sees []
~w5 sees []
299
wide done
