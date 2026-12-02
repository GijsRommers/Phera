--TEST--
debug_backtrace() with every option and limit, from functions, methods, closures, callbacks and generators
--FILE--
<?php
function frames(array $trace) {
    foreach ($trace as $i => $frame) {
        $parts = [];
        foreach ($frame as $key => $value) {
            $parts[] = $key . '=' . match (true) {
                is_object($value) => 'object(' . get_class($value) . ')',
                is_array($value) => 'array(' . count($value) . ')',
                $key === 'file' => basename($value),
                default => var_export($value, true),
            };
        }
        echo "  #$i ", implode(' ', $parts), "\n";
    }
}
function each_option(string $where) {
    foreach ([0, DEBUG_BACKTRACE_PROVIDE_OBJECT, DEBUG_BACKTRACE_IGNORE_ARGS, DEBUG_BACKTRACE_PROVIDE_OBJECT | DEBUG_BACKTRACE_IGNORE_ARGS] as $options) {
        foreach ([0, 1, 2, 3, 100] as $limit) {
            echo "$where options=$options limit=$limit\n";
            frames(debug_backtrace($options, $limit));
        }
    }
}
class Base { function inherited($x) { each_option('inherited'); } }
class Child extends Base {
    function method($a, $b = 2) { each_option('method'); $this->inherited([1]); }
    static function stat(...$rest) { each_option('static'); }
    function viaClosure() { $f = function ($z) { each_option('closure'); }; $f('z'); (fn() => each_option('arrow'))(); }
    function __call($name, $args) { each_option("magic $name"); }
}
each_option('top');
function plain($v) { each_option('function'); }
plain('v');
$c = new Child; $c->method('a'); Child::stat(1, 2, 3); $c->viaClosure(); $c->missing(1);
array_map(function ($x) { frames(debug_backtrace(DEBUG_BACKTRACE_IGNORE_ARGS, 2)); }, [1]);
$arr = [2, 1]; usort($arr, function ($a, $b) { frames(debug_backtrace(0, 3)); return $a <=> $b; });
function once($cb) { $trace = debug_backtrace(DEBUG_BACKTRACE_IGNORE_ARGS, 2); return [$trace[0]['function'] ?? null, $trace[1]['class'] ?? null, $trace[1]['function'] ?? null, $trace[1]['type'] ?? null, isset($trace[1]['object'])]; }
class Svc { function run() { return once(fn() => 1); } static function srun() { return once(1); } }
var_dump((new Svc)->run(), Svc::srun(), once(1));
function gen() { yield debug_backtrace(DEBUG_BACKTRACE_IGNORE_ARGS, 2); }
foreach (gen() as $t) frames($t);
try { debug_backtrace(0, -1); echo "negative ok\n"; frames(debug_backtrace(0, -1)); } catch (Throwable $e) { echo get_class($e), "\n"; }
class Ctl2 { function go() { frames(debug_backtrace(DEBUG_BACKTRACE_IGNORE_ARGS, 1)); } }
(new Ctl2)->go();
--EXPECTF--
top options=0 limit=0
  #0 file=backtrace-options.php line=31 function='each_option' args=array(1)
top options=0 limit=1
  #0 file=backtrace-options.php line=31 function='each_option' args=array(1)
top options=0 limit=2
  #0 file=backtrace-options.php line=31 function='each_option' args=array(1)
top options=0 limit=3
  #0 file=backtrace-options.php line=31 function='each_option' args=array(1)
top options=0 limit=100
  #0 file=backtrace-options.php line=31 function='each_option' args=array(1)
top options=1 limit=0
  #0 file=backtrace-options.php line=31 function='each_option' args=array(1)
top options=1 limit=1
  #0 file=backtrace-options.php line=31 function='each_option' args=array(1)
top options=1 limit=2
  #0 file=backtrace-options.php line=31 function='each_option' args=array(1)
top options=1 limit=3
  #0 file=backtrace-options.php line=31 function='each_option' args=array(1)
top options=1 limit=100
  #0 file=backtrace-options.php line=31 function='each_option' args=array(1)
top options=2 limit=0
  #0 file=backtrace-options.php line=31 function='each_option'
top options=2 limit=1
  #0 file=backtrace-options.php line=31 function='each_option'
top options=2 limit=2
  #0 file=backtrace-options.php line=31 function='each_option'
top options=2 limit=3
  #0 file=backtrace-options.php line=31 function='each_option'
