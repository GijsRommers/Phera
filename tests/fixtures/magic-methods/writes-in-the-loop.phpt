--TEST--
__set and __unset are called once per write, and not from themselves
--FILE--
<?php
// __set, __unset and the guards that stop them from calling themselves.
class Store
{
    private array $data = [];
    private int $private = 1;
    protected $protected = 2;
    public ?int $typed = null;
    public $removed = 'declared';
    public function __get(string $name) { echo "get $name "; return $this->data[$name] ?? null; }
    public function __set(string $name, mixed $value): void { echo "set $name "; $this->data[$name] = $value; }
    public function __isset(string $name): bool { echo "isset $name "; return isset($this->data[$name]); }
    public function __unset(string $name): void { echo "unset $name "; unset($this->data[$name]); }
}
#[AllowDynamicProperties]
class Itself
{
    public function __set($name, $value) { echo "set $name "; $this->$name = $value; }
    public function __unset($name) { echo "unset $name "; unset($this->$name); }
}
class Throws { public function __set($name, $value) { throw new DomainException("no $name"); } }
class Narrow { public function __set(string $name, int $value): void { echo "$name=", json_encode($value), ' '; } }

function run(): void
{
    for ($round = 0; $round < 2; $round++) {
        $s = new Store();
        $result = $s->a = 'value';
        echo $result, ' ', $s->a, "\n";
        $s->private = 5;
        $s->protected = 6;
        echo $s->private, $s->protected, "\n";
        unset($s->removed);
        $s->removed = 'again';
        echo $s->removed, "\n";
        unset($s->typed);
        $s->typed = 3;
        echo json_encode($s->typed), "\n";
        $s->n = 1;
        $s->n += 2;
        $s->n++;
        echo $s->n, "\n";
        $s->once ??= 'first';
        $s->once ??= 'second';
        echo $s->once, "\n";
        unset($s->a, $s->private, $s->missing);
        var_dump(isset($s->a), empty($s->n));

        $i = new Itself();
        $i->x = 1;
        $i->x = 2;
        echo $i->x, "\n";
        unset($i->x, $i->y);
        $i->x = 3;
        echo json_encode($i), "\n";

        try {
            $t = new Throws();
            $t->q = 1;
        } catch (DomainException $error) {
            echo $error->getMessage(), "\n";
        }
        $w = new Narrow();
        $w->a = '5';
        $w->b = 2.0;
        try {
            $w->c = 'text';
        } catch (TypeError $error) {
            echo preg_replace('/, called in .*/', '', $error->getMessage()), "\n";
        }
        $name = 'dynamic';
        $s->$name = 1;
        $s->{'with space'} = 2;
        echo $s->$name, "\n";
    }
}
run();
--EXPECT--
set a value get a value
set private set protected get private 5get protected 6
set removed get removed again
set typed get typed 3
set n get n set n get n set n get n 4
isset once set once isset once get once get once first
unset a unset private unset missing isset a isset n get n bool(false)
bool(false)
set x 2
unset y set x {"x":3}
no q
a=5 b=2 Narrow::__set(): Argument #2 ($value) must be of type int, string given
set dynamic set with space get dynamic 1
set a value get a value
set private set protected get private 5get protected 6
set removed get removed again
set typed get typed 3
set n get n set n get n set n get n 4
isset once set once isset once get once get once first
unset a unset private unset missing isset a isset n get n bool(false)
bool(false)
set x 2
unset y set x {"x":3}
no q
a=5 b=2 Narrow::__set(): Argument #2 ($value) must be of type int, string given
set dynamic set with space get dynamic 1
