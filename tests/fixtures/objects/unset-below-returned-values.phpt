--TEST--
unset() checks the levels below offsetGet() and __get()
--FILE--
<?php
// Every level of `unset($a['x']['k'])` is checked, also below a value that
// `offsetGet()` or `__get()` returned.
set_error_handler(function ($level, $message) { echo "    [$message]\n"; return true; });
class Direct { public $v = false; private $d = false; function &__get($name) { echo "    get $name\n"; return $this->d; } }
class Getter { function __construct(private $d) {} function __get($name) { echo "    get $name\n"; return $this->d; } }
class Rows implements ArrayAccess {
    function __construct(protected $d) {}
    function offsetGet($offset): mixed { echo "    get $offset\n"; return $this->d; }
    function offsetSet($offset, $value): void {}
    function offsetExists($offset): bool { return true; }
    function offsetUnset($offset): void { echo "    unset $offset\n"; }
}
class ReferenceRows extends Rows { function &offsetGet($offset): mixed { echo "    get $offset\n"; return $this->d; } }

function attempt($name, $unset) {
    echo "  $name\n";
    try { $unset(); } catch (Error $e) { echo '    ', get_class($e), ': ', $e->getMessage(), "\n"; }
}
echo "variables, elements and properties\n";
$a = false; $r = false; $alias = &$r; $e = ['q' => false, 'r' => &$r]; $o = new Direct;
attempt('$a[k]', function () use ($a) { unset($a['k']); });
attempt('$a[k][l]', function () use ($a) { unset($a['k']['l']); });
attempt('$reference[k]', function () use (&$r) { unset($r['k']); });
attempt('$reference[k][l]', function () use (&$r) { unset($r['k']['l']); });
attempt('$e[q][k]', function () use ($e) { unset($e['q']['k']); });
attempt('$e[q][k][l]', function () use ($e) { unset($e['q']['k']['l']); });
attempt('$e[reference][k][l]', function () use ($e) { unset($e['r']['k']['l']); });
attempt('$o->v[k]', function () use ($o) { unset($o->v['k']); });
attempt('$o->v[k][l]', function () use ($o) { unset($o->v['k']['l']); });
attempt('$o->magic[k]', function () use ($o) { unset($o->magic['k']); });
attempt('$o->magic[k][l]', function () use ($o) { unset($o->magic['k']['l']); });

$values = ['null' => null, 'false' => false, 'true' => true, 'int' => 3, 'string' => 'abc', 'empty' => [],
    'false below' => ['k' => false], 'list' => ['k' => ['l' => 1]], 'object' => new stdClass];
foreach ($values as $name => $value) {
    echo "$name from __get()\n";
    $g = new Getter($value);
    attempt('->x[k]', function () use ($g) { unset($g->x['k']); });
    attempt('->x[k][l]', function () use ($g) { unset($g->x['k']['l']); });
    attempt('->x->k', function () use ($g) { unset($g->x->k); });
    foreach (['Rows', 'ReferenceRows'] as $class) {
        echo "$name from $class\n";
        $rows = new $class($value);
        attempt('[x][k]', function () use ($rows) { unset($rows['x']['k']); });
        attempt('[x][k][l]', function () use ($rows) { unset($rows['x']['k']['l']); });
        attempt('[x][k]->p', function () use ($rows) { unset($rows['x']['k']->p); });
        attempt('[x]->k', function () use ($rows) { unset($rows['x']->k); });
        $holder = new stdClass; $holder->rows = $rows; $list = ['rows' => $rows];
        attempt('->rows[x][k]', function () use ($holder) { unset($holder->rows['x']['k']); });
        attempt('[rows][x][k]', function () use ($list) { unset($list['rows']['x']['k']); });
    }
}
?>
--EXPECT--
variables, elements and properties
  $a[k]
    [Automatic conversion of false to array is deprecated]
  $a[k][l]
    [Automatic conversion of false to array is deprecated]
  $reference[k]
    [Automatic conversion of false to array is deprecated]
  $reference[k][l]
  $e[q][k]
    [Automatic conversion of false to array is deprecated]
  $e[q][k][l]
    [Automatic conversion of false to array is deprecated]
  $e[reference][k][l]
  $o->v[k]
    [Automatic conversion of false to array is deprecated]
  $o->v[k][l]
    [Automatic conversion of false to array is deprecated]
  $o->magic[k]
    get magic
    [Automatic conversion of false to array is deprecated]
  $o->magic[k][l]
    get magic
