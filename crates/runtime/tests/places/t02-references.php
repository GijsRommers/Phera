<?php
// References to places: made, shared, let go, and seen in dumps.
class Holder
{
    public $list = [1, 2];
    public array $typed = [1, 2];
    public int $number = 1;
    public ?string $text = null;
    public static $shared = [1];
    public static int $count = 0;
    public $map = ['a' => [1], 'n' => null];

    public function &expose() { return $this->list; }
    private function add(&$x, $value) { $x[] = $value; }
    private function addTyped(array &$x, $value) { $x[] = $value; }
    private function replace(&$x, $value) { $x = $value; }
    private function keep(&$x) { return [&$x]; }

    public function run(): void
    {
        for ($i = 0; $i < 3; $i++) {
            $this->add($this->list, $i);
            $this->add($this->typed, $i);
            $this->addTyped($this->typed, "t$i");
            $this->add($this->map['a'], $i);
            $this->add($this->map['made'], $i);
            $this->add($this->map['deep']['er'], $i);
            $this->add(self::$shared, $i);
            var_dump($this->list, $this->typed, $this->map, self::$shared);
            $kept = $this->keep($this->typed);
            $kept[0][] = 'through';
            var_dump($this);
            foreach (['no array', 5, null, new ArrayObject] as $wrong) {
                try {
                    $kept[0] = $wrong;
                } catch (TypeError $e) {
                    echo $e->getMessage(), "\n";
                }
                try {
                    $this->replace($this->typed, $wrong);
                } catch (TypeError $e) {
                    echo $e->getMessage(), "\n";
                }
            }
            unset($kept);
            var_dump($this->typed);
            $this->typed = [$i];
            $this->typed[] = 'plain';
        }
        for ($i = 0; $i < 3; $i++) {
            $this->replace($this->number, '7');
            $this->replace($this->text, 12);
            $this->replace(self::$count, 3.0);
            var_dump($this->number, $this->text, self::$count);
            try {
                $this->replace($this->number, 'seven');
            } catch (TypeError $e) {
                echo $e->getMessage(), "\n";
            }
            try {
                $this->replace(self::$count, []);
            } catch (TypeError $e) {
                echo $e->getMessage(), "\n";
            }
            $n = &self::$count;
            $n++;
            try {
                $n = 'x';
            } catch (TypeError $e) {
                echo $e->getMessage(), "\n";
            }
            unset($n);
            self::$count = $i;
            self::$count = self::$count + 1;
            echo self::$count, "\n";
        }
        $this->replace($this->list, 'gone');
        $this->replace($this->map['a'], 'text');
        try {
            $this->map['a'][] = 1;
        } catch (Error $e) {
            echo $e->getMessage(), "\n";
        }
        var_dump($this->list, $this->map);
    }
}
$h = new Holder;
$h->run();
$h->list = [1, 2, 3];
$list = &$h->expose();
for ($i = 0; $i < 3; $i++) {
    $h->list[] = $i;
    $list[] = "alias$i";
    array_pop($h->list);
    $element = &$h->map['deep']['er'][0];
    $element = "e$i";
    $copy = $h->map;
    $h->map['deep']['er'][0] = "f$i";
    unset($h->map['deep']['er'][1]);
    var_dump($element, $copy['deep'], $h->map['deep']);
    unset($element);
    $h->map['deep']['er'][] = 'x';
    var_dump($copy['deep']['er'][0]);
}
var_dump($h, $list);
unset($list);
$twin = clone $h;
$h->list[] = 'only here';
var_dump(count($twin->list), count($h->list));
// The same cell in two properties.
$a = new Holder;
$b = new Holder;
$a->typed = &$b->typed;
for ($i = 0; $i < 3; $i++) {
    $a->typed[] = $i;
    array_shift($b->typed);
    unset($b->typed[0]);
    $b->typed['k'][] = $i;
}
var_dump($a->typed === $b->typed, $a->typed);
// References on every level.
$rows = ['x' => ['y' => [1]]];
$x = &$rows['x'];
$y = &$x['y'];
$o = new Holder;
$o->map = &$rows;
for ($i = 0; $i < 3; $i++) {
    $o->map['x']['y'][] = $i;
    array_shift($o->map['x']['y']);
    $o->map['x']['z'][$i] = $i;
    unset($o->map['x']['z'][$i - 1]);
}
var_dump($rows, $x === $rows['x'], $y);
foreach ([1, 2] as $pass) {
    foreach ($o->list as &$value) {
        $value = "$pass$value";
        break;
    }
    unset($value);
    foreach ($o->typed as $key => &$value) {
        $value = $value . $pass;
        if ($key == 0) {
            unset($o->typed[1]);
        }
    }
    unset($value);
    foreach (Holder::$shared as &$value) {
        $value = [$value];
    }
    unset($value);
    var_dump($o->list, $o->typed, Holder::$shared);
}
