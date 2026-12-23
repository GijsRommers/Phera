--TEST--
echo and print convert a value before they write it
--FILE--
<?php
class Text { function __construct(public $text = 'text') {} function __toString(): string { echo '<in>'; return $this->text; } }
class Warns { function __toString(): string { return '' . [1]; } }
class Refuses { function __toString(): string { echo '<refuses>'; throw new Exception('no text'); } }
class Plain { public $value; static $shared; const LIST = [1]; }
$prints = function (int $level, string $message, string $file, int $line) { echo "<$message @$line>"; return true; };
$declines = function (int $level, string $message) { echo "<$message>"; return false; };
$throws = function (int $level, string $message) { echo "<$message>"; throw new ErrorException($message); };

$tests = [
    'echo' => function ($v) { echo $v; },
    'print' => function ($v) { return print $v; },
    'undefined' => function () { echo $nope; return print $nope; },
    'loop' => function ($v) { for ($i = 0; $i < 3; $i++) { echo $v; echo ',', $i, ';'; } },
    'several' => function ($v) { echo 'a', $v, 'b', $v, 'c'; },
    'reference' => function (&$v) { echo $v; print $v; },
    'element' => function ($v) { $a = ['k' => $v]; echo $a['k'], $a['none']; },
    'property' => function ($v) { $o = new Plain; $o->value = $v; Plain::$shared = $v; echo $o->value, Plain::$shared, Plain::LIST; },
    'joined' => function ($v) { echo $v . 'x', "[$v]"; },
    'tag' => function ($v) { ?><b><?= $v ?></b><?php },
];
$values = ['array' => [1], 'NAN' => NAN, 'float' => 1.5, 'null' => null, 'true' => true, 'Text' => new Text, 'Warns' => new Warns, 'Refuses' => new Refuses, 'Plain' => new Plain];
foreach (['prints' => $prints, 'declines' => $declines, 'throws' => $throws] as $kind => $handler) {
    set_error_handler($handler);
    foreach ($tests as $name => $test) {
        foreach ($values as $of => $value) {
            echo "$kind, $name $of: ";
            try {
                $result = $test($value);
                if ($result !== null) echo " = $result";
            } catch (Throwable $error) {
                echo ' {', $error::class, ': ', $error->getMessage(), '}';
            }
            echo "\n";
        }
    }
    restore_error_handler();
}