top options=2 limit=100
  #0 file=backtrace-options.php line=31 function='each_option'
top options=3 limit=0
  #0 file=backtrace-options.php line=31 function='each_option'
top options=3 limit=1
  #0 file=backtrace-options.php line=31 function='each_option'
top options=3 limit=2
  #0 file=backtrace-options.php line=31 function='each_option'
top options=3 limit=3
  #0 file=backtrace-options.php line=31 function='each_option'
top options=3 limit=100
  #0 file=backtrace-options.php line=31 function='each_option'
function options=0 limit=0
  #0 file=backtrace-options.php line=32 function='each_option' args=array(1)
  #1 file=backtrace-options.php line=33 function='plain' args=array(1)
function options=0 limit=1
  #0 file=backtrace-options.php line=32 function='each_option' args=array(1)
function options=0 limit=2
  #0 file=backtrace-options.php line=32 function='each_option' args=array(1)
  #1 file=backtrace-options.php line=33 function='plain' args=array(1)
function options=0 limit=3
  #0 file=backtrace-options.php line=32 function='each_option' args=array(1)
  #1 file=backtrace-options.php line=33 function='plain' args=array(1)
function options=0 limit=100
  #0 file=backtrace-options.php line=32 function='each_option' args=array(1)
  #1 file=backtrace-options.php line=33 function='plain' args=array(1)
function options=1 limit=0
  #0 file=backtrace-options.php line=32 function='each_option' args=array(1)
  #1 file=backtrace-options.php line=33 function='plain' args=array(1)
function options=1 limit=1
  #0 file=backtrace-options.php line=32 function='each_option' args=array(1)
function options=1 limit=2
  #0 file=backtrace-options.php line=32 function='each_option' args=array(1)
  #1 file=backtrace-options.php line=33 function='plain' args=array(1)
function options=1 limit=3
  #0 file=backtrace-options.php line=32 function='each_option' args=array(1)
  #1 file=backtrace-options.php line=33 function='plain' args=array(1)
function options=1 limit=100
  #0 file=backtrace-options.php line=32 function='each_option' args=array(1)
  #1 file=backtrace-options.php line=33 function='plain' args=array(1)
function options=2 limit=0
  #0 file=backtrace-options.php line=32 function='each_option'
  #1 file=backtrace-options.php line=33 function='plain'
function options=2 limit=1
  #0 file=backtrace-options.php line=32 function='each_option'
function options=2 limit=2
  #0 file=backtrace-options.php line=32 function='each_option'
  #1 file=backtrace-options.php line=33 function='plain'
function options=2 limit=3
  #0 file=backtrace-options.php line=32 function='each_option'
  #1 file=backtrace-options.php line=33 function='plain'
function options=2 limit=100
  #0 file=backtrace-options.php line=32 function='each_option'
  #1 file=backtrace-options.php line=33 function='plain'
function options=3 limit=0
  #0 file=backtrace-options.php line=32 function='each_option'
  #1 file=backtrace-options.php line=33 function='plain'
function options=3 limit=1
  #0 file=backtrace-options.php line=32 function='each_option'
function options=3 limit=2
  #0 file=backtrace-options.php line=32 function='each_option'
  #1 file=backtrace-options.php line=33 function='plain'
function options=3 limit=3
  #0 file=backtrace-options.php line=32 function='each_option'
  #1 file=backtrace-options.php line=33 function='plain'
function options=3 limit=100
  #0 file=backtrace-options.php line=32 function='each_option'
  #1 file=backtrace-options.php line=33 function='plain'
method options=0 limit=0
  #0 file=backtrace-options.php line=26 function='each_option' args=array(1)
  #1 file=backtrace-options.php line=34 function='method' class='Child' type='->' args=array(1)
method options=0 limit=1
  #0 file=backtrace-options.php line=26 function='each_option' args=array(1)
method options=0 limit=2
  #0 file=backtrace-options.php line=26 function='each_option' args=array(1)
  #1 file=backtrace-options.php line=34 function='method' class='Child' type='->' args=array(1)
method options=0 limit=3
  #0 file=backtrace-options.php line=26 function='each_option' args=array(1)
  #1 file=backtrace-options.php line=34 function='method' class='Child' type='->' args=array(1)
method options=0 limit=100
  #0 file=backtrace-options.php line=26 function='each_option' args=array(1)
  #1 file=backtrace-options.php line=34 function='method' class='Child' type='->' args=array(1)
