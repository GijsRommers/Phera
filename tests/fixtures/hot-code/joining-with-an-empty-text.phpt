--TEST--
A text joined to an empty one in a running loop: the same text, and each variable keeps its own
--FILE--
<?php
function long(int $i): string
{
    return str_repeat("line $i ", 6);
}

function appended(int $rounds): void
{
    for ($i = 0; $i < $rounds; $i++) {
        $line = long($i);
        $out = '';
        $out .= $line;
        $kept = $out;
        $out .= '!';
        $line .= '?';
    }
    var_dump($out, $kept, $line);
}

function appended_nothing(int $rounds): void
{
    $nothing = '';
    for ($i = 0; $i < $rounds; $i++) {
        $line = long($i);
        $other = $line;
        $line .= $nothing;
        $line .= '';
        $other .= '+';
    }
    var_dump($line, $other);
    $empty = '';
    for ($i = 0; $i < $rounds; $i++) {
        $empty .= $nothing;
    }
    var_dump($empty);
}

function joined(int $rounds): void
{
    $nothing = '';
    for ($i = 0; $i < $rounds; $i++) {
        $line = long($i);
        $left = $nothing . $line;
        $right = $line . $nothing;
        $left .= '<';
        $right .= '>';
        $none = $nothing . $nothing;
        $interpolated = "{$nothing}{$line}";
    }
    var_dump($line, $left, $right, $none, $interpolated);
}

function becomes_text(int $rounds): void
{
    $nothing = '';
    for ($i = 0; $i < $rounds; $i++) {
        $integer = $nothing . $i;
        $truth = true . $nothing;
        $null = $nothing . null;
        $float = 1.5 . $nothing;
        $appended = $nothing;
        $appended .= $i;
        $number = $i;
        $number .= $nothing;
    }
    var_dump($integer, $truth, $null, $float, $appended, $number);
}

function through_references(int $rounds): void
{
    $source = long(1);
    $reference = &$source;
    for ($i = 0; $i < $rounds; $i++) {
        $target = '';
        $target .= $source;
        $joined = '' . $source;
        $target[0] = 'L';
    }
    $reference = 'changed';
    var_dump($source, $target, $joined);
}

function bytes(int $rounds): void
{
    for ($i = 0; $i < $rounds; $i++) {
        $line = long($i);
        $copy = '';
        $copy .= $line;
        $copy[0] = 'X';
        $line[1] = 'Y';
    }
    var_dump($line, $copy);
}

appended(3000);
appended_nothing(3000);
joined(3000);
becomes_text(3000);
through_references(3000);
bytes(3000);
--EXPECT--
string(61) "line 2999 line 2999 line 2999 line 2999 line 2999 line 2999 !"
string(60) "line 2999 line 2999 line 2999 line 2999 line 2999 line 2999 "
string(61) "line 2999 line 2999 line 2999 line 2999 line 2999 line 2999 ?"
string(60) "line 2999 line 2999 line 2999 line 2999 line 2999 line 2999 "
string(61) "line 2999 line 2999 line 2999 line 2999 line 2999 line 2999 +"
string(0) ""
string(60) "line 2999 line 2999 line 2999 line 2999 line 2999 line 2999 "
string(61) "line 2999 line 2999 line 2999 line 2999 line 2999 line 2999 <"
string(61) "line 2999 line 2999 line 2999 line 2999 line 2999 line 2999 >"
string(0) ""
string(60) "line 2999 line 2999 line 2999 line 2999 line 2999 line 2999 "
string(4) "2999"
string(1) "1"
string(0) ""
string(3) "1.5"
string(4) "2999"
string(4) "2999"
string(7) "changed"
string(42) "Line 1 line 1 line 1 line 1 line 1 line 1 "
string(42) "line 1 line 1 line 1 line 1 line 1 line 1 "
string(60) "lYne 2999 line 2999 line 2999 line 2999 line 2999 line 2999 "
string(60) "Xine 2999 line 2999 line 2999 line 2999 line 2999 line 2999 "
