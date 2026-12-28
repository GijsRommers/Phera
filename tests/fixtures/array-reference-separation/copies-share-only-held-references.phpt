--TEST--
Every way to copy an array shares only the references that something holds
--FILE--
<?php
// Every way to copy the elements of an array. Writing to the copy changes the
// original only through a reference that something else still holds, or that the
// function itself keeps. Per kind of array: . for an element that stays, # for one that changes.
class P { public $a = 1; public $b; }
function byval(...$x) { return $x; }
function args() { return func_get_args(); }
function gen($a) { yield from $a; }
function change(&$r, $depth = 0) {
    if ($r instanceof stdClass || $r instanceof P) { foreach (array_keys(get_object_vars($r)) as $k) { $r->$k = 'w'; } return; }
    if (!is_array($r)) { if (!is_object($r)) { $r = 'w'; } return; }
    foreach (array_keys($r) as $k) { if (is_array($r[$k]) && $depth < 3) { change($r[$k], $depth + 1); } else { $r[$k] = 'w'; } }
}
$yes = fn(...$x) => true; $zero = fn($x, $y) => 0; $one = fn($x, $y) => 1; $by = fn($x, $y) => strcmp($x, $y);
$q = ['q' => 1, 77 => 2];
$ways = [
  // The language.
  'copy' => fn($a) => $a, 'array cast' => fn($a) => (array) $a, 'object cast' => fn($a) => (object) $a, 'spread' => fn($a) => [...$a], 'spread twice' => fn($a) => [0, ...$a, ...$a],
  'plus' => fn($a) => $a + $q, 'plus after' => fn($a) => $q + $a, 'plus empty' => fn($a) => $a + [], 'arguments' => fn($a) => byval(...$a), 'func_get_args' => fn($a) => args(...$a), 'later arguments' => fn($a) => byval(1, ...$a),
  'static' => function ($a) { static $s; $s = $a; return $s; }, 'use' => fn($a) => (function () use ($a) { return $a; })(), 'coalesce' => function ($a) { $q = null; $q ??= $a; return $q; },
  'nested' => function ($a) { $n = ['x' => ['y' => $a]]; $m = $n; change($m['x']['y']); return $n['x']['y'] == $a ? 1 : 2; }, 'list' => function ($a) { [$x, $y] = array_values($a); return [$x, $y]; },
  'foreach' => function ($a) { $r = []; foreach ($a as $k => $v) { $r[$k] = $v; } return $r; }, 'by reference' => function ($a) { $r = $a; foreach ($r as &$v) { $v = 1; } unset($v); return $r; },
  'clone' => fn($a) => clone (object) $a, 'property' => function ($a) { $p = new P; $p->b = $a; $c = clone $p; change($c->b); return $p->b == $a ? $p : 0; },
  'cast back' => fn($a) => (array) (object) $a, 'object vars' => fn($a) => get_object_vars((object) $a), 'mangled vars' => fn($a) => get_mangled_object_vars((object) $a),
  // Functions that select entries.
  'values' => fn($a) => array_values($a), 'filter' => fn($a) => array_filter($a), 'filter call' => fn($a) => array_filter($a, $yes), 'filter key' => fn($a) => array_filter($a, $yes, ARRAY_FILTER_USE_KEY), 'filter both' => fn($a) => array_filter($a, $yes, ARRAY_FILTER_USE_BOTH), 'filter plain' => fn($a) => array_filter($a, fn($x) => true), 'filter compared' => fn($a) => array_filter($a, fn($x) => $x != 99), 'filter plain key' => fn($a) => array_filter($a, fn($k) => $k !== 99, ARRAY_FILTER_USE_KEY), 'filter plain both' => fn($a) => array_filter($a, fn($x, $k) => $k !== 99, ARRAY_FILTER_USE_BOTH), 'filter is_array' => fn($a) => array_filter($a, 'is_array'),
  'slice' => fn($a) => array_slice($a, 0), 'slice part' => fn($a) => array_slice($a, 1, 2), 'slice keys' => fn($a) => array_slice($a, 0, null, true), 'slice part keys' => fn($a) => array_slice($a, 1, 2, true),
  'reverse' => fn($a) => array_reverse($a), 'reverse keys' => fn($a) => array_reverse($a, true), 'chunk' => fn($a) => array_chunk($a, 2), 'chunk keys' => fn($a) => array_chunk($a, 2, true), 'chunk one' => fn($a) => array_chunk($a, 9),
  'unique' => fn($a) => @array_unique($a), 'unique regular' => fn($a) => array_unique($a, SORT_REGULAR), 'key case' => fn($a) => array_change_key_case($a, CASE_UPPER), 'key case int' => fn($a) => array_change_key_case(array_values($a)),
  // Functions that combine arrays.
  'merge one' => fn($a) => array_merge($a), 'merge' => fn($a) => array_merge($a, $q), 'merge empty' => fn($a) => array_merge([], $a), 'merge after' => fn($a) => array_merge([1], $a), 'merge self' => fn($a) => array_merge($a, $a),
  'merge recursive one' => fn($a) => array_merge_recursive($a), 'merge recursive' => fn($a) => array_merge_recursive($a, ['b' => 1, 2]), 'merge recursive after' => fn($a) => array_merge_recursive(['b' => 1, 2], $a), 'merge recursive self' => fn($a) => array_merge_recursive($a, $a),
  'merge recursive deep' => fn($a) => array_merge_recursive(['x' => [1]], ['x' => $a]), 'merge recursive deep first' => fn($a) => array_merge_recursive(['x' => $a], ['x' => [1]]),
  'replace one' => fn($a) => array_replace($a), 'replace' => fn($a) => array_replace($a, $q), 'replace after' => fn($a) => array_replace($q, $a), 'replace recursive one' => fn($a) => array_replace_recursive($a), 'replace recursive' => fn($a) => array_replace_recursive($a, ['b' => [5], 1 => [5]]), 'replace recursive after' => fn($a) => array_replace_recursive(['b' => [5], 1 => [5]], $a),
  'replace recursive deep' => fn($a) => array_replace_recursive(['x' => [9 => 1]], ['x' => $a]), 'replace recursive deep first' => fn($a) => array_replace_recursive(['x' => $a], ['x' => [9 => 1]]),
  'splice removed' => function ($a) { $b = $a; return array_splice($b, 0, 2); }, 'splice rest' => function ($a) { $b = $a; array_splice($b, 1, 1); return $b; }, 'splice in' => function ($a) { $b = [1, 2]; array_splice($b, 1, 0, $a); return $b; }, 'splice into map' => function ($a) { $b = ['q' => 1, 2]; array_splice($b, 1, 0, $a); return $b; },
  'pad' => fn($a) => array_pad($a, 6, 0), 'pad front' => fn($a) => array_pad($a, -6, 0), 'pad none' => fn($a) => array_pad($a, 1, 0), 'pad with' => fn($a) => array_pad([], 2, $a),
  'combine' => fn($a) => array_combine(range(1, count($a)), $a), 'combine names' => fn($a) => array_combine(array_slice(['m', 'n', 'o', 'p'], 0, count($a)), $a), 'fill' => fn($a) => array_fill(0, 2, $a), 'fill keys' => fn($a) => array_fill_keys(['x', 'y'], $a),
  'column' => fn($a) => array_column([$a, $a], array_key_first($a)), 'column rows' => fn($a) => array_column([$a], null), 'column by' => fn($a) => array_column([$a], array_key_last($a), array_key_first($a)), 'column of' => fn($a) => array_column($a, 0),
  // Sets.
  'diff key' => fn($a) => array_diff_key($a, $q), 'diff ukey' => fn($a) => array_diff_ukey($a, $q, $by), 'intersect key' => fn($a) => array_intersect_key($a, $a), 'intersect ukey' => fn($a) => array_intersect_ukey($a, $a, $by),
  'diff' => fn($a) => @array_diff($a, ['q']), 'diff empty' => fn($a) => array_diff($a, []), 'diff more' => fn($a) => @array_diff($a, ['q'], ['r', 's']), 'udiff' => fn($a) => array_udiff($a, ['q'], $one), 'diff assoc' => fn($a) => @array_diff_assoc($a, $q), 'udiff assoc' => fn($a) => array_udiff_assoc($a, $q, $one), 'diff uassoc' => fn($a) => @array_diff_uassoc($a, $q, $by), 'udiff uassoc' => fn($a) => array_udiff_uassoc($a, $q, $one, $by),
  'intersect' => fn($a) => @array_intersect($a, $a), 'uintersect' => fn($a) => array_uintersect($a, $a, $zero), 'intersect assoc' => fn($a) => @array_intersect_assoc($a, $a), 'uintersect assoc' => fn($a) => array_uintersect_assoc($a, $a, $zero), 'intersect uassoc' => fn($a) => @array_intersect_uassoc($a, $a, $by), 'uintersect uassoc' => fn($a) => array_uintersect_uassoc($a, $a, $zero, $by),
  'grep' => fn($a) => @preg_grep('/./', $a), 'grep inverted' => fn($a) => @preg_grep('/x/', $a, PREG_GREP_INVERT),
  // Order and ends.
  'sort' => function ($a) { $b = $a; sort($b); return $b; }, 'asort' => function ($a) { $b = $a; asort($b); return $b; }, 'ksort' => function ($a) { $b = $a; ksort($b); return $b; }, 'usort' => function ($a) use ($zero) { $b = $a; usort($b, $zero); return $b; }, 'uasort' => function ($a) use ($zero) { $b = $a; uasort($b, $zero); return $b; }, 'uksort' => function ($a) use ($zero) { $b = $a; uksort($b, $zero); return $b; }, 'natsort' => function ($a) { $b = $a; @natsort($b); return $b; }, 'shuffle' => function ($a) { $b = $a; shuffle($b); return $b; },
  'usort plain' => function ($a) { $b = $a; usort($b, fn($x, $y) => 1 <=> 1); return $b; }, 'usort compared' => function ($a) { $b = $a; usort($b, fn($x, $y) => $x <=> $y); return $b; }, 'shuffleArray' => fn($a) => (new Random\Randomizer)->shuffleArray($a), 'multisort' => function ($a) { $b = $a; array_multisort($b); return $b; }, 'push' => function ($a) { $b = $a; array_push($b, 1); return $b; }, 'pop' => function ($a) { $b = $a; array_pop($b); return $b; }, 'shift' => function ($a) { $b = $a; array_shift($b); return $b; }, 'unshift' => function ($a) { $b = $a; array_unshift($b, 1); return $b; },
  'popped' => function ($a) { $b = $a; return [array_pop($b), array_shift($b)]; }, 'ends' => fn($a) => [current($a), end($a), next($a), reset($a), array_first($a), array_last($a), array_find($a, $yes), min($a), max($a)],
  // Calls and objects.
  'map' => fn($a) => array_map(fn($x) => $x, $a), 'map null' => fn($a) => array_map(null, $a), 'map null two' => fn($a) => array_map(null, $a, array_reverse($a)), 'map two' => fn($a) => array_map(fn($x, $y) => [$x, $y], $a, $a), 'walk' => function ($a) { $b = $a; array_walk($b, function (&$x) { $x = 'q'; }); return $b; }, 'walk recursive' => function ($a) { $b = $a; array_walk_recursive($b, function (&$x) { $x = 'q'; }); return $b; }, 'reduce' => fn($a) => array_reduce($a, fn($c, $x) => [...$c, $x], []),
  'call array' => fn($a) => call_user_func_array('byval', $a), 'call' => fn($a) => call_user_func('byval', $a), 'compact' => fn($a) => compact('a'), 'extract' => function ($a) { extract($a, EXTR_PREFIX_ALL, 'e'); unset($a, $yes, $zero, $one, $by, $q); return get_defined_vars(); }, 'extract references' => function ($a) { $b = $a; extract($b, EXTR_PREFIX_ALL | EXTR_REFS, 'e'); return $b; },
  'array object' => fn($a) => (new ArrayObject($a))->getArrayCopy(), 'array object write' => function ($a) { $o = new ArrayObject($a); foreach (array_keys($a) as $k) { $o[$k] = 'w'; } return $o->getArrayCopy(); }, 'fixed array' => fn($a) => SplFixedArray::fromArray(array_values($a))->toArray(), 'serialize' => fn($a) => unserialize(serialize($a)),
];
$arrays = ['map' => ['a' => 1, 'b' => [2, 3], 'c' => 4], 'list' => [1, [2, 3], 4], 'holes' => [3 => 1, 1 => [2, 3], 8 => 4], 'mixed' => [1, 'b' => [2, 3], 4]];
function check($copy, $start, $maker, &$kept) {
    $a = $start; [$k0, $k1, $k2] = array_keys($a); $h = new P;
    switch ($maker) {
        case 'ended': $x = &$a[$k0]; $y = &$a[$k1]; unset($x, $y); break;
        case 'loop': foreach ($a as &$v) { } unset($v); break;
        case 'copied': foreach ($a as &$v) { $kept = $a; } unset($v); break;
        case 'inner': $x = &$a[$k1][0]; unset($x); break;
        case 'held': $h->a = &$a[$k0]; $h->b = &$a[$k1]; break;
    }
    $before = $a; foreach ($before as $k => $v) { $values[$k] = json_encode($v); } unset($before);
    try { $r = $copy($a); } catch (Error $e) { return get_class($e); }
    change($r); $s = '';
    foreach ($values as $k => $v) { $s .= $v === json_encode($a[$k]) ? '.' : '#'; }
    return $kept === null || $kept == $start ? $s : "$s!";
}
for ($round = 0; $round < 20; $round++) foreach ($ways as $way => $f) {
    $f = Closure::bind($f, null, null); $line = '';
    foreach ($arrays as $start) { foreach (['ended', 'loop', 'copied', 'inner', 'held'] as $maker) { $kept = null; $line .= ' ' . check($f, $start, $maker, $kept); } $line .= ' '; }
    if (($last[$way] ?? null) !== $line) { echo $way, ':', $line, "\n"; $last[$way] = $line; }
}
// The report this began with.
$a = [1, 2]; foreach ($a as &$v) { $b = $a; } unset($v); $c = $a; $c[0] = 5; $c[1] = 6;
echo json_encode([$a, $b, $c]), "\n";
--EXPECT--
copy: ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##. 
array cast: ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##. 
object cast: ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##. 
spread: ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##. 
spread twice: ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##. 
plus: ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##. 
plus after: ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##. 
plus empty: ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##. 
arguments: ... ... ... ... ...  ... ... ... ... ...  ... ... ... ... ...  Error Error Error Error Error 
func_get_args: Error Error Error Error Error  ... ... ... ... ...  ... ... ... ... ...  Error Error Error Error Error 
later arguments: ... ... ... ... ...  ... ... ... ... ...  ... ... ... ... ...  Error Error Error Error Error 
static: ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##. 
use: ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##. 
coalesce: ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##. 
nested: ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##. 
list: ... ... ... ... ...  ... ... ... ... ...  ... ... ... ... ...  ... ... ... ... ... 
foreach: ... ... ... ... ...  ... ... ... ... ...  ... ... ... ... ...  ... ... ... ... ... 
by reference: ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##. 
clone: ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##. 
property: ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##. 
cast back: ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##. 
object vars: ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##. 
mangled vars: ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##. 
values: ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##. 
filter: ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##. 
filter call: ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##. 
filter key: ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##. 
filter both: ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##. 
filter plain: ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##. 
filter compared: ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##. 
filter plain key: ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##. 
filter plain both: ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##. 
filter is_array: ... ... ... ... .#.  ... ... ... ... .#.  ... ... ... ... .#.  ... ... ... ... .#. 
slice: ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##. 
slice part: ... ... ... ... .#.  ... ... ... ... .#.  ... ... ... ... .#.  ... ... ... ... .#. 
slice keys: ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##. 
slice part keys: ... ... ... ... .#.  ... ... ... ... .#.  ... ... ... ... .#.  ... ... ... ... .#. 
reverse: ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##. 
reverse keys: ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##. 
chunk: ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##. 
chunk keys: ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##. 
chunk one: ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##. 
unique: ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##. 
unique regular: ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##. 
key case: ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##. 
key case int: ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##. 
merge one: ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##. 
merge: ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##. 
merge empty: ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##. 
merge after: ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##. 
merge self: ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##. 
merge recursive one: ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##. 
merge recursive: ... ... ... ... #..  ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... #.. 
merge recursive after: ... ... ... ... #..  ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... #.. 
merge recursive self: ... ... ... ... ...  ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... #.. 
merge recursive deep: ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##. 
merge recursive deep first: ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##. 
replace one: ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##. 
replace: ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##. 
replace after: ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##. 
replace recursive one: ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##. 
replace recursive: ... ... ... ... #..  ... ... ... ... #..  ... ... ... ... #..  ... ... ... ... #.. 
replace recursive after: ... ... ... ... #..  ... ... ... ... #..  ... ... ... ... #..  ... ... ... ... #.. 
replace recursive deep: ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##. 
replace recursive deep first: ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##. 
splice removed: ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##. 
splice rest: ... ... ... ... #..  ... ... ... ... #..  ... ... ... ... #..  ... ... ... ... #.. 
splice in: ##. ### ###! ... ##.  ##. ### ###! ... ##.  ##. ### ###! ... ##.  ##. ### ###! ... ##. 
splice into map: ##. ### ###! ... ##.  ##. ### ###! ... ##.  ##. ### ###! ... ##.  ##. ### ###! ... ##. 
pad: ##. ### ###! ... ##.  ##. ### ###! ... ##.  ##. ### ###! ... ##.  ##. ### ###! ... ##. 
pad front: ##. ### ###! ... ##.  ##. ### ###! ... ##.  ##. ### ###! ... ##.  ##. ### ###! ... ##. 
pad none: ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##. 
pad with: ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##. 
combine: ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##. 
combine names: ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##. 
fill: ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##. 
fill keys: ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##. 
column: ... ... ... ... ...  ... ... ... ... ...  ... ... ... ... ...  ... ... ... ... ... 
column rows: ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##. 
column by: ... ... ... ... ...  ... ... ... ... ...  ... ... ... ... ...  ... ... ... ... ... 
column of: ... ... ... ... ...  ... ... ... ... ...  ... ... ... ... ...  ... ... ... ... ... 
diff key: ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##. 
diff ukey: ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##. 
intersect key: ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##. 
intersect ukey: ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##. 
diff: ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##. 
diff empty: ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##. 
diff more: ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##. 
udiff: ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##. 
diff assoc: ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##. 
udiff assoc: ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##. 
diff uassoc: ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##. 
udiff uassoc: ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##. 
intersect: ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##. 
uintersect: ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##. 
intersect assoc: ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##. 
uintersect assoc: ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##. 
intersect uassoc: ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##. 
uintersect uassoc: ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##. 
grep: ##. ### ###! ... ##.  ##. ### ###! ... ##.  ##. ### ###! ... ##.  ##. ### ###! ... ##. 
grep inverted: ##. ### ###! ... ##.  ##. ### ###! ... ##.  ##. ### ###! ... ##.  ##. ### ###! ... ##. 
sort: ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##. 
asort: ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##. 
ksort: ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##. 
usort: ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##. 
uasort: ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##. 
uksort: ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##. 
natsort: ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##. 
shuffle: ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##. 
usort plain: ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##. 
usort compared: ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##. 
shuffleArray: ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##. 
multisort: ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##. 
push: ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##. 
pop: ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##. 
shift: ... ... ... ... .#.  ... ... ... ... .#.  ... ... ... ... .#.  ... ... ... ... .#. 
unshift: ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##. 
popped: ... ... ... ... ...  ... ... ... ... ...  ... ... ... ... ...  ... ... ... ... ... 
ends: ... ... ... ... ...  ... ... ... ... ...  ... ... ... ... ...  ... ... ... ... ... 
map: ... ... ... ... ...  ... ... ... ... ...  ... ... ... ... ...  ... ... ... ... ... 
map null: ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##. 
map null two: ##. ### ###! ... ##.  ##. ### ###! ... ##.  ##. ### ###! ... ##.  ##. ### ###! ... ##. 
map two: ... ... ... ... ...  ... ... ... ... ...  ... ... ... ... ...  ... ... ... ... ... 
walk: ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##. 
walk recursive: ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##. 
reduce: ... ... ... ... ...  ... ... ... ... ...  ... ... ... ... ...  ... ... ... ... ... 
call array: ... ... ... ... ...  ... ... ... ... ...  ... ... ... ... ...  Error Error Error Error Error 
call: ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##. 
compact: ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##. 
extract: ... ... ... ... ...  ... ... ... ... ...  ... ... ... ... ...  ... ... ... ... ... 
extract references: ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##. 
array object: ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##.  ... ... ... ... ##. 
array object write: ... ... ... ... ...  ... ... ... ... ...  ... ... ... ... ...  ... ... ... ... ... 
fixed array: ... ... ... ... ...  ... ... ... ... ...  ... ... ... ... ...  ... ... ... ... ... 
serialize: ... ... ... ... ...  ... ... ... ... ...  ... ... ... ... ...  ... ... ... ... ... 
[[1,2],[1,2],[5,6]]