null from __get()
  ->x[k]
    get x
    [Indirect modification of overloaded property Getter::$x has no effect]
  ->x[k][l]
    get x
    [Indirect modification of overloaded property Getter::$x has no effect]
  ->x->k
    get x
    [Indirect modification of overloaded property Getter::$x has no effect]
null from Rows
  [x][k]
    get x
    [Indirect modification of overloaded element of Rows has no effect]
  [x][k][l]
    get x
    [Indirect modification of overloaded element of Rows has no effect]
  [x][k]->p
    get x
    [Indirect modification of overloaded element of Rows has no effect]
  [x]->k
    get x
    [Indirect modification of overloaded element of Rows has no effect]
  ->rows[x][k]
    get x
    [Indirect modification of overloaded element of Rows has no effect]
  [rows][x][k]
    get x
    [Indirect modification of overloaded element of Rows has no effect]
null from ReferenceRows
  [x][k]
    get x
  [x][k][l]
    get x
  [x][k]->p
    get x
  [x]->k
    get x
  ->rows[x][k]
    get x
  [rows][x][k]
    get x
false from __get()
  ->x[k]
    get x
    [Indirect modification of overloaded property Getter::$x has no effect]
    [Automatic conversion of false to array is deprecated]
  ->x[k][l]
    get x
    [Indirect modification of overloaded property Getter::$x has no effect]
    [Automatic conversion of false to array is deprecated]
  ->x->k
    get x
    [Indirect modification of overloaded property Getter::$x has no effect]
false from Rows
  [x][k]
    get x
    [Indirect modification of overloaded element of Rows has no effect]
    [Automatic conversion of false to array is deprecated]
  [x][k][l]
    get x
    [Indirect modification of overloaded element of Rows has no effect]
    [Automatic conversion of false to array is deprecated]
  [x][k]->p
    get x
    [Indirect modification of overloaded element of Rows has no effect]
    [Automatic conversion of false to array is deprecated]
  [x]->k
    get x
    [Indirect modification of overloaded element of Rows has no effect]
  ->rows[x][k]
    get x
    [Indirect modification of overloaded element of Rows has no effect]
    [Automatic conversion of false to array is deprecated]
  [rows][x][k]
    get x
    [Indirect modification of overloaded element of Rows has no effect]
    [Automatic conversion of false to array is deprecated]
false from ReferenceRows
  [x][k]
    get x
    [Automatic conversion of false to array is deprecated]
  [x][k][l]
    get x
  [x][k]->p
    get x
  [x]->k
    get x
  ->rows[x][k]
    get x
    [Automatic conversion of false to array is deprecated]
  [rows][x][k]
    get x
    [Automatic conversion of false to array is deprecated]
true from __get()
  ->x[k]
    get x
    [Indirect modification of overloaded property Getter::$x has no effect]
    Error: Cannot unset offset in a non-array variable
  ->x[k][l]
    get x
    [Indirect modification of overloaded property Getter::$x has no effect]
    Error: Cannot unset offset in a non-array variable
  ->x->k
    get x
    [Indirect modification of overloaded property Getter::$x has no effect]
true from Rows
  [x][k]
    get x
    [Indirect modification of overloaded element of Rows has no effect]
    Error: Cannot unset offset in a non-array variable
  [x][k][l]
    get x
    [Indirect modification of overloaded element of Rows has no effect]
    Error: Cannot unset offset in a non-array variable
  [x][k]->p
    get x
    [Indirect modification of overloaded element of Rows has no effect]
    Error: Cannot unset offset in a non-array variable
  [x]->k
    get x
    [Indirect modification of overloaded element of Rows has no effect]
  ->rows[x][k]
    get x
    [Indirect modification of overloaded element of Rows has no effect]
    Error: Cannot unset offset in a non-array variable
  [rows][x][k]
    get x
    [Indirect modification of overloaded element of Rows has no effect]
    Error: Cannot unset offset in a non-array variable
