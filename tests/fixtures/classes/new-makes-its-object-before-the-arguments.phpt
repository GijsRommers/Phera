--TEST--
An object is made before the arguments of its constructor, which its id shows
--FILE--
<?php
// `new` makes its object before it works out the arguments, so an object made
// or freed by an argument has the later id, whatever the argument is.
class In { public function __construct(public $v) {} }
class Bare { public $x = 1; }
class Out { public function __construct(public $x, public $y = null) {} }
class Wide { public $p = 'p'; public function __construct(public $a, public $b = 2, public $c = 3, public $d = 4) {} }
class Body { public $sum; public function __construct($x, $y = 0) { $this->sum = is_object($x) ? spl_object_id($x) : $x; } }
class Typed { public function __construct(public int $n, public ?In $in = null) {} }
class Picky { public function __construct(public $v) { if ($v === 7) { throw new Exception("no $v"); } } }
class Forgets { public function __construct($x) {} }

class Maker {
    public $h = 'h';
    public $o;
    public function literal($n) { $l = []; for ($i = 0; $i < $n; $i++) { $l[] = new Out(new In('l')); } return $l; }
    public function property($n) { $l = []; for ($i = 0; $i < $n; $i++) { $l[] = new Out(new In($this->h)); } return $l; }
    public function register($n) { $l = []; $r = 1; for ($i = 0; $i < $n; $i++) { $l[] = new Out(new In($r)); } return $l; }
    public function second($n) { $l = []; for ($i = 0; $i < $n; $i++) { $l[] = new Out($this->h, new In('l')); } return $l; }
    public function both($n) { $l = []; for ($i = 0; $i < $n; $i++) { $l[] = new Out(new In(1), new In($i)); } return $l; }
    public function bare($n) { $l = []; for ($i = 0; $i < $n; $i++) { $l[] = new Out(new Bare); } return $l; }
    public function deep($n) { $l = []; for ($i = 0; $i < $n; $i++) { $l[] = new Out(new Out(new In('l')), new In(2)); } return $l; }
    public function wide($n) { $l = []; for ($i = 0; $i < $n; $i++) { $l[] = new Wide('a', new In('b'), new Wide(new In('c'))); } return $l; }
    public function body($n) { $l = []; for ($i = 0; $i < $n; $i++) { $l[] = new Body(new In('l')); } return $l; }
    public function innerBody($n) { $l = []; for ($i = 0; $i < $n; $i++) { $l[] = new Out(new Body(1), 'y'); } return $l; }
    public function typed($n) { $l = []; for ($i = 0; $i < $n; $i++) { $l[] = new Typed($i, new In('t')); } return $l; }
    public function local($n) { $l = []; for ($i = 0; $i < $n; $i++) { $o = new Out(new In('l')); $l[] = $o; } return $l; }
    public function dropped($n) { $l = []; for ($i = 0; $i < $n; $i++) { $o = new Out(new In('l')); } $l[] = $o; $l[] = new Out(1); return $l; }
    public function forgotten($n) { $l = []; for ($i = 0; $i < $n; $i++) { $l[] = new Forgets(new In('l')); $l[] = new In('after'); } return $l; }
    public function freed($n) { $l = []; for ($i = 0; $i < $n; $i++) { $a = new In($i); $l[] = new Out($a = 1, $i); $l[] = new In('after'); } return $l; }
    public function freedProperty($n) { $l = []; for ($i = 0; $i < $n; $i++) { $this->o = new In($i); $l[] = new Out($this->o = 'gone', $i); $l[] = new In('after'); } return $l; }
}

function ids($value): string {
    if (!is_object($value)) { return is_array($value) ? '[' . implode(' ', array_map('ids', $value)) . ']' : var_export($value, true); }
    $inside = array_map('ids', array_values(get_object_vars($value)));
    return $value::class . '#' . spl_object_id($value) . ($inside ? '(' . implode(',', $inside) . ')' : '');
}

foreach (['literal', 'property', 'register', 'second', 'both', 'bare', 'deep', 'wide', 'body', 'innerBody', 'typed', 'local', 'dropped', 'forgotten', 'freed', 'freedProperty'] as $name) {
    foreach ([2, 40] as $rounds) {
        $made = (new Maker)->$name($rounds);
        echo $name, ' ', $rounds, ': ', ids(array_slice($made, 0, 2)), ' .. ', ids(array_slice($made, -2)), "\n";
        $made = null;
    }
}