method options=1 limit=0
  #0 file=backtrace-options.php line=26 function='each_option' args=array(1)
  #1 file=backtrace-options.php line=34 function='method' class='Child' object=object(Child) type='->' args=array(1)
method options=1 limit=1
  #0 file=backtrace-options.php line=26 function='each_option' args=array(1)
method options=1 limit=2
  #0 file=backtrace-options.php line=26 function='each_option' args=array(1)
  #1 file=backtrace-options.php line=34 function='method' class='Child' object=object(Child) type='->' args=array(1)
method options=1 limit=3
  #0 file=backtrace-options.php line=26 function='each_option' args=array(1)
  #1 file=backtrace-options.php line=34 function='method' class='Child' object=object(Child) type='->' args=array(1)
method options=1 limit=100
  #0 file=backtrace-options.php line=26 function='each_option' args=array(1)
  #1 file=backtrace-options.php line=34 function='method' class='Child' object=object(Child) type='->' args=array(1)
method options=2 limit=0
  #0 file=backtrace-options.php line=26 function='each_option'
  #1 file=backtrace-options.php line=34 function='method' class='Child' type='->'
method options=2 limit=1
  #0 file=backtrace-options.php line=26 function='each_option'
method options=2 limit=2
  #0 file=backtrace-options.php line=26 function='each_option'
  #1 file=backtrace-options.php line=34 function='method' class='Child' type='->'
method options=2 limit=3
  #0 file=backtrace-options.php line=26 function='each_option'
  #1 file=backtrace-options.php line=34 function='method' class='Child' type='->'
method options=2 limit=100
  #0 file=backtrace-options.php line=26 function='each_option'
  #1 file=backtrace-options.php line=34 function='method' class='Child' type='->'
method options=3 limit=0
  #0 file=backtrace-options.php line=26 function='each_option'
  #1 file=backtrace-options.php line=34 function='method' class='Child' object=object(Child) type='->'
method options=3 limit=1
  #0 file=backtrace-options.php line=26 function='each_option'
method options=3 limit=2
  #0 file=backtrace-options.php line=26 function='each_option'
  #1 file=backtrace-options.php line=34 function='method' class='Child' object=object(Child) type='->'
method options=3 limit=3
  #0 file=backtrace-options.php line=26 function='each_option'
  #1 file=backtrace-options.php line=34 function='method' class='Child' object=object(Child) type='->'
method options=3 limit=100
  #0 file=backtrace-options.php line=26 function='each_option'
  #1 file=backtrace-options.php line=34 function='method' class='Child' object=object(Child) type='->'
inherited options=0 limit=0
  #0 file=backtrace-options.php line=24 function='each_option' args=array(1)
  #1 file=backtrace-options.php line=26 function='inherited' class='Base' type='->' args=array(1)
  #2 file=backtrace-options.php line=34 function='method' class='Child' type='->' args=array(1)
inherited options=0 limit=1
  #0 file=backtrace-options.php line=24 function='each_option' args=array(1)
inherited options=0 limit=2
  #0 file=backtrace-options.php line=24 function='each_option' args=array(1)
  #1 file=backtrace-options.php line=26 function='inherited' class='Base' type='->' args=array(1)
inherited options=0 limit=3
  #0 file=backtrace-options.php line=24 function='each_option' args=array(1)
  #1 file=backtrace-options.php line=26 function='inherited' class='Base' type='->' args=array(1)
  #2 file=backtrace-options.php line=34 function='method' class='Child' type='->' args=array(1)
inherited options=0 limit=100
  #0 file=backtrace-options.php line=24 function='each_option' args=array(1)
  #1 file=backtrace-options.php line=26 function='inherited' class='Base' type='->' args=array(1)
  #2 file=backtrace-options.php line=34 function='method' class='Child' type='->' args=array(1)
inherited options=1 limit=0
  #0 file=backtrace-options.php line=24 function='each_option' args=array(1)
  #1 file=backtrace-options.php line=26 function='inherited' class='Base' object=object(Child) type='->' args=array(1)
  #2 file=backtrace-options.php line=34 function='method' class='Child' object=object(Child) type='->' args=array(1)
inherited options=1 limit=1
  #0 file=backtrace-options.php line=24 function='each_option' args=array(1)
