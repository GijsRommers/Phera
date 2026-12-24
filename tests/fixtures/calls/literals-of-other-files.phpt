--TEST--
A literal of any kind keeps its value when Tier 2 takes it to a function of another file or back
--FILE--
<?php
// Every function below is one loop that runs in Tier 2 as a whole, and every file has its own numbers for its literals.
$other = ['main literal one', 'main literal two', 'main literal three', 'main literal four', 0.125, 'main literal five'];
require __DIR__ . '/literals-of-other-files/shapes.inc';
require __DIR__ . '/literals-of-other-files/middle.inc';
eval('class Evaluated { public $kept;
    function text($k) { $own = "eval own"; if ($k < 0) { return $own; } return "eval text"; }
    function same($value, $k) { $own = "eval own"; if ($k < 0) { return $own; } $this->kept = $value; return $value; }
    static function make() { $x = 1; if ($x > 3) { return "eval never"; } return "eval made"; } }');

class Back { function called($value, $k) { $own = 'main back'; if ($value === $own) { return 0; } return 'main called'; } }
function returns_text($o, $m, $e, $b, $n) { $r = 'main none'; for ($i = 0; $i < $n; $i++) { $r = $o->text($i); } return $r; }
function returns_float($o, $m, $e, $b, $n) { $r = 'main none'; for ($i = 0; $i < $n; $i++) { $r = $o->number($i); } return $r; }
function returns_big($o, $m, $e, $b, $n) { $r = 'main none'; for ($i = 0; $i < $n; $i++) { $r = $o->big($i); } return $r; }
function returns_table($o, $m, $e, $b, $n) { $r = 'main none'; for ($i = 0; $i < $n; $i++) { $r = $o->table($i); } return $r; }
function returns_getter($o, $m, $e, $b, $n) { $r = 'main none'; for ($i = 0; $i < $n; $i++) { $r = $o->getter(); } return $r; }
function returns_nothing($o, $m, $e, $b, $n) { $r = 'main none'; for ($i = 0; $i < $n; $i++) { $r = $o->nothing(); } return $r; }
function returns_static($o, $m, $e, $b, $n) { $r = 'main none'; for ($i = 0; $i < $n; $i++) { $r = Shape::make(); } return $r; }
function returns_leaf($o, $m, $e, $b, $n) { $r = 'main none'; for ($i = 0; $i < $n; $i++) { $r = Shape::leaf(); } return $r; }
function returns_values($o, $m, $e, $b, $n) { $r = 'main none'; for ($i = 0; $i < $n; $i++) { $r = Shape::values(); } return $r; }
function returns_inherited($o, $m, $e, $b, $n) { $r = 'main none'; for ($i = 0; $i < $n; $i++) { $r = $m->text($i); } return $r; }
function returns_inherited_static($o, $m, $e, $b, $n) { $r = 'main none'; for ($i = 0; $i < $n; $i++) { $r = Middle::make(); } return $r; }
function returns_trait($o, $m, $e, $b, $n) { $r = 'main none'; for ($i = 0; $i < $n; $i++) { $r = $m->traitLabel($i); } return $r; }
function returns_trait_static($o, $m, $e, $b, $n) { $r = 'main none'; for ($i = 0; $i < $n; $i++) { $r = Middle::traitStatic(); } return $r; }
function returns_eval($o, $m, $e, $b, $n) { $r = 'main none'; for ($i = 0; $i < $n; $i++) { $r = $e->text($i); } return $r; }
function returns_eval_static($o, $m, $e, $b, $n) { $r = 'main none'; for ($i = 0; $i < $n; $i++) { $r = Evaluated::make(); } return $r; }
function passes_text($o, $m, $e, $b, $n) { $r = 'main none'; for ($i = 0; $i < $n; $i++) { $r = $o->same('main same', $i); } return $r; }
function passes_typed($o, $m, $e, $b, $n) { $r = 'main none'; for ($i = 0; $i < $n; $i++) { $r = $o->typed('main typed', $i); } return $r; }
function passes_float($o, $m, $e, $b, $n) { $r = 'main none'; for ($i = 0; $i < $n; $i++) { $r = $o->same(3.5, $i); } return $r; }
function passes_big($o, $m, $e, $b, $n) { $r = 'main none'; for ($i = 0; $i < $n; $i++) { $r = $o->same(9007199254740995, $i); } return $r; }
function passes_table($o, $m, $e, $b, $n) { $r = 'main none'; for ($i = 0; $i < $n; $i++) { $r = $o->same(['main', ['array', 4.5]], $i); } return $r; }
function passes_joined($o, $m, $e, $b, $n) { $r = 'main none'; for ($i = 0; $i < $n; $i++) { $r = $o->joined('main joined'); } return $r; }
function passes_put($o, $m, $e, $b, $n) { $r = 'main none'; for ($i = 0; $i < $n; $i++) { $r = $o->put('main put'); } return $r; }
function passes_trait($o, $m, $e, $b, $n) { $r = 'main none'; for ($i = 0; $i < $n; $i++) { $r = $m->traitKeep('main trait'); } return $r; }
function passes_eval($o, $m, $e, $b, $n) { $r = 'main none'; for ($i = 0; $i < $n; $i++) { $r = $e->same('main eval', $i); } return $r; }
function passes_default($o, $m, $e, $b, $n) { $r = 'main none'; for ($i = 0; $i < $n; $i++) { $r = $o->optional($i); } return $r; }
function passes_variable($o, $m, $e, $b, $n) { $r = 'main none'; $t = 'main variable'; for ($i = 0; $i < $n; $i++) { $r = $o->same($t, $i); } return $r; }
function nested_pass($o, $m, $e, $b, $n) { $r = 'main none'; for ($i = 0; $i < $n; $i++) { $r = $m->pass('main passed on', $i); } return $r; }
function nested_answer($o, $m, $e, $b, $n) { $r = 'main none'; for ($i = 0; $i < $n; $i++) { $r = $m->answer($i); } return $r; }
function nested_both($o, $m, $e, $b, $n) { $r = 'main none'; for ($i = 0; $i < $n; $i++) { $r = $m->both($i); } return $r; }
function nested_three($o, $m, $e, $b, $n) { $r = 'main none'; for ($i = 0; $i < $n; $i++) { $r = $m->three('main three', $i); } return $r; }
function nested_static($o, $m, $e, $b, $n) { $r = 'main none'; for ($i = 0; $i < $n; $i++) { $r = Middle::chain(); } return $r; }
function nested_straight($o, $m, $e, $b, $n) { $r = 'main none'; for ($i = 0; $i < $n; $i++) { $r = Middle::straight(); } return $r; }
function nested_build($o, $m, $e, $b, $n) { $r = 'main none'; for ($i = 0; $i < $n; $i++) { $r = $m->build($i); } return $r; }
function nested_back($o, $m, $e, $b, $n) { $r = 'main none'; for ($i = 0; $i < $n; $i++) { $r = $m->back($b, $i); } return $r; }
function leaves($o, $m, $e, $b, $n) { $r = 'main none'; for ($i = 0; $i < $n; $i++) { $r = $o->leaves('main left', $i); } return $r; }
function warns($o, $m, $e, $b, $n) { $r = 'main none'; for ($i = 0; $i < $n; $i++) { $r = $o->warns('main warned', $i); } return $r; }
function fails($o, $m, $e, $b, $n) { $r = 'main none'; for ($i = 0; $i < $n; $i++) { $r = $o->fails('main failed', $i); } return $r; }
function compares($o, $m, $e, $b, $n) { $same = 0; for ($i = 0; $i < $n; $i++) { $r = $o->text($i); if ($r === 'shape text') { $same++; } } return $same; }
function joins($o, $m, $e, $b, $n) { $r = 'main none'; for ($i = 0; $i < $n; $i++) { $r = $o->text($i); $r = $r . ' and main'; } return $r; }
function keeps($o, $m, $e, $b, $n) { for ($i = 0; $i < $n; $i++) { $k = $o->keep('main kept'); } return $o->name; }
function adds($o, $m, $e, $b, $n) { for ($i = 0; $i < $n; $i++) { $k = $o->add('main added'); } return [$o->list[0], $o->list[$n - 1]]; }
function sets_property($o, $m, $e, $b, $n) { for ($i = 0; $i < $n; $i++) { $e->kept = $o->text($i); } return $e->kept; }
function sets_element($o, $m, $e, $b, $n) { $list = ['main first', 'main second']; for ($i = 0; $i < $n; $i++) { $r = $o->text($i); $list[1] = $r; } return $list; }
function creates($o, $m, $e, $b, $n) { $r = 'main none'; for ($i = 0; $i < $n; $i++) { $r = new Shape('main name'); } return $r->name; }
function creates_default($o, $m, $e, $b, $n) { $r = 'main none'; for ($i = 0; $i < $n; $i++) { $r = new Shape(); } return $r->name; }
function creates_promoted($o, $m, $e, $b, $n) { $r = 'main none'; for ($i = 0; $i < $n; $i++) { $r = new Promoted('main first'); } return $r; }
function creates_all($o, $m, $e, $b, $n) { $r = 'main none'; for ($i = 0; $i < $n; $i++) { $r = new Promoted('main first', 'main second', ['main third']); } return $r; }