true from ReferenceRows
  [x][k]
    get x
    Error: Cannot unset offset in a non-array variable
  [x][k][l]
    get x
    Error: Cannot unset offset in a non-array variable
  [x][k]->p
    get x
    Error: Cannot unset offset in a non-array variable
  [x]->k
    get x
  ->rows[x][k]
    get x
    Error: Cannot unset offset in a non-array variable
  [rows][x][k]
    get x
    Error: Cannot unset offset in a non-array variable
int from __get()
  ->x[k]
    get x
    [Indirect modification of overloaded property Getter::$x has no effect]
    Error: Cannot unset offset in a non-array variable
  ->x[k][l]
    get x
    [Indirect modification of overloaded property Getter::$x has no effect]
    Error: Cannot unset offset in a non-array variable
  ->x->k
    get x
    [Indirect modification of overloaded property Getter::$x has no effect]
int from Rows
  [x][k]
    get x
    [Indirect modification of overloaded element of Rows has no effect]
    Error: Cannot unset offset in a non-array variable
  [x][k][l]
    get x
    [Indirect modification of overloaded element of Rows has no effect]
    Error: Cannot unset offset in a non-array variable
  [x][k]->p
    get x
    [Indirect modification of overloaded element of Rows has no effect]
    Error: Cannot unset offset in a non-array variable
  [x]->k
    get x
    [Indirect modification of overloaded element of Rows has no effect]
  ->rows[x][k]
    get x
    [Indirect modification of overloaded element of Rows has no effect]
    Error: Cannot unset offset in a non-array variable
  [rows][x][k]
    get x
    [Indirect modification of overloaded element of Rows has no effect]
    Error: Cannot unset offset in a non-array variable
int from ReferenceRows
  [x][k]
    get x
    Error: Cannot unset offset in a non-array variable
  [x][k][l]
    get x
    Error: Cannot unset offset in a non-array variable
  [x][k]->p
    get x
    Error: Cannot unset offset in a non-array variable
  [x]->k
    get x
  ->rows[x][k]
    get x
    Error: Cannot unset offset in a non-array variable
  [rows][x][k]
    get x
    Error: Cannot unset offset in a non-array variable
string from __get()
  ->x[k]
    get x
    [Indirect modification of overloaded property Getter::$x has no effect]
    Error: Cannot unset string offsets
  ->x[k][l]
    get x
    [Indirect modification of overloaded property Getter::$x has no effect]
    Error: Cannot unset string offsets
  ->x->k
    get x
    [Indirect modification of overloaded property Getter::$x has no effect]
string from Rows
  [x][k]
    get x
    [Indirect modification of overloaded element of Rows has no effect]
    Error: Cannot unset string offsets
  [x][k][l]
    get x
    [Indirect modification of overloaded element of Rows has no effect]
    Error: Cannot unset string offsets
  [x][k]->p
    get x
    [Indirect modification of overloaded element of Rows has no effect]
    Error: Cannot unset string offsets
  [x]->k
    get x
    [Indirect modification of overloaded element of Rows has no effect]
  ->rows[x][k]
    get x
    [Indirect modification of overloaded element of Rows has no effect]
    Error: Cannot unset string offsets
  [rows][x][k]
    get x
    [Indirect modification of overloaded element of Rows has no effect]
    Error: Cannot unset string offsets
string from ReferenceRows
  [x][k]
    get x
    Error: Cannot unset string offsets
  [x][k][l]
    get x
    Error: Cannot unset string offsets
  [x][k]->p
    get x
    Error: Cannot unset string offsets
  [x]->k
    get x
  ->rows[x][k]
    get x
    Error: Cannot unset string offsets
  [rows][x][k]
    get x
    Error: Cannot unset string offsets
empty from __get()
  ->x[k]
    get x
    [Indirect modification of overloaded property Getter::$x has no effect]
  ->x[k][l]
    get x
    [Indirect modification of overloaded property Getter::$x has no effect]
  ->x->k
    get x
    [Indirect modification of overloaded property Getter::$x has no effect]