inherited options=1 limit=2
  #0 file=backtrace-options.php line=24 function='each_option' args=array(1)
  #1 file=backtrace-options.php line=26 function='inherited' class='Base' object=object(Child) type='->' args=array(1)
inherited options=1 limit=3
  #0 file=backtrace-options.php line=24 function='each_option' args=array(1)
  #1 file=backtrace-options.php line=26 function='inherited' class='Base' object=object(Child) type='->' args=array(1)
  #2 file=backtrace-options.php line=34 function='method' class='Child' object=object(Child) type='->' args=array(1)
inherited options=1 limit=100
  #0 file=backtrace-options.php line=24 function='each_option' args=array(1)
  #1 file=backtrace-options.php line=26 function='inherited' class='Base' object=object(Child) type='->' args=array(1)
  #2 file=backtrace-options.php line=34 function='method' class='Child' object=object(Child) type='->' args=array(1)
inherited options=2 limit=0
  #0 file=backtrace-options.php line=24 function='each_option'
  #1 file=backtrace-options.php line=26 function='inherited' class='Base' type='->'
  #2 file=backtrace-options.php line=34 function='method' class='Child' type='->'
inherited options=2 limit=1
  #0 file=backtrace-options.php line=24 function='each_option'
inherited options=2 limit=2
  #0 file=backtrace-options.php line=24 function='each_option'
  #1 file=backtrace-options.php line=26 function='inherited' class='Base' type='->'
inherited options=2 limit=3
  #0 file=backtrace-options.php line=24 function='each_option'
  #1 file=backtrace-options.php line=26 function='inherited' class='Base' type='->'
  #2 file=backtrace-options.php line=34 function='method' class='Child' type='->'
inherited options=2 limit=100
  #0 file=backtrace-options.php line=24 function='each_option'
  #1 file=backtrace-options.php line=26 function='inherited' class='Base' type='->'
  #2 file=backtrace-options.php line=34 function='method' class='Child' type='->'
inherited options=3 limit=0
  #0 file=backtrace-options.php line=24 function='each_option'
  #1 file=backtrace-options.php line=26 function='inherited' class='Base' object=object(Child) type='->'
  #2 file=backtrace-options.php line=34 function='method' class='Child' object=object(Child) type='->'
inherited options=3 limit=1
  #0 file=backtrace-options.php line=24 function='each_option'
inherited options=3 limit=2
  #0 file=backtrace-options.php line=24 function='each_option'
  #1 file=backtrace-options.php line=26 function='inherited' class='Base' object=object(Child) type='->'
inherited options=3 limit=3
  #0 file=backtrace-options.php line=24 function='each_option'
  #1 file=backtrace-options.php line=26 function='inherited' class='Base' object=object(Child) type='->'
  #2 file=backtrace-options.php line=34 function='method' class='Child' object=object(Child) type='->'
inherited options=3 limit=100
  #0 file=backtrace-options.php line=24 function='each_option'
  #1 file=backtrace-options.php line=26 function='inherited' class='Base' object=object(Child) type='->'
  #2 file=backtrace-options.php line=34 function='method' class='Child' object=object(Child) type='->'
static options=0 limit=0
  #0 file=backtrace-options.php line=27 function='each_option' args=array(1)
  #1 file=backtrace-options.php line=34 function='stat' class='Child' type='::' args=array(3)
static options=0 limit=1
  #0 file=backtrace-options.php line=27 function='each_option' args=array(1)
static options=0 limit=2
  #0 file=backtrace-options.php line=27 function='each_option' args=array(1)
  #1 file=backtrace-options.php line=34 function='stat' class='Child' type='::' args=array(3)
static options=0 limit=3
  #0 file=backtrace-options.php line=27 function='each_option' args=array(1)
  #1 file=backtrace-options.php line=34 function='stat' class='Child' type='::' args=array(3)
static options=0 limit=100
  #0 file=backtrace-options.php line=27 function='each_option' args=array(1)
  #1 file=backtrace-options.php line=34 function='stat' class='Child' type='::' args=array(3)
static options=1 limit=0
  #0 file=backtrace-options.php line=27 function='each_option' args=array(1)
  #1 file=backtrace-options.php line=34 function='stat' class='Child' type='::' args=array(3)
static options=1 limit=1
  #0 file=backtrace-options.php line=27 function='each_option' args=array(1)
