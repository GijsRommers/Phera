--TEST--
A handler that throws leaves the target of the operation as it was
--FILE--
<?php
// The error handler runs before an operation stores its result: when it
// throws, nothing is stored.
class Item
{
    public string $text = 'aa'; public $any = 'aa'; public array $list = ['k' => 'aa', 'n' => '5x'];
    public static string $shared = 'aa'; public static $loose = '5x';
}
class Released { function __destruct() { echo 'released '; } }
set_error_handler(function ($level, $message) { throw new ErrorException($message); });
function attempt(string $name, callable $run) {
    try { $result = json_encode($run()); } catch (ErrorException $error) { $result = $error->getMessage(); }
    echo str_pad($name, 14), $result, "\n";
}
$steps = [
    'after' => function (&$value) { return $value++; },
    'before' => function (&$value) { return ++$value; },
    'add' => function (&$value) { return $value += '1x'; },
    'append' => function (&$value) { return $value .= []; },
];
foreach ($steps as $name => $step) {
    $item = new Item; Item::$shared = 'aa'; Item::$loose = '5x'; $local = 'a9'; $values = ['k' => 'zz'];
    foreach ([&$item->text, &$item->any, &$item->list['k'], &$item->list['n'], &Item::$shared, &Item::$loose, &$local, &$values['k']] as &$place) {
        try { $step($place); } catch (Throwable $error) { echo get_class($error), ' '; }
    }
    unset($place);
    echo $name, ' ', json_encode([$item, Item::$shared, Item::$loose, $local, $values]), "\n";
}
$item = new Item;
attempt('property', function () use ($item) { $item->any++; }); attempt('element', function () use ($item) { $item->list['n'] += 1; });
attempt('static', function () { Item::$loose -= 1; }); attempt('static ++', function () { Item::$shared++; });
echo json_encode($item), Item::$loose, Item::$shared, "\n";

function kept(string $name, callable $run) { $kept = 'old'; try { $run($kept); } catch (ErrorException) { } echo $name, ' ', json_encode($kept), "\n"; }
kept('sum', function (&$out) { $l = 'old'; $s = '5x'; try { $l = $s + 1; } finally { $out = $l; } });
kept('literal', function (&$out) { $l = 'old'; $s = '5x'; try { $l = $s * 2; } finally { $out = $l; } });
kept('join', function (&$out) { $l = 'old'; $s = []; try { $l = $s . 'x'; } finally { $out = $l; } });
kept('cast', function (&$out) { $l = 'old'; $s = []; try { $l = (string) $s; } finally { $out = $l; } });
kept('minus', function (&$out) { $l = 'old'; $s = '5x'; try { $l = -$s; } finally { $out = $l; } });
kept('key', function (&$out) { $l = 'old'; $s = []; try { $l = $s['none']; } finally { $out = $l; } });
kept('property', function (&$out) { $l = 'old'; $s = new stdClass; try { $l = $s->none; } finally { $out = $l; } });
kept('native', function (&$out) { $l = 'old'; $s = null; try { $l = trim($s); } finally { $out = $l; } });
kept('strlen', function (&$out) { $l = 'old'; $s = null; try { $l = strlen($s); } finally { $out = $l; } });
kept('increment', function (&$out) { $l = 'old'; $s = 'a1'; try { $l = $s++; } finally { $out = [$l, $s]; } });
kept('element', function (&$out) { $l = 'old'; $s = ['k' => '5x']; try { $l = $s['k'] += 1; } finally { $out = [$l, $s]; } });
kept('compare', function (&$out) { $l = 'old'; $s = new stdClass; try { $l = $s > 1; } finally { $out = $l; } });
kept('branch', function (&$out) { $s = new stdClass; $out = 0; while ($s > $out) { $out++; } });
// An undefined variable is read as null first, and the operation goes on.
kept('undefined', function (&$out) { $l = false; try { $l += $nowhere; } finally { $out = $l; } });
attempt('generator', function () { $g = (function () { $z = 'z9'; try { yield $z++; } finally { echo $z, ' '; } })(); return $g->current(); });

// What the handler stores itself is overwritten, as the result comes after it.
set_error_handler(function () use ($item) { global $number; $number = 100; $item->any = 'handler'; echo 'handled '; return true; });
$number = '5x'; $number += 1; echo $number, "\n"; $item->any = '7x'; $item->any += 1; echo $item->any, "\n";
function replace() { $old = new Released; $old = '5x' + 1; echo $old, "\n"; $old = new Released; $text = '5x'; $old = $text + 1; echo $old, "\n"; } replace();

// A missing key: when its handler changes the array, nothing is stored.
$rows = null; set_error_handler(function ($level, $message) use (&$rows) { echo "[$message] "; $rows = ['new' => 1]; return true; });
echo json_encode($rows['k'] .= 'x'), json_encode($rows), "\n"; $rows = ['a' => 1]; echo json_encode(++$rows['b']['c']), json_encode($rows), "\n";
class Text { function __toString() { return 'text'; } }
set_error_handler(function ($level, $message) { echo "[$message] "; return true; });
$rows = null; echo json_encode($rows['k'] .= new Text), json_encode($rows), "\n"; $rows = null; echo json_encode($rows['k']['l']++), json_encode($rows), "\n";
set_error_handler(function ($level, $message) { throw new ErrorException($message); });
$rows = null; attempt('missing', function () use (&$rows) { return $rows['k'] .= 'x'; }); echo json_encode($rows), "\n";
$rows = ['a' => 1]; attempt('missing', function () use (&$rows) { return $rows['k']++; }); echo json_encode($rows), "\n";
?>
--EXPECT--
ErrorException ErrorException ErrorException ErrorException ErrorException ErrorException ErrorException ErrorException after [{"text":"aa","any":"aa","list":{"k":"aa","n":"5x"}},"aa","5x","a9",{"k":"zz"}]
ErrorException ErrorException ErrorException ErrorException ErrorException ErrorException ErrorException ErrorException before [{"text":"aa","any":"aa","list":{"k":"aa","n":"5x"}},"aa","5x","a9",{"k":"zz"}]
TypeError TypeError TypeError ErrorException TypeError ErrorException TypeError TypeError add [{"text":"aa","any":"aa","list":{"k":"aa","n":"5x"}},"aa","5x","a9",{"k":"zz"}]
ErrorException ErrorException ErrorException ErrorException ErrorException ErrorException ErrorException ErrorException append [{"text":"aa","any":"aa","list":{"k":"aa","n":"5x"}},"aa","5x","a9",{"k":"zz"}]
property      Increment on non-numeric string is deprecated, use str_increment() instead
element       A non-numeric value encountered
static        A non-numeric value encountered
static ++     Increment on non-numeric string is deprecated, use str_increment() instead
{"text":"aa","any":"aa","list":{"k":"aa","n":"5x"}}5xaa
sum "old"
literal "old"
join "old"
cast "old"
minus "old"
key "old"
property "old"
native "old"
strlen "old"
increment ["old","a1"]
element ["old",{"k":"5x"}]
compare "old"
branch 0
undefined 0
z9 generator     Increment on non-numeric string is deprecated, use str_increment() instead
handled 6
handled 8
handled released 6
handled released 6
[Undefined array key "k"] null{"new":1}
[Undefined array key "b"] [Undefined array key "c"] 1{"new":1}
[Undefined array key "k"] "text"{"k":"text"}
[Undefined array key "k"] [Undefined array key "l"] null{"k":{"l":1}}
missing       Undefined array key "k"
[]
missing       Undefined array key "k"
{"a":1}
