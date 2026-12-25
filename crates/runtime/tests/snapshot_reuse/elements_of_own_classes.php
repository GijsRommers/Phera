<?php
// Writes of elements and properties, by code of the snapshot, for classes that each request makes anew.
class Kept
{
    public $n = 1; public $list = [1, 2]; public $map = ['a' => ['b' => 1]]; public $text = 'x';
    public static $seen = ['k' => 0]; public static $count = 0;
}
class Writer
{
    public $rows = ['r' => []];
    function change($o, $name)
    {
        $o->n++; $o->n += 2; $o->text .= 'y'; $o->list[] = $o->n; $o->list[0]++; $o->map['a']['c'] = $o->text; $o->map[$name][] = 1;
        unset($o->map['a']['b']); $o->$name = $o->$name ?? 'new'; $this->rows['r'][$name] = $o->n;
        return $o->n . $o->text . json_encode([$o->list, $o->map, $o->$name, $this->rows]);
    }
    function loose($o) { $o->more = ($o->more ?? 0) + 1; $o->extra['k'] ??= 5; $o->extra['k'] += 1; return $o->more . $o->extra['k'] . count((array) $o); }
}
$writer = new Writer;
$kept = new Kept;
$loose = new stdClass;
Phera\snapshot();
$n = (int) $_GET['n'];
// A class of the request takes the number that another one had in the last request.
if ($n === 1) {
    #[AllowDynamicProperties] class Own { public $list = [9]; public $n = 5; public $map = []; public $text = 'one'; public static $first = 'f'; public static $seen = ['own' => 1]; }
} elseif ($n === 2) {
    #[AllowDynamicProperties] class Own { private $hidden = 1; public static $seen = ['two' => 2]; public $text = 'two'; public $map = ['a' => ['b' => 2]]; public $n = 7; public $list = []; }
} else {
    #[AllowDynamicProperties] class Own extends Kept { public static $seen = 'text'; public $own = [3]; }
}
for ($i = 0; $i < 3; $i++) {
    if ($n !== 0) {
        echo $writer->change(new Own, 'dyn' . $n), "\n", $writer->loose(new Own), ' ';
    }
    if ($n !== 3 || $i === 1) {
        echo $writer->loose($loose), ' ', $n > 1 ? $writer->change($kept, 'map') : json_encode($kept), "\n";
    }
    if (is_array(Own::$seen)) { Own::$seen['more'][] = $i; Own::$seen['n'] ??= 0; Own::$seen['n']++; } else { Own::$seen .= $i; }
    Kept::$seen['k'] += $n; Kept::$count++; Kept::$count += $n;
    echo json_encode([Own::$seen, Kept::$seen, Kept::$count]), "\n";
}