static options=1 limit=2
  #0 file=backtrace-options.php line=27 function='each_option' args=array(1)
  #1 file=backtrace-options.php line=34 function='stat' class='Child' type='::' args=array(3)
static options=1 limit=3
  #0 file=backtrace-options.php line=27 function='each_option' args=array(1)
  #1 file=backtrace-options.php line=34 function='stat' class='Child' type='::' args=array(3)
static options=1 limit=100
  #0 file=backtrace-options.php line=27 function='each_option' args=array(1)
  #1 file=backtrace-options.php line=34 function='stat' class='Child' type='::' args=array(3)
static options=2 limit=0
  #0 file=backtrace-options.php line=27 function='each_option'
  #1 file=backtrace-options.php line=34 function='stat' class='Child' type='::'
static options=2 limit=1
  #0 file=backtrace-options.php line=27 function='each_option'
static options=2 limit=2
  #0 file=backtrace-options.php line=27 function='each_option'
  #1 file=backtrace-options.php line=34 function='stat' class='Child' type='::'
static options=2 limit=3
  #0 file=backtrace-options.php line=27 function='each_option'
  #1 file=backtrace-options.php line=34 function='stat' class='Child' type='::'
static options=2 limit=100
  #0 file=backtrace-options.php line=27 function='each_option'
  #1 file=backtrace-options.php line=34 function='stat' class='Child' type='::'
static options=3 limit=0
  #0 file=backtrace-options.php line=27 function='each_option'
  #1 file=backtrace-options.php line=34 function='stat' class='Child' type='::'
static options=3 limit=1
  #0 file=backtrace-options.php line=27 function='each_option'
static options=3 limit=2
  #0 file=backtrace-options.php line=27 function='each_option'
  #1 file=backtrace-options.php line=34 function='stat' class='Child' type='::'
static options=3 limit=3
  #0 file=backtrace-options.php line=27 function='each_option'
  #1 file=backtrace-options.php line=34 function='stat' class='Child' type='::'
static options=3 limit=100
  #0 file=backtrace-options.php line=27 function='each_option'
  #1 file=backtrace-options.php line=34 function='stat' class='Child' type='::'
closure options=0 limit=0
  #0 file=backtrace-options.php line=28 function='each_option' args=array(1)
  #1 file=backtrace-options.php line=28 function='{closure:Child::viaClosure():28}' class='Child' type='->' args=array(1)
  #2 file=backtrace-options.php line=34 function='viaClosure' class='Child' type='->' args=array(0)
closure options=0 limit=1
  #0 file=backtrace-options.php line=28 function='each_option' args=array(1)
closure options=0 limit=2
  #0 file=backtrace-options.php line=28 function='each_option' args=array(1)
  #1 file=backtrace-options.php line=28 function='{closure:Child::viaClosure():28}' class='Child' type='->' args=array(1)
closure options=0 limit=3
  #0 file=backtrace-options.php line=28 function='each_option' args=array(1)
  #1 file=backtrace-options.php line=28 function='{closure:Child::viaClosure():28}' class='Child' type='->' args=array(1)
  #2 file=backtrace-options.php line=34 function='viaClosure' class='Child' type='->' args=array(0)
closure options=0 limit=100
  #0 file=backtrace-options.php line=28 function='each_option' args=array(1)
  #1 file=backtrace-options.php line=28 function='{closure:Child::viaClosure():28}' class='Child' type='->' args=array(1)
  #2 file=backtrace-options.php line=34 function='viaClosure' class='Child' type='->' args=array(0)
closure options=1 limit=0
  #0 file=backtrace-options.php line=28 function='each_option' args=array(1)
  #1 file=backtrace-options.php line=28 function='{closure:Child::viaClosure():28}' class='Child' object=object(Child) type='->' args=array(1)
  #2 file=backtrace-options.php line=34 function='viaClosure' class='Child' object=object(Child) type='->' args=array(0)
closure options=1 limit=1
  #0 file=backtrace-options.php line=28 function='each_option' args=array(1)
closure options=1 limit=2
  #0 file=backtrace-options.php line=28 function='each_option' args=array(1)
  #1 file=backtrace-options.php line=28 function='{closure:Child::viaClosure():28}' class='Child' object=object(Child) type='->' args=array(1)
closure options=1 limit=3
  #0 file=backtrace-options.php line=28 function='each_option' args=array(1)
  #1 file=backtrace-options.php line=28 function='{closure:Child::viaClosure():28}' class='Child' object=object(Child) type='->' args=array(1)
  #2 file=backtrace-options.php line=34 function='viaClosure' class='Child' object=object(Child) type='->' args=array(0)
