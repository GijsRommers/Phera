--TEST--
Callbacks named with self, parent and static are reported once and keep the called class
--FILE--
<?php
// A relative name in a callback is reported when the built-in checks its
// argument, and not again for each call. ['A', 'parent::who'] keeps the class
// the caller was called with, and ['B', 'A::who'] does not.
set_error_handler(function ($level, $message) { echo "[$message]\n"; return true; });
class P { static function who(...$a) { echo static::class, "/P(", count($a), ")\n"; return true; } }
class A extends P {
  static function who(...$a) { echo static::class, "/A(", count($a), ")\n"; return true; }
  static function s($a, $b) { return $a <=> $b; }
  static function f($x = 0) { return true; }
  static function o($b) { return strtoupper($b); }
  static function h($n, $m) { echo "handler ", static::class, ": $m\n"; return true; }
  static function all() {
    foreach ([['A', 'self::who'], ['A','parent::who'], ['P', 'who'], ['P', 'self::who'], ['B', 'parent::who'], ['B', 'A::who'], ['B','P::who']] as $c) { echo json_encode($c), ': '; try { call_user_func($c, 1); } catch (Error $e) { echo $e->getMessage(), "\n"; } }
    echo "== builtins\n";
    $r = [2, 1]; echo "usort\n"; usort($r, 'self::s'); echo "uasort\n"; uasort($r, 'static::s'); echo "uksort\n"; uksort($r, ['self', 's']);
    echo "walk\n"; array_walk($r, 'self::f'); echo "walkr\n"; array_walk_recursive($r, 'self::f');
    echo "filter\n"; array_filter($r, 'self::f'); echo "reduce\n"; array_reduce($r, 'self::s'); echo "map\n"; array_map('self::f', $r); echo "map2\n"; array_map('self::s', $r, $r);
    echo "udiff\n"; array_udiff($r, $r, 'self::s'); echo "udiff_uassoc\n"; array_udiff_uassoc($r, $r, 'self::s', 'static::s'); echo "uintersect\n"; array_uintersect($r, $r, 'self::s'); echo "diff_ukey\n"; array_diff_ukey($r, $r, 'self::s');
    echo "find\n"; array_find($r, 'self::f'); echo "any\n"; array_any($r, 'self::f'); echo "all\n"; array_all($r, 'self::f');
    echo "iterator_apply\n"; iterator_apply(new ArrayIterator([1, 2]), 'self::f');
    echo "preg\n"; preg_replace_callback('/a/', 'self::f', 'aa'); echo "preg_array\n"; preg_replace_callback_array(['/a/' => 'self::f', '/b/' => 'static::f'], 'aabb');
    echo "cufa\n"; call_user_func_array('self::f', [1]); echo "fsc\n"; forward_static_call('self::f'); forward_static_call_array(['self', 'f'], []);
    echo "ob\n"; ob_start('self::o'); echo "text\n"; ob_end_flush();
    echo "error\n"; set_error_handler('self::h'); echo $missing; echo "restore\n"; restore_error_handler();
    echo "autoload\n"; spl_autoload_register('self::f'); class_exists('Nope'); var_dump(spl_autoload_functions()); spl_autoload_unregister('self::f');
    echo "shutdown\n"; register_shutdown_function('self::who', 1);
    echo "iterator\n"; foreach (new CallbackFilterIterator(new ArrayIterator([1]), 'self::f') as $x) echo $x, "\n";
    echo "sprintf\n"; echo implode(',', array_map(['static', 'f'], [1])), "\n";
    echo "refl\n"; (new ReflectionFunction('call_user_func'))->invoke('self::f');
    echo "is_callable\n"; var_dump(is_callable('self::nope'), is_callable(['self', 'f']));
    echo "assert\n"; $f = 'self::f'; try { $f(); } catch (Error $e) { echo $e->getMessage(), "\n"; }
    echo "register\n"; header_register_callback('self::f'); 
    echo "done\n";
  }
}
class B extends A {}
B::all();
class C extends A {
    static function thrown() {
        set_error_handler(function ($level, $message) { throw new Exception($message); });
        foreach ([
            fn() => usort($GLOBALS['list'], 'self::s'),
            fn() => array_map('self::f', [1]),
            fn() => array_filter([1], 'static::f'),
            fn() => is_callable('self::f'),
            fn() => (function (callable $c) { return 1; })('parent::f'),
            fn() => preg_replace_callback('/a/', ['A', 'parent::who'], 'a'),
        ] as $run) {
            try { var_dump($run()); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
        }
    }
}
$list = [2, 1];
C::thrown();
?>
--EXPECTF--
["A","self::who"]: [Callables of the form ["A", "self::who"] are deprecated]
B/A(1)
["A","parent::who"]: [Callables of the form ["A", "parent::who"] are deprecated]
B/P(1)
["P","who"]: P/P(1)
["P","self::who"]: [Callables of the form ["P", "self::who"] are deprecated]
B/P(1)
["B","parent::who"]: [Callables of the form ["B", "parent::who"] are deprecated]
B/A(1)
["B","A::who"]: [Callables of the form ["B", "A::who"] are deprecated]
A/A(1)
["B","P::who"]: [Callables of the form ["B", "P::who"] are deprecated]
P/P(1)
== builtins
usort
[Use of "self" in callables is deprecated]
uasort
[Use of "static" in callables is deprecated]
uksort
[Use of "self" in callables is deprecated]
walk
[Use of "self" in callables is deprecated]
walkr
[Use of "self" in callables is deprecated]
filter
[Use of "self" in callables is deprecated]
reduce
[Use of "self" in callables is deprecated]
map
[Use of "self" in callables is deprecated]
map2
[Use of "self" in callables is deprecated]
udiff
[Use of "self" in callables is deprecated]
udiff_uassoc
[Use of "self" in callables is deprecated]
[Use of "static" in callables is deprecated]
uintersect
[Use of "self" in callables is deprecated]
diff_ukey
[Use of "self" in callables is deprecated]
find
[Use of "self" in callables is deprecated]
any
[Use of "self" in callables is deprecated]
all
[Use of "self" in callables is deprecated]
iterator_apply
[Use of "self" in callables is deprecated]
preg
[Use of "self" in callables is deprecated]
preg_array
[Use of "self" in callables is deprecated]
[Use of "static" in callables is deprecated]
cufa
[Use of "self" in callables is deprecated]
fsc
[Use of "self" in callables is deprecated]
[Use of "self" in callables is deprecated]
ob
[Use of "self" in callables is deprecated]
TEXT
error
[Use of "self" in callables is deprecated]

Deprecated: Use of "self" in callables is deprecated in %s on line 25
handler B: Undefined variable $missing
restore
autoload
[Use of "self" in callables is deprecated]
array(1) {
  [0]=>
  array(2) {
    [0]=>
    string(1) "A"
    [1]=>
    string(1) "f"
  }
}
[Use of "self" in callables is deprecated]
shutdown
[Use of "self" in callables is deprecated]
iterator
[Use of "self" in callables is deprecated]
1
sprintf
[Use of "static" in callables is deprecated]
1
refl
[Use of "self" in callables is deprecated]
is_callable
[Use of "self" in callables is deprecated]
[Use of "self" in callables is deprecated]
bool(false)
bool(true)
assert
Class "self" not found
register
[Use of "self" in callables is deprecated]
done
Exception: Use of "self" in callables is deprecated
Exception: Use of "self" in callables is deprecated
Exception: Use of "static" in callables is deprecated
Exception: Use of "self" in callables is deprecated
Exception: Use of "parent" in callables is deprecated
Exception: Callables of the form ["A", "parent::who"] are deprecated
B/A(1)
