--TEST--
var_dump and print_r show a closure's name, place, variables, object and parameters
--FILE--
<?php
namespace App;
ob_start(fn($text) => preg_replace('/string\(\d+\)(?= ".*FILE)/', 'string(N)', str_replace([__FILE__, __DIR__ . '/'], ['FILE', ''], $text)));
class A { public $p = 1; function m($x, &$y, ...$z) { return 1; } static function s(int $a = 5) {} function make() { return [fn() => $this->p, static fn() => 1, function () { return $this; }, $this->m(...), self::s(...)]; } function __call($n, $a) {} static function __callStatic($n, $a) {} }
$q = 5; $r = [1]; $o = new \stdClass;
$list = [
 function ($a, &$b, $c = 1, ...$d) {},
 fn(int $x, ?string $y = null) => $x + $q,
 function () use ($q, &$r, $o) { static $n = 3, $t = 'text', $u, $f = 1.5, $k = [1, 2], $e = [], $b = true; },
 function () { static $made = new \ArrayObject; },
 strlen(...), trim(...), array_map(...),
 \Closure::fromCallable('App\named'), \Closure::fromCallable([new A, 'm']), \Closure::fromCallable('App\A::s'),
 (new A)->magic(...), A::magicStatic(...),
 fn() => $undefined,
 fn&(array &$x) => $x,
];
function named($first, $second = 2) { static $calls = 0; $calls++; }
foreach ($list as $c) { var_dump($c); print_r($c); echo "\n"; }
foreach ((new A)->make() as $c) { var_dump($c); print_r($c); echo "\n"; }
$counter = function () { static $n = 0; return ++$n; };
$counter(); $counter(); var_dump($counter);
$two = clone $counter; $two(); print_r($two); print_r($counter);
$self = function () use (&$self) { return $self; }; var_dump($self);
class Holder { public $f; private $g; function __construct() { $this->f = fn() => $this; $this->g = function ($x) { return $x; }; } }
var_dump(new Holder); print_r(new Holder);
var_export(fn() => 1); echo "\n"; echo json_encode(fn() => 1), "\n"; var_dump((array)(fn() => 1) == [], (bool)$list[0], count((array)$list[0]));
$bound = \Closure::bind(function () {}, new A, A::class); var_dump($bound);
$scoped = \Closure::bind(static function () {}, null, A::class); var_dump($scoped);
echo print_r([$list[4]], true); var_dump([[$list[0]]]);

--EXPECT--
object(Closure)#3 (4) {
  ["name"]=>
  string(N) "{closure:FILE:7}"
  ["file"]=>
  string(N) "FILE"
  ["line"]=>
  int(7)
  ["parameter"]=>
  array(4) {
    ["$a"]=>
    string(10) "<required>"
    ["&$b"]=>
    string(10) "<required>"
    ["$c"]=>
    string(10) "<optional>"
    ["$d"]=>
    string(10) "<optional>"
  }
}
Closure Object
(
    [name] => {closure:FILE:7}
    [file] => FILE
    [line] => 7
    [parameter] => Array
        (
            [$a] => <required>
            [&$b] => <required>
            [$c] => <optional>
            [$d] => <optional>
        )

)

object(Closure)#4 (5) {
  ["name"]=>
  string(N) "{closure:FILE:8}"
  ["file"]=>
  string(N) "FILE"
  ["line"]=>
  int(8)
  ["static"]=>
  array(1) {
    ["q"]=>
    int(5)
  }
  ["parameter"]=>
  array(2) {
    ["$x"]=>
    string(10) "<required>"
    ["$y"]=>
    string(10) "<optional>"
  }
}
Closure Object
(
    [name] => {closure:FILE:8}
    [file] => FILE
    [line] => 8
    [static] => Array
        (
            [q] => 5
        )

    [parameter] => Array
        (
            [$x] => <required>
            [$y] => <optional>
        )

)