closure options=1 limit=100
  #0 file=backtrace-options.php line=28 function='each_option' args=array(1)
  #1 file=backtrace-options.php line=28 function='{closure:Child::viaClosure():28}' class='Child' object=object(Child) type='->' args=array(1)
  #2 file=backtrace-options.php line=34 function='viaClosure' class='Child' object=object(Child) type='->' args=array(0)
closure options=2 limit=0
  #0 file=backtrace-options.php line=28 function='each_option'
  #1 file=backtrace-options.php line=28 function='{closure:Child::viaClosure():28}' class='Child' type='->'
  #2 file=backtrace-options.php line=34 function='viaClosure' class='Child' type='->'
closure options=2 limit=1
  #0 file=backtrace-options.php line=28 function='each_option'
closure options=2 limit=2
  #0 file=backtrace-options.php line=28 function='each_option'
  #1 file=backtrace-options.php line=28 function='{closure:Child::viaClosure():28}' class='Child' type='->'
closure options=2 limit=3
  #0 file=backtrace-options.php line=28 function='each_option'
  #1 file=backtrace-options.php line=28 function='{closure:Child::viaClosure():28}' class='Child' type='->'
  #2 file=backtrace-options.php line=34 function='viaClosure' class='Child' type='->'
closure options=2 limit=100
  #0 file=backtrace-options.php line=28 function='each_option'
  #1 file=backtrace-options.php line=28 function='{closure:Child::viaClosure():28}' class='Child' type='->'
  #2 file=backtrace-options.php line=34 function='viaClosure' class='Child' type='->'
closure options=3 limit=0
  #0 file=backtrace-options.php line=28 function='each_option'
  #1 file=backtrace-options.php line=28 function='{closure:Child::viaClosure():28}' class='Child' object=object(Child) type='->'
  #2 file=backtrace-options.php line=34 function='viaClosure' class='Child' object=object(Child) type='->'
closure options=3 limit=1
  #0 file=backtrace-options.php line=28 function='each_option'
closure options=3 limit=2
  #0 file=backtrace-options.php line=28 function='each_option'
  #1 file=backtrace-options.php line=28 function='{closure:Child::viaClosure():28}' class='Child' object=object(Child) type='->'
closure options=3 limit=3
  #0 file=backtrace-options.php line=28 function='each_option'
  #1 file=backtrace-options.php line=28 function='{closure:Child::viaClosure():28}' class='Child' object=object(Child) type='->'
  #2 file=backtrace-options.php line=34 function='viaClosure' class='Child' object=object(Child) type='->'
closure options=3 limit=100
  #0 file=backtrace-options.php line=28 function='each_option'
  #1 file=backtrace-options.php line=28 function='{closure:Child::viaClosure():28}' class='Child' object=object(Child) type='->'
  #2 file=backtrace-options.php line=34 function='viaClosure' class='Child' object=object(Child) type='->'
arrow options=0 limit=0
  #0 file=backtrace-options.php line=28 function='each_option' args=array(1)
  #1 file=backtrace-options.php line=28 function='{closure:Child::viaClosure():28}' class='Child' type='->' args=array(0)
  #2 file=backtrace-options.php line=34 function='viaClosure' class='Child' type='->' args=array(0)
arrow options=0 limit=1
  #0 file=backtrace-options.php line=28 function='each_option' args=array(1)
arrow options=0 limit=2
  #0 file=backtrace-options.php line=28 function='each_option' args=array(1)
  #1 file=backtrace-options.php line=28 function='{closure:Child::viaClosure():28}' class='Child' type='->' args=array(0)
arrow options=0 limit=3
  #0 file=backtrace-options.php line=28 function='each_option' args=array(1)
  #1 file=backtrace-options.php line=28 function='{closure:Child::viaClosure():28}' class='Child' type='->' args=array(0)
  #2 file=backtrace-options.php line=34 function='viaClosure' class='Child' type='->' args=array(0)
arrow options=0 limit=100
  #0 file=backtrace-options.php line=28 function='each_option' args=array(1)
  #1 file=backtrace-options.php line=28 function='{closure:Child::viaClosure():28}' class='Child' type='->' args=array(0)
  #2 file=backtrace-options.php line=34 function='viaClosure' class='Child' type='->' args=array(0)