set_error_handler(function () use (&$changing) { $changing = 'changed'; return true; });
$changing = [1];
echo $changing, '|', $changing, "\n";
set_error_handler($prints);
ob_start();
echo [1];
var_dump(ob_get_clean());
ob_start(fn ($text) => strtoupper($text));
echo [1], 'x';
ob_end_flush();
echo "\n";
set_error_handler(function () { ob_start(); echo 'inner '; return true; });
echo [1];
var_dump(ob_get_clean());
?>
--EXPECTF--
prints, echo array: <Array to string conversion @11>Array
prints, echo NAN: <unexpected NAN value was coerced to string @11>NAN
prints, echo float: 1.5
prints, echo null: 
prints, echo true: 1
prints, echo Text: <in>text
prints, echo Warns: <Array to string conversion @3>Array
prints, echo Refuses: <refuses> {Exception: no text}
prints, echo Plain:  {Error: Object of class Plain could not be converted to string}
prints, print array: <Array to string conversion @12>Array = 1
prints, print NAN: <unexpected NAN value was coerced to string @12>NAN = 1
prints, print float: 1.5 = 1
prints, print null:  = 1
prints, print true: 1 = 1
prints, print Text: <in>text = 1
prints, print Warns: <Array to string conversion @3>Array = 1
prints, print Refuses: <refuses> {Exception: no text}
prints, print Plain:  {Error: Object of class Plain could not be converted to string}
prints, undefined array: <Undefined variable $nope @13><Undefined variable $nope @13> = 1
prints, undefined NAN: <Undefined variable $nope @13><Undefined variable $nope @13> = 1
prints, undefined float: <Undefined variable $nope @13><Undefined variable $nope @13> = 1
prints, undefined null: <Undefined variable $nope @13><Undefined variable $nope @13> = 1
prints, undefined true: <Undefined variable $nope @13><Undefined variable $nope @13> = 1
prints, undefined Text: <Undefined variable $nope @13><Undefined variable $nope @13> = 1
prints, undefined Warns: <Undefined variable $nope @13><Undefined variable $nope @13> = 1
prints, undefined Refuses: <Undefined variable $nope @13><Undefined variable $nope @13> = 1
prints, undefined Plain: <Undefined variable $nope @13><Undefined variable $nope @13> = 1
prints, loop array: <Array to string conversion @14>Array,0;<Array to string conversion @14>Array,1;<Array to string conversion @14>Array,2;
prints, loop NAN: <unexpected NAN value was coerced to string @14>NAN,0;<unexpected NAN value was coerced to string @14>NAN,1;<unexpected NAN value was coerced to string @14>NAN,2;
prints, loop float: 1.5,0;1.5,1;1.5,2;
prints, loop null: ,0;,1;,2;
prints, loop true: 1,0;1,1;1,2;
prints, loop Text: <in>text,0;<in>text,1;<in>text,2;
prints, loop Warns: <Array to string conversion @3>Array,0;<Array to string conversion @3>Array,1;<Array to string conversion @3>Array,2;
prints, loop Refuses: <refuses> {Exception: no text}
prints, loop Plain:  {Error: Object of class Plain could not be converted to string}
prints, several array: a<Array to string conversion @15>Arrayb<Array to string conversion @15>Arrayc
prints, several NAN: a<unexpected NAN value was coerced to string @15>NANb<unexpected NAN value was coerced to string @15>NANc
prints, several float: a1.5b1.5c
prints, several null: abc
prints, several true: a1b1c
prints, several Text: a<in>textb<in>textc
prints, several Warns: a<Array to string conversion @3>Arrayb<Array to string conversion @3>Arrayc
prints, several Refuses: a<refuses> {Exception: no text}
prints, several Plain: a {Error: Object of class Plain could not be converted to string}
prints, reference array: <Array to string conversion @16>Array<Array to string conversion @16>Array
prints, reference NAN: <unexpected NAN value was coerced to string @16>NAN<unexpected NAN value was coerced to string @16>NAN
prints, reference float: 1.51.5
prints, reference null: 
prints, reference true: 11
prints, reference Text: <in>text<in>text
prints, reference Warns: <Array to string conversion @3>Array<Array to string conversion @3>Array
prints, reference Refuses: <refuses> {Exception: no text}
prints, reference Plain:  {Error: Object of class Plain could not be converted to string}
prints, element array: <Array to string conversion @17>Array<Undefined array key "none" @17>
prints, element NAN: <unexpected NAN value was coerced to string @17>NAN<Undefined array key "none" @17>
prints, element float: 1.5<Undefined array key "none" @17>
prints, element null: <Undefined array key "none" @17>
prints, element true: 1<Undefined array key "none" @17>
prints, element Text: <in>text<Undefined array key "none" @17>
prints, element Warns: <Array to string conversion @3>Array<Undefined array key "none" @17>
prints, element Refuses: <refuses> {Exception: no text}
prints, element Plain:  {Error: Object of class Plain could not be converted to string}
prints, property array: <Array to string conversion @18>Array<Array to string conversion @18>Array<Array to string conversion @18>Array
prints, property NAN: <unexpected NAN value was coerced to string @18>NAN<unexpected NAN value was coerced to string @18>NAN<Array to string conversion @18>Array
prints, property float: 1.51.5<Array to string conversion @18>Array
prints, property null: <Array to string conversion @18>Array
prints, property true: 11<Array to string conversion @18>Array
prints, property Text: <in>text<in>text<Array to string conversion @18>Array
prints, property Warns: <Array to string conversion @3>Array<Array to string conversion @3>Array<Array to string conversion @18>Array
prints, property Refuses: <refuses> {Exception: no text}
prints, property Plain:  {Error: Object of class Plain could not be converted to string}
prints, joined array: <Array to string conversion @19>Arrayx<Array to string conversion @19>[Array]
prints, joined NAN: <unexpected NAN value was coerced to string @19>NANx<unexpected NAN value was coerced to string @19>[NAN]
prints, joined float: 1.5x[1.5]
prints, joined null: x[]
prints, joined true: 1x[1]
prints, joined Text: <in>textx<in>[text]
prints, joined Warns: <Array to string conversion @3>Arrayx<Array to string conversion @3>[Array]
prints, joined Refuses: <refuses> {Exception: no text}
prints, joined Plain:  {Error: Object of class Plain could not be converted to string}
prints, tag array: <b><Array to string conversion @20>Array</b>
prints, tag NAN: <b><unexpected NAN value was coerced to string @20>NAN</b>
prints, tag float: <b>1.5</b>
prints, tag null: <b></b>
prints, tag true: <b>1</b>
prints, tag Text: <b><in>text</b>
prints, tag Warns: <b><Array to string conversion @3>Array</b>
prints, tag Refuses: <b><refuses> {Exception: no text}
prints, tag Plain: <b> {Error: Object of class Plain could not be converted to string}
declines, echo array: <Array to string conversion>
Warning: Array to string conversion in %s on line 11
Array
declines, echo NAN: <unexpected NAN value was coerced to string>
Warning: unexpected NAN value was coerced to string in %s on line 11
NAN
declines, echo float: 1.5
declines, echo null: 
declines, echo true: 1
declines, echo Text: <in>text
declines, echo Warns: <Array to string conversion>
Warning: Array to string conversion in %s on line 3
Array
declines, echo Refuses: <refuses> {Exception: no text}
declines, echo Plain:  {Error: Object of class Plain could not be converted to string}
declines, print array: <Array to string conversion>
Warning: Array to string conversion in %s on line 12
Array = 1
declines, print NAN: <unexpected NAN value was coerced to string>
Warning: unexpected NAN value was coerced to string in %s on line 12
NAN = 1
declines, print float: 1.5 = 1
declines, print null:  = 1
declines, print true: 1 = 1
declines, print Text: <in>text = 1
declines, print Warns: <Array to string conversion>
Warning: Array to string conversion in %s on line 3
Array = 1
declines, print Refuses: <refuses> {Exception: no text}
declines, print Plain:  {Error: Object of class Plain could not be converted to string}
declines, undefined array: <Undefined variable $nope>
Warning: Undefined variable $nope in %s on line 13
<Undefined variable $nope>
Warning: Undefined variable $nope in %s on line 13
 = 1
