--TEST--
An offset of a string in a property, a static property, a global or an array
--FILE--
<?php
set_error_handler(function ($level, $message, $file, $line) { echo "[$message, line $line] "; return true; });
class Text {
    public string $text = "ab0\xffz";
    public string $none = '';
    public string $unset;
    public $rows = [['first', 'second'], 'third', 7, null];
    public readonly string $fixed;
    public string $hooked { get { echo '(hook) '; return 'hook'; } }
    public static $shared = 'shared';
    private $hidden = 'hidden';
    function __construct() { $this->fixed = 'fixed'; }
    function __get($name) { echo "(get $name) "; return $this->$name; }
    function read($at) { return $this->text[$at]; }
    function has($at) { return isset($this->text[$at]); }
    function blank($at) { return empty($this->text[$at]); }
    function either($at) { return $this->text[$at] ?? 'none'; }
    function code($at) { return ord($this->text[$at]); }
    function user($at) { return same($this->text[$at]); }
    function byReference($at) { return change($this->text[$at]); }
    function none($at) { return $this->none[$at]; }
    function unset($at) { return $this->unset[$at]; }
    function unsetQuiet($at) { return $this->unset[$at] ?? 'unset'; }
    function row($at) { return $this->rows[0][1][$at]; }
    function rowTwice($at) { return $this->rows[0][1][$at][$at]; }
    function rowQuiet($at) { return $this->rows[0][1][$at][0] ?? 'none'; }
    function cell($at) { return $this->rows[$at][0]; }
    function cellQuiet($at) { return $this->rows[$at][0] ?? 'none'; }
    function fixed($at) { return $this->fixed[$at]; }
    function hooked($at) { return is_int($at) && abs($at) < 4 ? $this->hooked[$at] : 'left out'; }
    function shared($at) { return self::$shared[$at]; }
    function sharedHas($at) { return isset(static::$shared[$at]); }
    function sharedCode($at) { return ord(static::$shared[$at]); }
    function named($at) { $name = 'text'; return $this->$name[$at]; }
    function global($at) { return $GLOBALS['word'][$at] . (isset($_SERVER['WORD'][$at]) ? 'y' : 'n') . $_SERVER['WORD'][$at]; }
    function element($at) { $list = ['w' => ['word']]; return $list['w'][0][$at]; }
    function property($at) { return $this->text[$at]->name ?? 'no property'; }
    function lines($at) {
        return $this->text
            [$at];
    }
    function taken($at) { [$a, $b] = $this->rows[1]; [[$c]] = [$this->text]; extract(['d' => 1]); $e = 'late'; [$f] = $e; return [$a, $b, $c, $f]; }
}
function same($value) { return $value; }
function change(&$value) { $value = 'Z'; return $value; }
$word = 'word';
$_SERVER['WORD'] = 'server';
$text = new Text;
$keys = [0, 3, 2, -1, -5, 5, -6, PHP_INT_MIN, '1', ' 1', '1x', 'x', 1.7, true, null, []];
foreach (get_class_methods($text) as $method) {
    if (str_starts_with($method, '__')) continue;
    echo "== $method\n";
    // The first read of a line finds the property, the later ones know it.
    foreach ($keys as $at) {
        try {
            $got = $text->$method($at);
        } catch (Throwable $error) {
            $got = get_class($error) . ': ' . $error->getMessage() . ', line ' . $error->getLine();
        }
        echo is_scalar($at) ? var_export($at, true) : gettype($at), ' ', str_replace("\u{fffd}", '?', json_encode($got, JSON_INVALID_UTF8_SUBSTITUTE)), "\n";
    }
}
echo "== from outside\n";
foreach ([0, 9] as $at) echo $text->text[$at], isset($text->text[$at]) ? 'y' : 'n', $text->hidden[$at], "\n";
echo "== a reference, and a write between two reads\n";
$reference = &$text->text;
foreach (['new', 'other'] as $value) { $reference = $value; echo $text->read(0), $text->has(3) ? 'y' : 'n', $text->code(1), "\n"; }
echo "== one byte is one value\n";
$first = $text->read(0); $first .= 'x'; var_dump($first, $text->read(0), $text->text);
--EXPECT--
== read
0 "a"
3 "\ufffd"
2 "0"
-1 "z"
-5 "a"
[Uninitialized string offset 5, line 14] 5 ""
[Uninitialized string offset -6, line 14] -6 ""
[Uninitialized string offset -9223372036854775808, line 14] -9223372036854775807-1 ""
'1' "b"
' 1' "b"
[Illegal string offset "1x", line 14] '1x' "b"
'x' "TypeError: Cannot access offset of type string on string, line 14"
[String offset cast occurred, line 14] 1.7 "b"
[String offset cast occurred, line 14] true "b"
[String offset cast occurred, line 14] NULL "a"
array "TypeError: Cannot access offset of type array on string, line 14"
== has
0 true
3 true
2 true
-1 true
-5 true
5 false
-6 false
-9223372036854775807-1 false
'1' true
' 1' true
'1x' false
'x' false
[Implicit conversion from float 1.7 to int loses precision, line 15] 1.7 true
true true
NULL true
array false
== blank
0 false
3 false
2 true
-1 false
-5 false
5 true
-6 true
-9223372036854775807-1 true
'1' false
' 1' false
'1x' true
'x' true
[Implicit conversion from float 1.7 to int loses precision, line 16] 1.7 false
true false
NULL false
array true
== either
0 "a"
3 "\ufffd"
2 "0"
-1 "z"
-5 "a"
5 "none"
-6 "none"
-9223372036854775807-1 "none"
'1' "b"
' 1' "b"
[Illegal string offset "1x", line 17] '1x' "b"
'x' "none"
1.7 "b"
true "b"
NULL "a"
array "TypeError: Cannot access offset of type array on string, line 17"
== code
0 97
3 255
2 48
-1 122
-5 97
[Uninitialized string offset 5, line 18] [ord(): Providing an empty string is deprecated, line 18] 5 0
[Uninitialized string offset -6, line 18] [ord(): Providing an empty string is deprecated, line 18] -6 0
[Uninitialized string offset -9223372036854775808, line 18] [ord(): Providing an empty string is deprecated, line 18] -9223372036854775807-1 0
'1' 98
' 1' 98
[Illegal string offset "1x", line 18] '1x' 98
'x' "TypeError: Cannot access offset of type string on string, line 18"
[String offset cast occurred, line 18] 1.7 98
[String offset cast occurred, line 18] true 98
[String offset cast occurred, line 18] NULL 97
array "TypeError: Cannot access offset of type array on string, line 18"
== user
0 "a"
3 "\ufffd"
2 "0"
-1 "z"
-5 "a"
[Uninitialized string offset 5, line 19] 5 ""
[Uninitialized string offset -6, line 19] -6 ""
[Uninitialized string offset -9223372036854775808, line 19] -9223372036854775807-1 ""
'1' "b"
' 1' "b"
[Illegal string offset "1x", line 19] '1x' "b"
'x' "TypeError: Cannot access offset of type string on string, line 19"
[String offset cast occurred, line 19] 1.7 "b"
[String offset cast occurred, line 19] true "b"
[String offset cast occurred, line 19] NULL "a"
array "TypeError: Cannot access offset of type array on string, line 19"
== byReference
0 "Error: Cannot create references to\/from string offsets, line 20"
3 "Error: Cannot create references to\/from string offsets, line 20"
2 "Error: Cannot create references to\/from string offsets, line 20"
-1 "Error: Cannot create references to\/from string offsets, line 20"
-5 "Error: Cannot create references to\/from string offsets, line 20"
5 "Error: Cannot create references to\/from string offsets, line 20"
-6 "Error: Cannot create references to\/from string offsets, line 20"
-9223372036854775807-1 "Error: Cannot create references to\/from string offsets, line 20"
'1' "Error: Cannot create references to\/from string offsets, line 20"
' 1' "Error: Cannot create references to\/from string offsets, line 20"
[Illegal string offset "1x", line 20] '1x' "Error: Cannot create references to\/from string offsets, line 20"
'x' "TypeError: Cannot access offset of type string on string, line 20"
[String offset cast occurred, line 20] 1.7 "Error: Cannot create references to\/from string offsets, line 20"
[String offset cast occurred, line 20] true "Error: Cannot create references to\/from string offsets, line 20"
[String offset cast occurred, line 20] NULL "Error: Cannot create references to\/from string offsets, line 20"
array "TypeError: Cannot access offset of type array on string, line 20"
== none
[Uninitialized string offset 0, line 21] 0 ""
[Uninitialized string offset 3, line 21] 3 ""
[Uninitialized string offset 2, line 21] 2 ""
[Uninitialized string offset -1, line 21] -1 ""
[Uninitialized string offset -5, line 21] -5 ""
[Uninitialized string offset 5, line 21] 5 ""
[Uninitialized string offset -6, line 21] -6 ""
[Uninitialized string offset -9223372036854775808, line 21] -9223372036854775807-1 ""
[Uninitialized string offset 1, line 21] '1' ""
[Uninitialized string offset 1, line 21] ' 1' ""
[Illegal string offset "1x", line 21] [Uninitialized string offset 1, line 21] '1x' ""
'x' "TypeError: Cannot access offset of type string on string, line 21"
[String offset cast occurred, line 21] [Uninitialized string offset 1, line 21] 1.7 ""
[String offset cast occurred, line 21] [Uninitialized string offset 1, line 21] true ""
[String offset cast occurred, line 21] [Uninitialized string offset 0, line 21] NULL ""
array "TypeError: Cannot access offset of type array on string, line 21"
== unset
0 "Error: Typed property Text::$unset must not be accessed before initialization, line 22"
3 "Error: Typed property Text::$unset must not be accessed before initialization, line 22"
2 "Error: Typed property Text::$unset must not be accessed before initialization, line 22"
-1 "Error: Typed property Text::$unset must not be accessed before initialization, line 22"
-5 "Error: Typed property Text::$unset must not be accessed before initialization, line 22"
5 "Error: Typed property Text::$unset must not be accessed before initialization, line 22"
-6 "Error: Typed property Text::$unset must not be accessed before initialization, line 22"
-9223372036854775807-1 "Error: Typed property Text::$unset must not be accessed before initialization, line 22"
'1' "Error: Typed property Text::$unset must not be accessed before initialization, line 22"
' 1' "Error: Typed property Text::$unset must not be accessed before initialization, line 22"
'1x' "Error: Typed property Text::$unset must not be accessed before initialization, line 22"
'x' "Error: Typed property Text::$unset must not be accessed before initialization, line 22"
1.7 "Error: Typed property Text::$unset must not be accessed before initialization, line 22"
true "Error: Typed property Text::$unset must not be accessed before initialization, line 22"
NULL "Error: Typed property Text::$unset must not be accessed before initialization, line 22"
array "Error: Typed property Text::$unset must not be accessed before initialization, line 22"
== unsetQuiet
0 "unset"
3 "unset"
2 "unset"
-1 "unset"
-5 "unset"
5 "unset"
-6 "unset"
-9223372036854775807-1 "unset"
'1' "unset"
' 1' "unset"
'1x' "unset"
'x' "unset"
1.7 "unset"
true "unset"
NULL "unset"
array "unset"
== row
0 "s"
3 "o"
2 "c"
-1 "d"
-5 "e"
5 "d"
-6 "s"
[Uninitialized string offset -9223372036854775808, line 24] -9223372036854775807-1 ""
'1' "e"
' 1' "e"
[Illegal string offset "1x", line 24] '1x' "e"
'x' "TypeError: Cannot access offset of type string on string, line 24"
[String offset cast occurred, line 24] 1.7 "e"
[String offset cast occurred, line 24] true "e"
[String offset cast occurred, line 24] NULL "s"
array "TypeError: Cannot access offset of type array on string, line 24"
== rowTwice
0 "s"
[Uninitialized string offset 3, line 25] 3 ""
[Uninitialized string offset 2, line 25] 2 ""
-1 "d"
[Uninitialized string offset -5, line 25] -5 ""
[Uninitialized string offset 5, line 25] 5 ""
[Uninitialized string offset -6, line 25] -6 ""
[Uninitialized string offset -9223372036854775808, line 25] [Uninitialized string offset -9223372036854775808, line 25] -9223372036854775807-1 ""
[Uninitialized string offset 1, line 25] '1' ""
[Uninitialized string offset 1, line 25] ' 1' ""
[Illegal string offset "1x", line 25] [Illegal string offset "1x", line 25] [Uninitialized string offset 1, line 25] '1x' ""
'x' "TypeError: Cannot access offset of type string on string, line 25"
[String offset cast occurred, line 25] [String offset cast occurred, line 25] [Uninitialized string offset 1, line 25] 1.7 ""
[String offset cast occurred, line 25] [String offset cast occurred, line 25] [Uninitialized string offset 1, line 25] true ""
[String offset cast occurred, line 25] [String offset cast occurred, line 25] NULL "s"
array "TypeError: Cannot access offset of type array on string, line 25"
== rowQuiet
0 "s"
3 "o"
2 "c"
-1 "d"
-5 "e"
5 "d"
-6 "s"
-9223372036854775807-1 "none"
'1' "e"
' 1' "e"
[Illegal string offset "1x", line 26] '1x' "e"
'x' "none"
1.7 "e"
true "e"
NULL "s"
array "TypeError: Cannot access offset of type array on string, line 26"
== cell
0 "first"
[Trying to access array offset on null, line 27] 3 null
[Trying to access array offset on int, line 27] 2 null
[Undefined array key -1, line 27] [Trying to access array offset on null, line 27] -1 null
[Undefined array key -5, line 27] [Trying to access array offset on null, line 27] -5 null
[Undefined array key 5, line 27] [Trying to access array offset on null, line 27] 5 null
[Undefined array key -6, line 27] [Trying to access array offset on null, line 27] -6 null
[Undefined array key -9223372036854775808, line 27] [Trying to access array offset on null, line 27] -9223372036854775807-1 null
'1' "t"
[Undefined array key " 1", line 27] [Trying to access array offset on null, line 27] ' 1' null
[Undefined array key "1x", line 27] [Trying to access array offset on null, line 27] '1x' null
[Undefined array key "x", line 27] [Trying to access array offset on null, line 27] 'x' null
[Implicit conversion from float 1.7 to int loses precision, line 27] 1.7 "t"
true "t"
[Using null as an array offset is deprecated, use an empty string instead, line 27] [Undefined array key "", line 27] [Trying to access array offset on null, line 27] NULL null
array "TypeError: Cannot access offset of type array on array, line 27"
== cellQuiet
0 "first"
3 "none"
2 "none"
-1 "none"
-5 "none"
5 "none"
-6 "none"
-9223372036854775807-1 "none"
'1' "t"
' 1' "none"
'1x' "none"
'x' "none"
[Implicit conversion from float 1.7 to int loses precision, line 28] 1.7 "t"
true "t"
[Using null as an array offset is deprecated, use an empty string instead, line 28] NULL "none"
array "TypeError: Cannot access offset of type array on array, line 28"
== fixed
0 "f"
3 "e"
2 "x"
-1 "d"
-5 "f"
[Uninitialized string offset 5, line 29] 5 ""
[Uninitialized string offset -6, line 29] -6 ""
[Uninitialized string offset -9223372036854775808, line 29] -9223372036854775807-1 ""
'1' "i"
' 1' "i"
[Illegal string offset "1x", line 29] '1x' "i"
'x' "TypeError: Cannot access offset of type string on string, line 29"
[String offset cast occurred, line 29] 1.7 "i"
[String offset cast occurred, line 29] true "i"
[String offset cast occurred, line 29] NULL "f"
array "TypeError: Cannot access offset of type array on string, line 29"
== hooked
(hook) 0 "h"
(hook) 3 "k"
(hook) 2 "o"
(hook) -1 "k"
-5 "left out"
5 "left out"
-6 "left out"
-9223372036854775807-1 "left out"
'1' "left out"
' 1' "left out"
'1x' "left out"
'x' "left out"
1.7 "left out"
true "left out"
NULL "left out"
array "left out"
== shared
0 "s"
3 "r"
2 "a"
-1 "d"
-5 "h"
5 "d"
-6 "s"
[Uninitialized string offset -9223372036854775808, line 31] -9223372036854775807-1 ""
'1' "h"
' 1' "h"
[Illegal string offset "1x", line 31] '1x' "h"
'x' "TypeError: Cannot access offset of type string on string, line 31"
[String offset cast occurred, line 31] 1.7 "h"
[String offset cast occurred, line 31] true "h"
[String offset cast occurred, line 31] NULL "s"
array "TypeError: Cannot access offset of type array on string, line 31"
== sharedHas
0 true
3 true
2 true
-1 true
-5 true
5 true
-6 true
-9223372036854775807-1 false
'1' true
' 1' true
'1x' false
'x' false
[Implicit conversion from float 1.7 to int loses precision, line 32] 1.7 true
true true
NULL true
array false
== sharedCode
0 115
3 114
2 97
-1 100
-5 104
5 100
-6 115
[Uninitialized string offset -9223372036854775808, line 33] [ord(): Providing an empty string is deprecated, line 33] -9223372036854775807-1 0
'1' 104
' 1' 104
[Illegal string offset "1x", line 33] '1x' 104
'x' "TypeError: Cannot access offset of type string on string, line 33"
[String offset cast occurred, line 33] 1.7 104
[String offset cast occurred, line 33] true 104
[String offset cast occurred, line 33] NULL 115
array "TypeError: Cannot access offset of type array on string, line 33"
== named
0 "a"
3 "\ufffd"
2 "0"
-1 "z"
-5 "a"
[Uninitialized string offset 5, line 34] 5 ""
[Uninitialized string offset -6, line 34] -6 ""
[Uninitialized string offset -9223372036854775808, line 34] -9223372036854775807-1 ""
'1' "b"
' 1' "b"
[Illegal string offset "1x", line 34] '1x' "b"
'x' "TypeError: Cannot access offset of type string on string, line 34"
[String offset cast occurred, line 34] 1.7 "b"
[String offset cast occurred, line 34] true "b"
[String offset cast occurred, line 34] NULL "a"
array "TypeError: Cannot access offset of type array on string, line 34"
== global
0 "wys"
3 "dyv"
2 "ryr"
-1 "dyr"
[Uninitialized string offset -5, line 35] -5 "ye"
[Uninitialized string offset 5, line 35] 5 "yr"
[Uninitialized string offset -6, line 35] -6 "ys"
[Uninitialized string offset -9223372036854775808, line 35] [Uninitialized string offset -9223372036854775808, line 35] -9223372036854775807-1 "n"
'1' "oye"
' 1' "oye"
[Illegal string offset "1x", line 35] [Illegal string offset "1x", line 35] '1x' "one"
'x' "TypeError: Cannot access offset of type string on string, line 35"
[String offset cast occurred, line 35] [Implicit conversion from float 1.7 to int loses precision, line 35] [String offset cast occurred, line 35] 1.7 "oye"
[String offset cast occurred, line 35] [String offset cast occurred, line 35] true "oye"
[String offset cast occurred, line 35] [String offset cast occurred, line 35] NULL "wys"
array "TypeError: Cannot access offset of type array on string, line 35"
== element
0 "w"
3 "d"
2 "r"
-1 "d"
[Uninitialized string offset -5, line 36] -5 ""
[Uninitialized string offset 5, line 36] 5 ""
[Uninitialized string offset -6, line 36] -6 ""
[Uninitialized string offset -9223372036854775808, line 36] -9223372036854775807-1 ""
'1' "o"
' 1' "o"
[Illegal string offset "1x", line 36] '1x' "o"
'x' "TypeError: Cannot access offset of type string on string, line 36"
[String offset cast occurred, line 36] 1.7 "o"
[String offset cast occurred, line 36] true "o"
[String offset cast occurred, line 36] NULL "w"
array "TypeError: Cannot access offset of type array on string, line 36"
== property
0 "no property"
3 "no property"
2 "no property"
-1 "no property"
-5 "no property"
5 "no property"
-6 "no property"
-9223372036854775807-1 "no property"
'1' "no property"
' 1' "no property"
[Illegal string offset "1x", line 37] '1x' "no property"
'x' "no property"
1.7 "no property"
true "no property"
NULL "no property"
array "TypeError: Cannot access offset of type array on string, line 37"
== lines
0 "a"
3 "\ufffd"
2 "0"
-1 "z"
-5 "a"
[Uninitialized string offset 5, line 40] 5 ""
[Uninitialized string offset -6, line 40] -6 ""
[Uninitialized string offset -9223372036854775808, line 40] -9223372036854775807-1 ""
'1' "b"
' 1' "b"
[Illegal string offset "1x", line 40] '1x' "b"
'x' "TypeError: Cannot access offset of type string on string, line 40"
[String offset cast occurred, line 40] 1.7 "b"
[String offset cast occurred, line 40] true "b"
[String offset cast occurred, line 40] NULL "a"
array "TypeError: Cannot access offset of type array on string, line 40"
== taken
[Cannot use string as array, line 42] [Cannot use string as array, line 42] [Cannot use string as array, line 42] [Cannot use string as array, line 42] 0 [null,null,null,null]
[Cannot use string as array, line 42] [Cannot use string as array, line 42] [Cannot use string as array, line 42] [Cannot use string as array, line 42] 3 [null,null,null,null]
[Cannot use string as array, line 42] [Cannot use string as array, line 42] [Cannot use string as array, line 42] [Cannot use string as array, line 42] 2 [null,null,null,null]
[Cannot use string as array, line 42] [Cannot use string as array, line 42] [Cannot use string as array, line 42] [Cannot use string as array, line 42] -1 [null,null,null,null]
[Cannot use string as array, line 42] [Cannot use string as array, line 42] [Cannot use string as array, line 42] [Cannot use string as array, line 42] -5 [null,null,null,null]
[Cannot use string as array, line 42] [Cannot use string as array, line 42] [Cannot use string as array, line 42] [Cannot use string as array, line 42] 5 [null,null,null,null]
[Cannot use string as array, line 42] [Cannot use string as array, line 42] [Cannot use string as array, line 42] [Cannot use string as array, line 42] -6 [null,null,null,null]
[Cannot use string as array, line 42] [Cannot use string as array, line 42] [Cannot use string as array, line 42] [Cannot use string as array, line 42] -9223372036854775807-1 [null,null,null,null]
[Cannot use string as array, line 42] [Cannot use string as array, line 42] [Cannot use string as array, line 42] [Cannot use string as array, line 42] '1' [null,null,null,null]
[Cannot use string as array, line 42] [Cannot use string as array, line 42] [Cannot use string as array, line 42] [Cannot use string as array, line 42] ' 1' [null,null,null,null]
[Cannot use string as array, line 42] [Cannot use string as array, line 42] [Cannot use string as array, line 42] [Cannot use string as array, line 42] '1x' [null,null,null,null]
[Cannot use string as array, line 42] [Cannot use string as array, line 42] [Cannot use string as array, line 42] [Cannot use string as array, line 42] 'x' [null,null,null,null]
[Cannot use string as array, line 42] [Cannot use string as array, line 42] [Cannot use string as array, line 42] [Cannot use string as array, line 42] 1.7 [null,null,null,null]
[Cannot use string as array, line 42] [Cannot use string as array, line 42] [Cannot use string as array, line 42] [Cannot use string as array, line 42] true [null,null,null,null]
[Cannot use string as array, line 42] [Cannot use string as array, line 42] [Cannot use string as array, line 42] [Cannot use string as array, line 42] NULL [null,null,null,null]
[Cannot use string as array, line 42] [Cannot use string as array, line 42] [Cannot use string as array, line 42] [Cannot use string as array, line 42] array [null,null,null,null]
== from outside
ay(get hidden) h
[Uninitialized string offset 9, line 64] n(get hidden) [Uninitialized string offset 9, line 64] 
== a reference, and a write between two reads
nn101
oy116
== one byte is one value
string(2) "ox"
string(1) "o"
string(5) "other"
