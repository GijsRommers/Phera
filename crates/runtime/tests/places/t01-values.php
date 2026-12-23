<?php
// Places changed where they are: what they hold afterwards, and who shares it.
class Box
{
    public $list = [1, 2, 3];
    protected array $typed = [1, 2, 3];
    private ?array $maybe = [1];
    public $map = ['a' => [1], 'b' => ['x' => ['y' => 1]]];
    public static $all = [1, 2, 3];
    protected static array $typedAll = ['k' => [1]];
    public ?Box $inner = null;

    public function run(): void
    {
        for ($i = 0; $i < 3; $i++) {
            $this->list[] = "l$i";
            echo array_pop($this->list), ' ', count($this->list), "\n";
            $this->typed[] = $i;
            $last = $this->typed[] = $i * 2;
            echo $last, array_pop($this->typed), array_shift($this->typed), json_encode($this->typed), "\n";
            $this->maybe[] = $i;
            array_unshift($this->maybe, "m$i");
            echo json_encode($this->maybe), end($this->maybe), key($this->maybe), reset($this->maybe), "\n";
            self::$all[] = $i;
            echo array_pop(self::$all), json_encode(static::$all), "\n";
            self::$typedAll['k'][] = $i;
            echo array_shift(self::$typedAll['k']), json_encode(self::$typedAll), "\n";
            $this->map['a'][] = $i;
            array_push($this->map['a'], 'p', 'q');
            echo array_pop($this->map['a']), json_encode($this->map), "\n";
            $this->map['b']['x'][] = $i;
            $this->map['b']['x']['n']['m'] = $i;
            echo array_pop($this->map['b']['x']), json_encode($this->map['b']), "\n";
            sort($this->map['a'], SORT_STRING);
            unset($this->map['a'][0], $this->map['b']['x'][$i], $this->map['none']['x'], $this->map['b']['none']['x']);
            echo json_encode($this->map), "\n";
            unset($this->typed[$i], self::$all[0], self::$typedAll['k'][99], self::$typedAll['q']['r']);
            echo json_encode([$this->typed, self::$all, self::$typedAll]), "\n";
            $this->inner ??= new Box;
            $this->inner->list[] = $i;
            array_pop($this->inner->list);
            $this->inner->map['a'][] = $i;
            array_shift($this->inner->map['a']);
            unset($this->inner->map['b']['x']['y']);
            echo json_encode($this->inner->map), "\n";
        }
        var_dump($this);
    }

    public function copies(): void
    {
        array_push($this->list, 'end');
        for ($i = 0; $i < 3; $i++) {
            $copy = $this->list;
            $this->list[] = "after$i";
            $kept = $copy;
            $copy[] = 'copy';
            array_pop($this->list);
            echo json_encode([$copy, $kept, $this->list]), "\n";
            $map = $this->map;
            array_push($this->map['a'], $i);
            $again = $this->map;
            $this->map['a'][] = 'x';
            unset($this->map['a'][0]);
            echo json_encode([$map['a'], $again['a'], $this->map['a']]), "\n";
            $all = self::$all;
            array_push(self::$all, $i);
            self::$all[] = 'z';
            echo json_encode([$all, self::$all]), "\n";
        }
        $other = clone $this;
        $other->list[] = 'clone';
        array_pop($other->map['a']);
        $this->list[] = 'original';
        var_dump($this->list, $other->list, $this->map['a'], $other->map['a']);
        echo serialize($other), "\n", var_export($other->map, true), "\n";
    }
}
(new Box)->run();
$box = new Box;
$box->copies();
for ($i = 0; $i < 3; $i++) {
    $box->list[] = $i;
    array_pop($box->list);
    $rows = [['v' => [1]], ['v' => [2]]];
    array_push($rows[1]['v'], $i);
    $rows[1]['v'][] = 9;
    $before = $rows;
    $rows[1]['v'][0] = 'new';
    array_pop($rows[0]['v']);
    unset($rows[1]['v'][1]);
    echo json_encode([$rows, $before, $box->list]), "\n";
}
// The keys a write uses.
class Keys { public $a = []; }
$k = new Keys;
foreach (['1', 1, '01', 'x', '-5', 2 ** 40, ''] as $key) {
    $k->a[$key][] = $key;
    end($k->a[$key]);
    $k->a[$key][] = 'more';
}
var_dump($k->a);
unset($k->a['1'][0], $k->a['01']);
var_dump(count($k->a), $k->a[1]);