declines, undefined NAN: <Undefined variable $nope>
Warning: Undefined variable $nope in %s on line 13
<Undefined variable $nope>
Warning: Undefined variable $nope in %s on line 13
 = 1
declines, undefined float: <Undefined variable $nope>
Warning: Undefined variable $nope in %s on line 13
<Undefined variable $nope>
Warning: Undefined variable $nope in %s on line 13
 = 1
declines, undefined null: <Undefined variable $nope>
Warning: Undefined variable $nope in %s on line 13
<Undefined variable $nope>
Warning: Undefined variable $nope in %s on line 13
 = 1
declines, undefined true: <Undefined variable $nope>
Warning: Undefined variable $nope in %s on line 13
<Undefined variable $nope>
Warning: Undefined variable $nope in %s on line 13
 = 1
declines, undefined Text: <Undefined variable $nope>
Warning: Undefined variable $nope in %s on line 13
<Undefined variable $nope>
Warning: Undefined variable $nope in %s on line 13
 = 1
declines, undefined Warns: <Undefined variable $nope>
Warning: Undefined variable $nope in %s on line 13
<Undefined variable $nope>
Warning: Undefined variable $nope in %s on line 13
 = 1
declines, undefined Refuses: <Undefined variable $nope>
Warning: Undefined variable $nope in %s on line 13
<Undefined variable $nope>
Warning: Undefined variable $nope in %s on line 13
 = 1
declines, undefined Plain: <Undefined variable $nope>
Warning: Undefined variable $nope in %s on line 13
<Undefined variable $nope>
Warning: Undefined variable $nope in %s on line 13
 = 1