empty from Rows
  [x][k]
    get x
    [Indirect modification of overloaded element of Rows has no effect]
  [x][k][l]
    get x
    [Indirect modification of overloaded element of Rows has no effect]
  [x][k]->p
    get x
    [Indirect modification of overloaded element of Rows has no effect]
  [x]->k
    get x
    [Indirect modification of overloaded element of Rows has no effect]
  ->rows[x][k]
    get x
    [Indirect modification of overloaded element of Rows has no effect]
  [rows][x][k]
    get x
    [Indirect modification of overloaded element of Rows has no effect]
empty from ReferenceRows
  [x][k]
    get x
  [x][k][l]
    get x
  [x][k]->p
    get x
  [x]->k
    get x
  ->rows[x][k]
    get x
  [rows][x][k]
    get x
false below from __get()
  ->x[k]
    get x
    [Indirect modification of overloaded property Getter::$x has no effect]
  ->x[k][l]
    get x
    [Indirect modification of overloaded property Getter::$x has no effect]
    [Automatic conversion of false to array is deprecated]
  ->x->k
    get x
    [Indirect modification of overloaded property Getter::$x has no effect]
false below from Rows
  [x][k]
    get x
    [Indirect modification of overloaded element of Rows has no effect]
  [x][k][l]
    get x
    [Indirect modification of overloaded element of Rows has no effect]
    [Automatic conversion of false to array is deprecated]
  [x][k]->p
    get x
    [Indirect modification of overloaded element of Rows has no effect]
  [x]->k
    get x
    [Indirect modification of overloaded element of Rows has no effect]
  ->rows[x][k]
    get x
    [Indirect modification of overloaded element of Rows has no effect]
  [rows][x][k]
    get x
    [Indirect modification of overloaded element of Rows has no effect]
false below from ReferenceRows
  [x][k]
    get x
  [x][k][l]
    get x
  [x][k]->p
    get x
  [x]->k
    get x
  ->rows[x][k]
    get x
  [rows][x][k]
    get x
list from __get()
  ->x[k]
    get x
    [Indirect modification of overloaded property Getter::$x has no effect]
  ->x[k][l]
    get x
    [Indirect modification of overloaded property Getter::$x has no effect]
  ->x->k
    get x
    [Indirect modification of overloaded property Getter::$x has no effect]
list from Rows
  [x][k]
    get x
    [Indirect modification of overloaded element of Rows has no effect]
  [x][k][l]
    get x
    [Indirect modification of overloaded element of Rows has no effect]
  [x][k]->p
    get x
    [Indirect modification of overloaded element of Rows has no effect]
  [x]->k
    get x
    [Indirect modification of overloaded element of Rows has no effect]
  ->rows[x][k]
    get x
    [Indirect modification of overloaded element of Rows has no effect]
  [rows][x][k]
    get x
    [Indirect modification of overloaded element of Rows has no effect]
list from ReferenceRows
  [x][k]
    get x
  [x][k][l]
    get x
  [x][k]->p
    get x
  [x]->k
    get x
  ->rows[x][k]
    get x
  [rows][x][k]
    get x
object from __get()
  ->x[k]
    get x
    Error: Cannot use object of type stdClass as array
  ->x[k][l]
    get x
    Error: Cannot use object of type stdClass as array
  ->x->k
    get x
object from Rows
  [x][k]
    get x
    Error: Cannot use object of type stdClass as array
  [x][k][l]
    get x
    Error: Cannot use object of type stdClass as array
  [x][k]->p
    get x
    Error: Cannot use object of type stdClass as array
  [x]->k
    get x
  ->rows[x][k]
    get x
    Error: Cannot use object of type stdClass as array
  [rows][x][k]
    get x
    Error: Cannot use object of type stdClass as array
object from ReferenceRows
  [x][k]
    get x
    Error: Cannot use object of type stdClass as array
  [x][k][l]
    get x
    Error: Cannot use object of type stdClass as array
  [x][k]->p
    get x
    Error: Cannot use object of type stdClass as array
  [x]->k
    get x
  ->rows[x][k]
    get x
    Error: Cannot use object of type stdClass as array
  [rows][x][k]
    get x
    Error: Cannot use object of type stdClass as array