arrow options=1 limit=0
  #0 file=backtrace-options.php line=28 function='each_option' args=array(1)
  #1 file=backtrace-options.php line=28 function='{closure:Child::viaClosure():28}' class='Child' object=object(Child) type='->' args=array(0)
  #2 file=backtrace-options.php line=34 function='viaClosure' class='Child' object=object(Child) type='->' args=array(0)
arrow options=1 limit=1
  #0 file=backtrace-options.php line=28 function='each_option' args=array(1)
arrow options=1 limit=2
  #0 file=backtrace-options.php line=28 function='each_option' args=array(1)
  #1 file=backtrace-options.php line=28 function='{closure:Child::viaClosure():28}' class='Child' object=object(Child) type='->' args=array(0)
arrow options=1 limit=3
  #0 file=backtrace-options.php line=28 function='each_option' args=array(1)
  #1 file=backtrace-options.php line=28 function='{closure:Child::viaClosure():28}' class='Child' object=object(Child) type='->' args=array(0)
  #2 file=backtrace-options.php line=34 function='viaClosure' class='Child' object=object(Child) type='->' args=array(0)
arrow options=1 limit=100
  #0 file=backtrace-options.php line=28 function='each_option' args=array(1)
  #1 file=backtrace-options.php line=28 function='{closure:Child::viaClosure():28}' class='Child' object=object(Child) type='->' args=array(0)
  #2 file=backtrace-options.php line=34 function='viaClosure' class='Child' object=object(Child) type='->' args=array(0)
arrow options=2 limit=0
  #0 file=backtrace-options.php line=28 function='each_option'
  #1 file=backtrace-options.php line=28 function='{closure:Child::viaClosure():28}' class='Child' type='->'
  #2 file=backtrace-options.php line=34 function='viaClosure' class='Child' type='->'
arrow options=2 limit=1
  #0 file=backtrace-options.php line=28 function='each_option'
arrow options=2 limit=2
  #0 file=backtrace-options.php line=28 function='each_option'
  #1 file=backtrace-options.php line=28 function='{closure:Child::viaClosure():28}' class='Child' type='->'
arrow options=2 limit=3
  #0 file=backtrace-options.php line=28 function='each_option'
  #1 file=backtrace-options.php line=28 function='{closure:Child::viaClosure():28}' class='Child' type='->'
  #2 file=backtrace-options.php line=34 function='viaClosure' class='Child' type='->'
arrow options=2 limit=100
  #0 file=backtrace-options.php line=28 function='each_option'
  #1 file=backtrace-options.php line=28 function='{closure:Child::viaClosure():28}' class='Child' type='->'
  #2 file=backtrace-options.php line=34 function='viaClosure' class='Child' type='->'
arrow options=3 limit=0
  #0 file=backtrace-options.php line=28 function='each_option'
  #1 file=backtrace-options.php line=28 function='{closure:Child::viaClosure():28}' class='Child' object=object(Child) type='->'
  #2 file=backtrace-options.php line=34 function='viaClosure' class='Child' object=object(Child) type='->'
arrow options=3 limit=1
  #0 file=backtrace-options.php line=28 function='each_option'
arrow options=3 limit=2
  #0 file=backtrace-options.php line=28 function='each_option'
  #1 file=backtrace-options.php line=28 function='{closure:Child::viaClosure():28}' class='Child' object=object(Child) type='->'
arrow options=3 limit=3
  #0 file=backtrace-options.php line=28 function='each_option'
  #1 file=backtrace-options.php line=28 function='{closure:Child::viaClosure():28}' class='Child' object=object(Child) type='->'
  #2 file=backtrace-options.php line=34 function='viaClosure' class='Child' object=object(Child) type='->'
arrow options=3 limit=100
  #0 file=backtrace-options.php line=28 function='each_option'
  #1 file=backtrace-options.php line=28 function='{closure:Child::viaClosure():28}' class='Child' object=object(Child) type='->'
  #2 file=backtrace-options.php line=34 function='viaClosure' class='Child' object=object(Child) type='->'
magic missing options=0 limit=0
  #0 file=backtrace-options.php line=29 function='each_option' args=array(1)
  #1 file=backtrace-options.php line=34 function='__call' class='Child' type='->' args=array(2)
magic missing options=0 limit=1
  #0 file=backtrace-options.php line=29 function='each_option' args=array(1)