declines, loop array: <Array to string conversion>
Warning: Array to string conversion in %s on line 14
Array,0;<Array to string conversion>
Warning: Array to string conversion in %s on line 14
Array,1;<Array to string conversion>
Warning: Array to string conversion in %s on line 14
Array,2;
declines, loop NAN: <unexpected NAN value was coerced to string>
Warning: unexpected NAN value was coerced to string in %s on line 14
NAN,0;<unexpected NAN value was coerced to string>
Warning: unexpected NAN value was coerced to string in %s on line 14
NAN,1;<unexpected NAN value was coerced to string>
Warning: unexpected NAN value was coerced to string in %s on line 14
NAN,2;
declines, loop float: 1.5,0;1.5,1;1.5,2;
declines, loop null: ,0;,1;,2;
declines, loop true: 1,0;1,1;1,2;
declines, loop Text: <in>text,0;<in>text,1;<in>text,2;
declines, loop Warns: <Array to string conversion>
Warning: Array to string conversion in %s on line 3
Array,0;<Array to string conversion>
Warning: Array to string conversion in %s on line 3
Array,1;<Array to string conversion>
Warning: Array to string conversion in %s on line 3
Array,2;
declines, loop Refuses: <refuses> {Exception: no text}
declines, loop Plain:  {Error: Object of class Plain could not be converted to string}
declines, several array: a<Array to string conversion>
Warning: Array to string conversion in %s on line 15
Arrayb<Array to string conversion>
Warning: Array to string conversion in %s on line 15
Arrayc
declines, several NAN: a<unexpected NAN value was coerced to string>
Warning: unexpected NAN value was coerced to string in %s on line 15
NANb<unexpected NAN value was coerced to string>
Warning: unexpected NAN value was coerced to string in %s on line 15
NANc
declines, several float: a1.5b1.5c
declines, several null: abc
declines, several true: a1b1c
declines, several Text: a<in>textb<in>textc
declines, several Warns: a<Array to string conversion>
Warning: Array to string conversion in %s on line 3
Arrayb<Array to string conversion>
Warning: Array to string conversion in %s on line 3
Arrayc
declines, several Refuses: a<refuses> {Exception: no text}
declines, several Plain: a {Error: Object of class Plain could not be converted to string}
declines, reference array: <Array to string conversion>
Warning: Array to string conversion in %s on line 16
Array<Array to string conversion>
Warning: Array to string conversion in %s on line 16
Array
declines, reference NAN: <unexpected NAN value was coerced to string>
Warning: unexpected NAN value was coerced to string in %s on line 16
NAN<unexpected NAN value was coerced to string>
Warning: unexpected NAN value was coerced to string in %s on line 16
NAN
declines, reference float: 1.51.5
declines, reference null: 
declines, reference true: 11
declines, reference Text: <in>text<in>text
declines, reference Warns: <Array to string conversion>
Warning: Array to string conversion in %s on line 3
Array<Array to string conversion>
Warning: Array to string conversion in %s on line 3
Array
declines, reference Refuses: <refuses> {Exception: no text}
declines, reference Plain:  {Error: Object of class Plain could not be converted to string}
declines, element array: <Array to string conversion>
Warning: Array to string conversion in %s on line 17
Array<Undefined array key "none">
Warning: Undefined array key "none" in %s on line 17

declines, element NAN: <unexpected NAN value was coerced to string>
Warning: unexpected NAN value was coerced to string in %s on line 17
NAN<Undefined array key "none">
Warning: Undefined array key "none" in %s on line 17

declines, element float: 1.5<Undefined array key "none">
Warning: Undefined array key "none" in %s on line 17

declines, element null: <Undefined array key "none">
Warning: Undefined array key "none" in %s on line 17

declines, element true: 1<Undefined array key "none">
Warning: Undefined array key "none" in %s on line 17

declines, element Text: <in>text<Undefined array key "none">
Warning: Undefined array key "none" in %s on line 17

declines, element Warns: <Array to string conversion>
Warning: Array to string conversion in %s on line 3
Array<Undefined array key "none">
Warning: Undefined array key "none" in %s on line 17