function throwing(int $rounds, int $bad): string {
    $made = [];
    $text = '';
    for ($i = 0; $i < $rounds; $i++) {
        try {
            $made[] = new Out(new Picky($i === $bad ? 7 : 'fine'), new In('l'));
        } catch (Exception $error) {
            $text .= $error->getMessage() . ' ';
            $error = null;
        }
        if ($i > $rounds - 3) { $made[] = new In('last'); }
    }
    return $text . ids(array_slice($made, -3));
}
function mistyped(int $rounds, int $bad): string {
    $made = [];
    $text = '';
    $value = 1;
    for ($i = 0; $i < $rounds; $i++) {
        if ($i === $bad) { $value = 'x'; }
        try {
            $made[] = new Out(new In('l'), new Typed($value, new In('t')));
        } catch (TypeError $error) {
            $text .= 'TypeError ';
            $error = null;
            $value = 1;
        }
    }
    $made[] = new In('last');
    return $text . preg_replace('/#\d+/', '', ids(array_slice($made, -2)));
}
echo 'throwing: ', throwing(40, 37), "\n";
foreach ([0, 1, 37, 38, 39] as $bad) { echo "throwing $bad: ", preg_replace('/#\d+/', '', throwing(40, $bad)), "\n"; }
foreach ([0, 1, 37, 38, 39] as $bad) { echo "mistyped $bad: ", mistyped(40, $bad), "\n"; }
?>
--EXPECT--
literal 2: [Out#2(In#3('l'),NULL) Out#4(In#5('l'),NULL)] .. [Out#2(In#3('l'),NULL) Out#4(In#5('l'),NULL)]
literal 40: [Out#5(In#2('l'),NULL) Out#3(In#1('l'),NULL)] .. [Out#78(In#79('l'),NULL) Out#80(In#81('l'),NULL)]
property 2: [Out#81(In#78('h'),NULL) Out#79(In#76('h'),NULL)] .. [Out#81(In#78('h'),NULL) Out#79(In#76('h'),NULL)]
property 40: [Out#76(In#81('h'),NULL) Out#78(In#80('h'),NULL)] .. [Out#1(In#5('h'),NULL) Out#2(In#4('h'),NULL)]
register 2: [Out#4(In#1(1),NULL) Out#5(In#7(1),NULL)] .. [Out#4(In#1(1),NULL) Out#5(In#7(1),NULL)]
register 40: [Out#7(In#4(1),NULL) Out#1(In#2(1),NULL)] .. [Out#80(In#76(1),NULL) Out#81(In#79(1),NULL)]
second 2: [Out#79('h',In#80('l')) Out#76('h',In#74('l'))] .. [Out#79('h',In#80('l')) Out#76('h',In#74('l'))]
second 40: [Out#74('h',In#79('l')) Out#80('h',In#81('l'))] .. [Out#2('h',In#7('l')) Out#4('h',In#5('l'))]
both 2: [Out#5(In#2(1),In#7(0)) Out#9(In#1(1),In#11(1))] .. [Out#5(In#2(1),In#7(0)) Out#9(In#1(1),In#11(1))]
both 40: [Out#11(In#1(1),In#5(0)) Out#7(In#2(1),In#4(1))] .. [Out#116(In#117(1),In#118(38)) Out#119(In#120(1),In#121(39))]
bare 2: [Out#121(Bare#120(1),NULL) Out#116(Bare#118(1),NULL)] .. [Out#121(Bare#120(1),NULL) Out#116(Bare#118(1),NULL)]
bare 40: [Out#118(Bare#121(1),NULL) Out#120(Bare#119(1),NULL)] .. [Out#49(Bare#45(1),NULL) Out#47(Bare#38(1),NULL)]
deep 2: [Out#38(Out#49(In#45('l'),NULL),In#40(2)) Out#42(Out#53(In#44('l'),NULL),In#55(2))] .. [Out#38(Out#49(In#45('l'),NULL),In#40(2)) Out#42(Out#53(In#44('l'),NULL),In#55(2))]
deep 40: [Out#55(Out#53(In#44('l'),NULL),In#38(2)) Out#40(Out#49(In#45('l'),NULL),In#47(2))] .. [Out#154(Out#155(In#156('l'),NULL),In#157(2)) Out#158(Out#159(In#160('l'),NULL),In#161(2))]
wide 2: [Wide#161('p','a',In#159('b'),Wide#160('p',In#154('c'),2,3,4),4) Wide#157('p','a',In#155('b'),Wide#156('p',In#150('c'),2,3,4),4)] .. [Wide#161('p','a',In#159('b'),Wide#160('p',In#154('c'),2,3,4),4) Wide#157('p','a',In#155('b'),Wide#156('p',In#150('c'),2,3,4),4)]
wide 40: [Wide#156('p','a',In#150('b'),Wide#155('p',In#161('c'),2,3,4),4) Wide#160('p','a',In#154('b'),Wide#159('p',In#158('c'),2,3,4),4)] .. [Wide#47('p','a',In#49('b'),Wide#45('p',In#55('c'),2,3,4),4) Wide#38('p','a',In#53('b'),Wide#44('p',In#42('c'),2,3,4),4)]
body 2: [Body#44(42) Body#42(53)] .. [Body#44(42) Body#42(53)]
body 40: [Body#44(38) Body#38(53)] .. [Body#76(87) Body#87(84)]
innerBody 2: [Out#76(Body#75(1),'y') Out#80(Body#79(1),'y')] .. [Out#76(Body#75(1),'y') Out#80(Body#79(1),'y')]
innerBody 40: [Out#79(Body#76(1),'y') Out#75(Body#87(1),'y')] .. [Out#121(Body#114(1),'y') Out#118(Body#39(1),'y')]
typed 2: [Typed#39(0,In#121('t')) Typed#114(1,In#117('t'))] .. [Typed#39(0,In#121('t')) Typed#114(1,In#117('t'))]
typed 40: [Typed#117(0,In#39('t')) Typed#121(1,In#118('t'))] .. [Typed#87(38,In#79('t')) Typed#76(39,In#80('t'))]
local 2: [Out#80(In#87('l'),NULL) Out#79(In#66('l'),NULL)] .. [Out#80(In#87('l'),NULL) Out#79(In#66('l'),NULL)]
local 40: [Out#66(In#80('l'),NULL) Out#87(In#76('l'),NULL)] .. [Out#118(In#117('l'),NULL) Out#39(In#114('l'),NULL)]
dropped 2: [Out#117(In#113('l'),NULL) Out#114(1,NULL)] .. [Out#117(In#113('l'),NULL) Out#114(1,NULL)]
dropped 40: [Out#39(In#118('l'),NULL) Out#117(1,NULL)] .. [Out#39(In#118('l'),NULL) Out#117(1,NULL)]
forgotten 2: [Forgets#39 In#118('after')] .. [Forgets#114 In#113('after')]
forgotten 40: [Forgets#114 In#118('after')] .. [Forgets#80 In#79('after')]
freed 2: [Out#66(1,0) In#80('after')] .. [Out#87(1,1) In#76('after')]
freed 40: [Out#80(1,0) In#87('after')] .. [Out#113(1,39) In#114('after')]
freedProperty 2: [Out#39('gone',0) In#113('after')] .. [Out#121('gone',1) In#118('after')]
freedProperty 40: [Out#113('gone',0) In#121('after')] .. [Out#76('gone',39) In#80('after')]
throwing: no 7 [In#17('last') Out#7(Picky#9('fine'),In#1('l')) In#13('last')]
throwing 0: no 7 [In('last') Out(Picky('fine'),In('l')) In('last')]
throwing 1: no 7 [In('last') Out(Picky('fine'),In('l')) In('last')]
throwing 37: no 7 [In('last') Out(Picky('fine'),In('l')) In('last')]
throwing 38: no 7 [In('last') Out(Picky('fine'),In('l')) In('last')]
throwing 39: no 7 [Out(Picky('fine'),In('l')) In('last') In('last')]
mistyped 0: TypeError [Out(In('l'),Typed(1,In('t'))) In('last')]
mistyped 1: TypeError [Out(In('l'),Typed(1,In('t'))) In('last')]
mistyped 37: TypeError [Out(In('l'),Typed(1,In('t'))) In('last')]
mistyped 38: TypeError [Out(In('l'),Typed(1,In('t'))) In('last')]
mistyped 39: TypeError [Out(In('l'),Typed(1,In('t'))) In('last')]