object(Closure)#5 (4) {
  ["name"]=>
  string(N) "{closure:FILE:9}"
  ["file"]=>
  string(N) "FILE"
  ["line"]=>
  int(9)
  ["static"]=>
  array(10) {
    ["q"]=>
    int(5)
    ["r"]=>
    &array(1) {
      [0]=>
      int(1)
    }
    ["o"]=>
    object(stdClass)#2 (0) {
    }
    ["n"]=>
    int(3)
    ["t"]=>
    string(4) "text"
    ["u"]=>
    NULL
    ["f"]=>
    float(1.5)
    ["k"]=>
    array(2) {
      [0]=>
      int(1)
      [1]=>
      int(2)
    }
    ["e"]=>
    array(0) {
    }
    ["b"]=>
    bool(true)
  }
}
Closure Object
(
    [name] => {closure:FILE:9}
    [file] => FILE
    [line] => 9
    [static] => Array
        (
            [q] => 5
            [r] => Array
                (
                    [0] => 1
                )

            [o] => stdClass Object
                (
                )

            [n] => 3
            [t] => text
            [u] => 
            [f] => 1.5
            [k] => Array
                (
                    [0] => 1
                    [1] => 2
                )

            [e] => Array
                (
                )

            [b] => 1
        )

)

object(Closure)#6 (4) {
  ["name"]=>
  string(N) "{closure:FILE:10}"
  ["file"]=>
  string(N) "FILE"
  ["line"]=>
  int(10)
  ["static"]=>
  array(1) {
    ["made"]=>
    NULL
  }
}
Closure Object
(
    [name] => {closure:FILE:10}
    [file] => FILE
    [line] => 10
    [static] => Array
        (
            [made] => 
        )

)

object(Closure)#7 (2) {
  ["function"]=>
  string(6) "strlen"
  ["parameter"]=>
  array(1) {
    ["$string"]=>
    string(10) "<required>"
  }
}
Closure Object
(
    [function] => strlen
    [parameter] => Array
        (
            [$string] => <required>
        )

)

object(Closure)#8 (2) {
  ["function"]=>
  string(4) "trim"
  ["parameter"]=>
  array(2) {
    ["$string"]=>
    string(10) "<required>"
    ["$characters"]=>
    string(10) "<optional>"
  }
}
Closure Object
(
    [function] => trim
    [parameter] => Array
        (
            [$string] => <required>
            [$characters] => <optional>
        )

)

object(Closure)#9 (2) {
  ["function"]=>
  string(9) "array_map"
  ["parameter"]=>
  array(3) {
    ["$callback"]=>
    string(10) "<required>"
    ["$array"]=>
    string(10) "<required>"
    ["$arrays"]=>
    string(10) "<optional>"
  }
}
Closure Object
(
    [function] => array_map
    [parameter] => Array
        (
            [$callback] => <required>
            [$array] => <required>
            [$arrays] => <optional>
        )

)

object(Closure)#10 (3) {
  ["function"]=>
  string(9) "App\named"
  ["static"]=>
  array(1) {
    ["calls"]=>
    int(0)
  }
  ["parameter"]=>
  array(2) {
    ["$first"]=>
    string(10) "<required>"
    ["$second"]=>
    string(10) "<optional>"
  }
}
Closure Object
(
    [function] => App\named
    [static] => Array
        (
            [calls] => 0
        )

    [parameter] => Array
        (
            [$first] => <required>
            [$second] => <optional>
        )

)

object(Closure)#12 (3) {
  ["function"]=>
  string(8) "App\A::m"
  ["this"]=>
  object(App\A)#11 (1) {
    ["p"]=>
    int(1)
  }
  ["parameter"]=>
  array(3) {
    ["$x"]=>
    string(10) "<required>"
    ["&$y"]=>
    string(10) "<required>"
    ["$z"]=>
    string(10) "<optional>"
  }
}
Closure Object
(
    [function] => App\A::m
    [this] => App\A Object
        (
            [p] => 1
        )

    [parameter] => Array
        (
            [$x] => <required>
            [&$y] => <required>
            [$z] => <optional>
        )

)