set_error_handler(function ($type, $message) { echo $message, ' in ', debug_backtrace()[1]['function'], "\n"; return true; });
$b = new Back;
foreach (['returns_text', 'returns_float', 'returns_big', 'returns_table', 'returns_getter', 'returns_nothing', 'returns_static', 'returns_leaf', 'returns_values', 'returns_inherited', 'returns_inherited_static', 'returns_trait', 'returns_trait_static', 'returns_eval', 'returns_eval_static', 'passes_text', 'passes_typed', 'passes_float', 'passes_big', 'passes_table', 'passes_joined', 'passes_put', 'passes_trait', 'passes_eval', 'passes_default', 'passes_variable', 'nested_pass', 'nested_answer', 'nested_both', 'nested_three', 'nested_static', 'nested_straight', 'nested_build', 'nested_back', 'leaves', 'warns', 'fails',
    'compares', 'joins', 'keeps', 'adds', 'sets_property', 'sets_element', 'creates', 'creates_default', 'creates_promoted', 'creates_all'] as $f) {
    $o = new Shape('main shape'); $m = new Middle($o); $e = new Evaluated; $seen = [];
    foreach ([1, 300, 400] as $n) {
        try { $seen[] = json_encode($f($o, $m, $e, $b, $n), JSON_PRESERVE_ZERO_FRACTION); }
        catch (RuntimeException $x) { $seen[] = $x->getMessage(); foreach ($x->getTrace() as $at) { $seen[] = $at['function'] . ' ' . json_encode(array_filter($at['args'] ?? [], 'is_scalar')); } }
    }
    echo $f, ': ', implode(' | ', array_unique($seen)), "\n";
}
--EXPECT--
returns_text: "shape text"
returns_float: 6.75
returns_big: 9007199254740993
returns_table: ["shape",["table",2.5]]
returns_getter: "shape getter"
returns_nothing: null
returns_static: "shape made"
returns_leaf: "shape leaf"
returns_values: {"shape":"values"}
returns_inherited: "shape text"
returns_inherited_static: "shape made"
returns_trait: "trait label"
returns_trait_static: "trait static"
returns_eval: "eval text"
returns_eval_static: "eval made"
passes_text: "main same"
passes_typed: "main typed"
passes_float: 3.5
passes_big: 9007199254740995
passes_table: ["main",["array",4.5]]
passes_joined: "shape joined main joined"
passes_put: ["shape first","main put"]
passes_trait: "main trait"
passes_eval: "main eval"
passes_default: "shape optional"
passes_variable: "main variable"
nested_pass: "main passed on"
nested_answer: "shape text"
nested_both: "middle sent"
nested_three: "shape joined main threeshape joined middle joinedmiddle end"
nested_static: "shape mademiddle static"
nested_straight: "shape made"
nested_build: ["middle first","promoted default","middle name"]
nested_back: "main called"
leaves: "main left"
Undefined array key 7 in warns
warns: "shape warns"
fails: "shape failing" | main failed and shape failing | thrower ["main failed","shape failing"] | fails ["main failed",390] | fails {"4":400}
compares: 1 | 300 | 400
joins: "shape text and main"
keeps: "main kept"
adds: ["main added","main added"]
sets_property: "shape text"
sets_element: ["main first","shape text"]
creates: "main name"
creates_default: "shape unnamed"
creates_promoted: {"first":"main first","second":"promoted default","third":["promoted"]}
creates_all: {"first":"main first","second":"main second","third":["main third"]}
