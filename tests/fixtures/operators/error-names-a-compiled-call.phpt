--TEST--
The type error of a symmetric operator names a function that is compiled away after a call
--FILE--
<?php
class S
{
    public function m() { return 'q'; }
    public static function s() { return 'q'; }
}
function e() { return []; }
function report($code)
{
    try {
        echo $code, ': ';
        $r = eval('return (function () { $s = "q"; $k = ["a" => []]; $o = new S; return ' . $code . '; })();');
        echo json_encode($r), "\n";
    } catch (TypeError $e) {
        echo $e->getMessage(), "\n";
    }
}
foreach ([
    'strlen($s)', 'strval($s)', 'is_null($s)', 'count($k)', 'gettype($s)', 'in_array($s, $k)', 'trim($s)',
    'substr($s, 0)', 'chr(65)', 'ord("a")', 'strlen("abc")', '\clone($o)', 'clone $o', 'sprintf("%s", $s)',
    'strrev($s)', 'strlen(string: $s)', 'strlen(...[$s])', 'ord($s)', '$o->m()', 'S::s()',
    'strlen(...)', '$o->m(...)', 'S::s(...)',
    '($s |> strlen(...))', '($s |> strrev(...))', '($s |> strrev(...) |> trim(...))',
    '($s |> trim(...) |> strrev(...))', '($s |> $o->m(...))', '($s |> "strlen")', '(65 |> chr(...))',
] as $operand) {
    report("$operand & e()");
    report("e() & $operand");
    report("$operand & \$k['a']");
}
--EXPECT--
strlen($s) & e(): Unsupported operand types: array & int
e() & strlen($s): Unsupported operand types: array & int
strlen($s) & $k['a']: Unsupported operand types: int & array
strval($s) & e(): Unsupported operand types: array & string
e() & strval($s): Unsupported operand types: array & string
strval($s) & $k['a']: Unsupported operand types: string & array
is_null($s) & e(): Unsupported operand types: array & bool
e() & is_null($s): Unsupported operand types: array & bool
is_null($s) & $k['a']: Unsupported operand types: bool & array
count($k) & e(): Unsupported operand types: array & int
e() & count($k): Unsupported operand types: array & int
count($k) & $k['a']: Unsupported operand types: int & array
gettype($s) & e(): Unsupported operand types: array & string
e() & gettype($s): Unsupported operand types: array & string
gettype($s) & $k['a']: Unsupported operand types: string & array
in_array($s, $k) & e(): Unsupported operand types: array & bool
e() & in_array($s, $k): Unsupported operand types: array & bool
in_array($s, $k) & $k['a']: Unsupported operand types: bool & array
trim($s) & e(): Unsupported operand types: array & string
e() & trim($s): Unsupported operand types: array & string
trim($s) & $k['a']: Unsupported operand types: string & array
substr($s, 0) & e(): Unsupported operand types: array & string
e() & substr($s, 0): Unsupported operand types: array & string
substr($s, 0) & $k['a']: Unsupported operand types: string & array
chr(65) & e(): Unsupported operand types: array & string
e() & chr(65): Unsupported operand types: array & string
chr(65) & $k['a']: Unsupported operand types: array & string
ord("a") & e(): Unsupported operand types: array & int
e() & ord("a"): Unsupported operand types: array & int
ord("a") & $k['a']: Unsupported operand types: array & int
strlen("abc") & e(): Unsupported operand types: array & int
e() & strlen("abc"): Unsupported operand types: array & int
strlen("abc") & $k['a']: Unsupported operand types: array & int
\clone($o) & e(): Unsupported operand types: array & S
e() & \clone($o): Unsupported operand types: array & S
\clone($o) & $k['a']: Unsupported operand types: S & array
clone $o & e(): Unsupported operand types: array & S
e() & clone $o: Unsupported operand types: array & S
clone $o & $k['a']: Unsupported operand types: S & array
sprintf("%s", $s) & e(): Unsupported operand types: array & string
e() & sprintf("%s", $s): Unsupported operand types: array & string
sprintf("%s", $s) & $k['a']: Unsupported operand types: string & array
strrev($s) & e(): Unsupported operand types: string & array
e() & strrev($s): Unsupported operand types: array & string
strrev($s) & $k['a']: Unsupported operand types: string & array
strlen(string: $s) & e(): Unsupported operand types: int & array
e() & strlen(string: $s): Unsupported operand types: array & int
strlen(string: $s) & $k['a']: Unsupported operand types: int & array
strlen(...[$s]) & e(): Unsupported operand types: int & array
e() & strlen(...[$s]): Unsupported operand types: array & int
strlen(...[$s]) & $k['a']: Unsupported operand types: int & array
ord($s) & e(): Unsupported operand types: int & array
e() & ord($s): Unsupported operand types: array & int
ord($s) & $k['a']: Unsupported operand types: int & array
$o->m() & e(): Unsupported operand types: string & array
e() & $o->m(): Unsupported operand types: array & string
$o->m() & $k['a']: Unsupported operand types: string & array
S::s() & e(): Unsupported operand types: string & array
e() & S::s(): Unsupported operand types: array & string
S::s() & $k['a']: Unsupported operand types: string & array
strlen(...) & e(): Unsupported operand types: array & Closure
e() & strlen(...): Unsupported operand types: array & Closure
strlen(...) & $k['a']: Unsupported operand types: Closure & array
$o->m(...) & e(): Unsupported operand types: array & Closure
e() & $o->m(...): Unsupported operand types: array & Closure
$o->m(...) & $k['a']: Unsupported operand types: Closure & array
S::s(...) & e(): Unsupported operand types: array & Closure
e() & S::s(...): Unsupported operand types: array & Closure
S::s(...) & $k['a']: Unsupported operand types: Closure & array
($s |> strlen(...)) & e(): Unsupported operand types: array & int
e() & ($s |> strlen(...)): Unsupported operand types: array & int
($s |> strlen(...)) & $k['a']: Unsupported operand types: int & array
($s |> strrev(...)) & e(): Unsupported operand types: string & array
e() & ($s |> strrev(...)): Unsupported operand types: array & string
($s |> strrev(...)) & $k['a']: Unsupported operand types: string & array
($s |> strrev(...) |> trim(...)) & e(): Unsupported operand types: array & string
e() & ($s |> strrev(...) |> trim(...)): Unsupported operand types: array & string
($s |> strrev(...) |> trim(...)) & $k['a']: Unsupported operand types: string & array
($s |> trim(...) |> strrev(...)) & e(): Unsupported operand types: string & array
e() & ($s |> trim(...) |> strrev(...)): Unsupported operand types: array & string
($s |> trim(...) |> strrev(...)) & $k['a']: Unsupported operand types: string & array
($s |> $o->m(...)) & e(): Unsupported operand types: string & array
e() & ($s |> $o->m(...)): Unsupported operand types: array & string
($s |> $o->m(...)) & $k['a']: Unsupported operand types: string & array
($s |> "strlen") & e(): Unsupported operand types: int & array
e() & ($s |> "strlen"): Unsupported operand types: array & int
($s |> "strlen") & $k['a']: Unsupported operand types: int & array
(65 |> chr(...)) & e(): Unsupported operand types: string & array
e() & (65 |> chr(...)): Unsupported operand types: array & string
(65 |> chr(...)) & $k['a']: Unsupported operand types: string & array