object(Closure)#13 (2) {
  ["function"]=>
  string(8) "App\A::s"
  ["parameter"]=>
  array(1) {
    ["$a"]=>
    string(10) "<optional>"
  }
}
Closure Object
(
    [function] => App\A::s
    [parameter] => Array
        (
            [$a] => <optional>
        )

)

object(Closure)#15 (3) {
  ["function"]=>
  string(12) "App\A::magic"
  ["this"]=>
  object(App\A)#14 (1) {
    ["p"]=>
    int(1)
  }
  ["parameter"]=>
  array(1) {
    ["$arguments"]=>
    string(10) "<optional>"
  }
}
Closure Object
(
    [function] => App\A::magic
    [this] => App\A Object
        (
            [p] => 1
        )

    [parameter] => Array
        (
            [$arguments] => <optional>
        )

)

object(Closure)#16 (2) {
  ["function"]=>
  string(18) "App\A::magicStatic"
  ["parameter"]=>
  array(1) {
    ["$arguments"]=>
    string(10) "<optional>"
  }
}
Closure Object
(
    [function] => App\A::magicStatic
    [parameter] => Array
        (
            [$arguments] => <optional>
        )

)

object(Closure)#17 (3) {
  ["name"]=>
  string(N) "{closure:FILE:14}"
  ["file"]=>
  string(N) "FILE"
  ["line"]=>
  int(14)
}
Closure Object
(
    [name] => {closure:FILE:14}
    [file] => FILE
    [line] => 14
)

object(Closure)#18 (4) {
  ["name"]=>
  string(N) "{closure:FILE:15}"
  ["file"]=>
  string(N) "FILE"
  ["line"]=>
  int(15)
  ["parameter"]=>
  array(1) {
    ["&$x"]=>
    string(10) "<required>"
  }
}
Closure Object
(
    [name] => {closure:FILE:15}
    [file] => FILE
    [line] => 15
    [parameter] => Array
        (
            [&$x] => <required>
        )

)

object(Closure)#20 (4) {
  ["name"]=>
  string(25) "{closure:App\A::make():4}"
  ["file"]=>
  string(N) "FILE"
  ["line"]=>
  int(4)
  ["this"]=>
  object(App\A)#19 (1) {
    ["p"]=>
    int(1)
  }
}
Closure Object
(
    [name] => {closure:App\A::make():4}
    [file] => FILE
    [line] => 4
    [this] => App\A Object
        (
            [p] => 1
        )

)

object(Closure)#21 (3) {
  ["name"]=>
  string(25) "{closure:App\A::make():4}"
  ["file"]=>
  string(N) "FILE"
  ["line"]=>
  int(4)
}
Closure Object
(
    [name] => {closure:App\A::make():4}
    [file] => FILE
    [line] => 4
)

object(Closure)#22 (4) {
  ["name"]=>
  string(25) "{closure:App\A::make():4}"
  ["file"]=>
  string(N) "FILE"
  ["line"]=>
  int(4)
  ["this"]=>
  object(App\A)#19 (1) {
    ["p"]=>
    int(1)
  }
}
Closure Object
(
    [name] => {closure:App\A::make():4}
    [file] => FILE
    [line] => 4
    [this] => App\A Object
        (
            [p] => 1
        )

)

object(Closure)#23 (3) {
  ["function"]=>
  string(8) "App\A::m"
  ["this"]=>
  object(App\A)#19 (1) {
    ["p"]=>
    int(1)
  }
  ["parameter"]=>
  array(3) {
    ["$x"]=>
    string(10) "<required>"
    ["&$y"]=>
    string(10) "<required>"
    ["$z"]=>
    string(10) "<optional>"
  }
}
Closure Object
(
    [function] => App\A::m
    [this] => App\A Object
        (
            [p] => 1
        )

    [parameter] => Array
        (
            [$x] => <required>
            [&$y] => <required>
            [$z] => <optional>
        )

)