magic missing options=0 limit=2
  #0 file=backtrace-options.php line=29 function='each_option' args=array(1)
  #1 file=backtrace-options.php line=34 function='__call' class='Child' type='->' args=array(2)
magic missing options=0 limit=3
  #0 file=backtrace-options.php line=29 function='each_option' args=array(1)
  #1 file=backtrace-options.php line=34 function='__call' class='Child' type='->' args=array(2)
magic missing options=0 limit=100
  #0 file=backtrace-options.php line=29 function='each_option' args=array(1)
  #1 file=backtrace-options.php line=34 function='__call' class='Child' type='->' args=array(2)
magic missing options=1 limit=0
  #0 file=backtrace-options.php line=29 function='each_option' args=array(1)
  #1 file=backtrace-options.php line=34 function='__call' class='Child' object=object(Child) type='->' args=array(2)
magic missing options=1 limit=1
  #0 file=backtrace-options.php line=29 function='each_option' args=array(1)
magic missing options=1 limit=2
  #0 file=backtrace-options.php line=29 function='each_option' args=array(1)
  #1 file=backtrace-options.php line=34 function='__call' class='Child' object=object(Child) type='->' args=array(2)
magic missing options=1 limit=3
  #0 file=backtrace-options.php line=29 function='each_option' args=array(1)
  #1 file=backtrace-options.php line=34 function='__call' class='Child' object=object(Child) type='->' args=array(2)
magic missing options=1 limit=100
  #0 file=backtrace-options.php line=29 function='each_option' args=array(1)
  #1 file=backtrace-options.php line=34 function='__call' class='Child' object=object(Child) type='->' args=array(2)
magic missing options=2 limit=0
  #0 file=backtrace-options.php line=29 function='each_option'
  #1 file=backtrace-options.php line=34 function='__call' class='Child' type='->'
magic missing options=2 limit=1
  #0 file=backtrace-options.php line=29 function='each_option'
magic missing options=2 limit=2
  #0 file=backtrace-options.php line=29 function='each_option'
  #1 file=backtrace-options.php line=34 function='__call' class='Child' type='->'
magic missing options=2 limit=3
  #0 file=backtrace-options.php line=29 function='each_option'
  #1 file=backtrace-options.php line=34 function='__call' class='Child' type='->'
magic missing options=2 limit=100
  #0 file=backtrace-options.php line=29 function='each_option'
  #1 file=backtrace-options.php line=34 function='__call' class='Child' type='->'
magic missing options=3 limit=0
  #0 file=backtrace-options.php line=29 function='each_option'
  #1 file=backtrace-options.php line=34 function='__call' class='Child' object=object(Child) type='->'
magic missing options=3 limit=1
  #0 file=backtrace-options.php line=29 function='each_option'
magic missing options=3 limit=2
  #0 file=backtrace-options.php line=29 function='each_option'
  #1 file=backtrace-options.php line=34 function='__call' class='Child' object=object(Child) type='->'
magic missing options=3 limit=3
  #0 file=backtrace-options.php line=29 function='each_option'
  #1 file=backtrace-options.php line=34 function='__call' class='Child' object=object(Child) type='->'
magic missing options=3 limit=100
  #0 file=backtrace-options.php line=29 function='each_option'
  #1 file=backtrace-options.php line=34 function='__call' class='Child' object=object(Child) type='->'
  #0 function='{closure:%s:35}'
  #1 file=backtrace-options.php line=35 function='array_map'
  #0 function='{closure:%s:36}' args=array(2)
  #1 file=backtrace-options.php line=36 function='usort' args=array(2)
array(5) {
  [0]=>
  string(4) "once"
  [1]=>
  string(3) "Svc"
  [2]=>
  string(3) "run"
  [3]=>
  string(2) "->"
  [4]=>
  bool(false)
}
array(5) {
  [0]=>
  string(4) "once"
  [1]=>
  string(3) "Svc"
  [2]=>
  string(4) "srun"
  [3]=>
  string(2) "::"
  [4]=>
  bool(false)
}
array(5) {
  [0]=>
  string(4) "once"
  [1]=>
  NULL
  [2]=>
  NULL
  [3]=>
  NULL
  [4]=>
  bool(false)
}
  #0 file=backtrace-options.php line=41 function='gen'
negative ok
  #0 file=backtrace-options.php line=44 function='go' class='Ctl2' type='->'