declines, element Refuses: <refuses> {Exception: no text}
declines, element Plain:  {Error: Object of class Plain could not be converted to string}
declines, property array: <Array to string conversion>
Warning: Array to string conversion in %s on line 18
Array<Array to string conversion>
Warning: Array to string conversion in %s on line 18
Array<Array to string conversion>
Warning: Array to string conversion in %s on line 18
Array
declines, property NAN: <unexpected NAN value was coerced to string>
Warning: unexpected NAN value was coerced to string in %s on line 18
NAN<unexpected NAN value was coerced to string>
Warning: unexpected NAN value was coerced to string in %s on line 18
NAN<Array to string conversion>
Warning: Array to string conversion in %s on line 18
Array
declines, property float: 1.51.5<Array to string conversion>
Warning: Array to string conversion in %s on line 18
Array
declines, property null: <Array to string conversion>
Warning: Array to string conversion in %s on line 18
Array
declines, property true: 11<Array to string conversion>
Warning: Array to string conversion in %s on line 18
Array
declines, property Text: <in>text<in>text<Array to string conversion>
Warning: Array to string conversion in %s on line 18
Array
declines, property Warns: <Array to string conversion>
Warning: Array to string conversion in %s on line 3
Array<Array to string conversion>
Warning: Array to string conversion in %s on line 3
Array<Array to string conversion>
Warning: Array to string conversion in %s on line 18
Array
declines, property Refuses: <refuses> {Exception: no text}
declines, property Plain:  {Error: Object of class Plain could not be converted to string}
declines, joined array: <Array to string conversion>
Warning: Array to string conversion in %s on line 19
Arrayx<Array to string conversion>
Warning: Array to string conversion in %s on line 19
[Array]
declines, joined NAN: <unexpected NAN value was coerced to string>
Warning: unexpected NAN value was coerced to string in %s on line 19
NANx<unexpected NAN value was coerced to string>
Warning: unexpected NAN value was coerced to string in %s on line 19
[NAN]
declines, joined float: 1.5x[1.5]
declines, joined null: x[]
declines, joined true: 1x[1]
declines, joined Text: <in>textx<in>[text]
declines, joined Warns: <Array to string conversion>
Warning: Array to string conversion in %s on line 3
Arrayx<Array to string conversion>
Warning: Array to string conversion in %s on line 3
[Array]
declines, joined Refuses: <refuses> {Exception: no text}
declines, joined Plain:  {Error: Object of class Plain could not be converted to string}
declines, tag array: <b><Array to string conversion>
Warning: Array to string conversion in %s on line 20
Array</b>
declines, tag NAN: <b><unexpected NAN value was coerced to string>
Warning: unexpected NAN value was coerced to string in %s on line 20
NAN</b>
declines, tag float: <b>1.5</b>
declines, tag null: <b></b>
declines, tag true: <b>1</b>
declines, tag Text: <b><in>text</b>
declines, tag Warns: <b><Array to string conversion>
Warning: Array to string conversion in %s on line 3
Array</b>
declines, tag Refuses: <b><refuses> {Exception: no text}
declines, tag Plain: <b> {Error: Object of class Plain could not be converted to string}
throws, echo array: <Array to string conversion>Array {ErrorException: Array to string conversion}
throws, echo NAN: <unexpected NAN value was coerced to string>NAN {ErrorException: unexpected NAN value was coerced to string}
throws, echo float: 1.5
throws, echo null: 
throws, echo true: 1
throws, echo Text: <in>text
throws, echo Warns: <Array to string conversion> {ErrorException: Array to string conversion}
throws, echo Refuses: <refuses> {Exception: no text}
throws, echo Plain:  {Error: Object of class Plain could not be converted to string}
throws, print array: <Array to string conversion>Array {ErrorException: Array to string conversion}
throws, print NAN: <unexpected NAN value was coerced to string>NAN {ErrorException: unexpected NAN value was coerced to string}
throws, print float: 1.5 = 1
throws, print null:  = 1
throws, print true: 1 = 1
throws, print Text: <in>text = 1
throws, print Warns: <Array to string conversion> {ErrorException: Array to string conversion}
throws, print Refuses: <refuses> {Exception: no text}
throws, print Plain:  {Error: Object of class Plain could not be converted to string}
throws, undefined array: <Undefined variable $nope> {ErrorException: Undefined variable $nope}
throws, undefined NAN: <Undefined variable $nope> {ErrorException: Undefined variable $nope}
throws, undefined float: <Undefined variable $nope> {ErrorException: Undefined variable $nope}
throws, undefined null: <Undefined variable $nope> {ErrorException: Undefined variable $nope}
throws, undefined true: <Undefined variable $nope> {ErrorException: Undefined variable $nope}
throws, undefined Text: <Undefined variable $nope> {ErrorException: Undefined variable $nope}
throws, undefined Warns: <Undefined variable $nope> {ErrorException: Undefined variable $nope}
throws, undefined Refuses: <Undefined variable $nope> {ErrorException: Undefined variable $nope}
throws, undefined Plain: <Undefined variable $nope> {ErrorException: Undefined variable $nope}
throws, loop array: <Array to string conversion>Array {ErrorException: Array to string conversion}
throws, loop NAN: <unexpected NAN value was coerced to string>NAN {ErrorException: unexpected NAN value was coerced to string}
throws, loop float: 1.5,0;1.5,1;1.5,2;
throws, loop null: ,0;,1;,2;
throws, loop true: 1,0;1,1;1,2;
throws, loop Text: <in>text,0;<in>text,1;<in>text,2;
throws, loop Warns: <Array to string conversion> {ErrorException: Array to string conversion}
throws, loop Refuses: <refuses> {Exception: no text}
throws, loop Plain:  {Error: Object of class Plain could not be converted to string}
throws, several array: a<Array to string conversion>Array {ErrorException: Array to string conversion}
throws, several NAN: a<unexpected NAN value was coerced to string>NAN {ErrorException: unexpected NAN value was coerced to string}
throws, several float: a1.5b1.5c
throws, several null: abc
throws, several true: a1b1c
throws, several Text: a<in>textb<in>textc
throws, several Warns: a<Array to string conversion> {ErrorException: Array to string conversion}
throws, several Refuses: a<refuses> {Exception: no text}
throws, several Plain: a {Error: Object of class Plain could not be converted to string}
throws, reference array: <Array to string conversion>Array {ErrorException: Array to string conversion}
throws, reference NAN: <unexpected NAN value was coerced to string>NAN {ErrorException: unexpected NAN value was coerced to string}
throws, reference float: 1.51.5
throws, reference null: 
throws, reference true: 11
throws, reference Text: <in>text<in>text
throws, reference Warns: <Array to string conversion> {ErrorException: Array to string conversion}
throws, reference Refuses: <refuses> {Exception: no text}
throws, reference Plain:  {Error: Object of class Plain could not be converted to string}
throws, element array: <Array to string conversion>Array {ErrorException: Array to string conversion}
throws, element NAN: <unexpected NAN value was coerced to string>NAN {ErrorException: unexpected NAN value was coerced to string}
throws, element float: 1.5<Undefined array key "none"> {ErrorException: Undefined array key "none"}
throws, element null: <Undefined array key "none"> {ErrorException: Undefined array key "none"}
throws, element true: 1<Undefined array key "none"> {ErrorException: Undefined array key "none"}
throws, element Text: <in>text<Undefined array key "none"> {ErrorException: Undefined array key "none"}
throws, element Warns: <Array to string conversion> {ErrorException: Array to string conversion}
throws, element Refuses: <refuses> {Exception: no text}
throws, element Plain:  {Error: Object of class Plain could not be converted to string}
throws, property array: <Array to string conversion>Array {ErrorException: Array to string conversion}
throws, property NAN: <unexpected NAN value was coerced to string>NAN {ErrorException: unexpected NAN value was coerced to string}
throws, property float: 1.51.5<Array to string conversion>Array {ErrorException: Array to string conversion}
throws, property null: <Array to string conversion>Array {ErrorException: Array to string conversion}
throws, property true: 11<Array to string conversion>Array {ErrorException: Array to string conversion}
throws, property Text: <in>text<in>text<Array to string conversion>Array {ErrorException: Array to string conversion}
throws, property Warns: <Array to string conversion> {ErrorException: Array to string conversion}
throws, property Refuses: <refuses> {Exception: no text}
throws, property Plain:  {Error: Object of class Plain could not be converted to string}
throws, joined array: <Array to string conversion> {ErrorException: Array to string conversion}
throws, joined NAN: <unexpected NAN value was coerced to string> {ErrorException: unexpected NAN value was coerced to string}
throws, joined float: 1.5x[1.5]
throws, joined null: x[]
throws, joined true: 1x[1]
throws, joined Text: <in>textx<in>[text]
throws, joined Warns: <Array to string conversion> {ErrorException: Array to string conversion}
throws, joined Refuses: <refuses> {Exception: no text}
throws, joined Plain:  {Error: Object of class Plain could not be converted to string}
throws, tag array: <b><Array to string conversion>Array {ErrorException: Array to string conversion}
throws, tag NAN: <b><unexpected NAN value was coerced to string>NAN {ErrorException: unexpected NAN value was coerced to string}
throws, tag float: <b>1.5</b>
throws, tag null: <b></b>
throws, tag true: <b>1</b>
throws, tag Text: <b><in>text</b>
throws, tag Warns: <b><Array to string conversion> {ErrorException: Array to string conversion}
throws, tag Refuses: <b><refuses> {Exception: no text}
throws, tag Plain: <b> {Error: Object of class Plain could not be converted to string}
Array|changed
string(37) "<Array to string conversion @45>Array"
<ARRAY TO STRING CONVERSION @48>ARRAYX
string(11) "inner Array"