object(Closure)#24 (2) {
  ["function"]=>
  string(8) "App\A::s"
  ["parameter"]=>
  array(1) {
    ["$a"]=>
    string(10) "<optional>"
  }
}
Closure Object
(
    [function] => App\A::s
    [parameter] => Array
        (
            [$a] => <optional>
        )

)

object(Closure)#23 (4) {
  ["name"]=>
  string(N) "{closure:FILE:20}"
  ["file"]=>
  string(N) "FILE"
  ["line"]=>
  int(20)
  ["static"]=>
  array(1) {
    ["n"]=>
    int(2)
  }
}
Closure Object
(
    [name] => {closure:FILE:20}
    [file] => FILE
    [line] => 20
    [static] => Array
        (
            [n] => 3
        )

)
Closure Object
(
    [name] => {closure:FILE:20}
    [file] => FILE
    [line] => 20
    [static] => Array
        (
            [n] => 2
        )

)
object(Closure)#22 (4) {
  ["name"]=>
  string(N) "{closure:FILE:23}"
  ["file"]=>
  string(N) "FILE"
  ["line"]=>
  int(23)
  ["static"]=>
  array(1) {
    ["self"]=>
    *RECURSION*
  }
}
object(App\Holder)#21 (2) {
  ["f"]=>
  object(Closure)#20 (4) {
    ["name"]=>
    string(38) "{closure:App\Holder::__construct():24}"
    ["file"]=>
    string(N) "FILE"
    ["line"]=>
    int(24)
    ["this"]=>
    *RECURSION*
  }
  ["g":"App\Holder":private]=>
  object(Closure)#25 (5) {
    ["name"]=>
    string(38) "{closure:App\Holder::__construct():24}"
    ["file"]=>
    string(N) "FILE"
    ["line"]=>
    int(24)
    ["this"]=>
    *RECURSION*
    ["parameter"]=>
    array(1) {
      ["$x"]=>
      string(10) "<required>"
    }
  }
}
App\Holder Object
(
    [f] => Closure Object
        (
            [name] => {closure:App\Holder::__construct():24}
            [file] => FILE
            [line] => 24
            [this] => App\Holder Object
 *RECURSION*
        )

    [g:App\Holder:private] => Closure Object
        (
            [name] => {closure:App\Holder::__construct():24}
            [file] => FILE
            [line] => 24
            [this] => App\Holder Object
 *RECURSION*
            [parameter] => Array
                (
                    [$x] => <required>
                )

        )

)
\Closure::__set_state(array(
))
{}
bool(false)
bool(true)
int(1)
object(Closure)#31 (4) {
  ["name"]=>
  string(N) "{closure:FILE:27}"
  ["file"]=>
  string(N) "FILE"
  ["line"]=>
  int(27)
  ["this"]=>
  object(App\A)#30 (1) {
    ["p"]=>
    int(1)
  }
}
object(Closure)#32 (3) {
  ["name"]=>
  string(N) "{closure:FILE:28}"
  ["file"]=>
  string(N) "FILE"
  ["line"]=>
  int(28)
}
Array
(
    [0] => Closure Object
        (
            [function] => strlen
            [parameter] => Array
                (
                    [$string] => <required>
                )

        )

)
array(1) {
  [0]=>
  array(1) {
    [0]=>
    object(Closure)#3 (4) {
      ["name"]=>
      string(N) "{closure:FILE:7}"
      ["file"]=>
      string(N) "FILE"
      ["line"]=>
      int(7)
      ["parameter"]=>
      array(4) {
        ["$a"]=>
        string(10) "<required>"
        ["&$b"]=>
        string(10) "<required>"
        ["$c"]=>
        string(10) "<optional>"
        ["$d"]=>
        string(10) "<optional>"
      }
    }
  }
}
