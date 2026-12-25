--TEST--
Generators, objects with destructors and fibers that release each other
--FILE--
<?php
// Objects with destructors that hold generators that hold such objects.
class Link { public static $count = 0; public static $order = ''; public function __construct(public int $n, public ?Generator $next) {} public function __destruct() { self::$count++; if ($this->n > 1997) self::$order .= "~$this->n "; } }
function hold(?Link $link) { try { yield 1; } finally { Link::$count++; } }
function around($inner) { try { yield from $inner; } finally { Link::$count++; } }
foreach ([10, 2000] as $length) {
    $link = null;
    for ($i = 0; $i < $length; $i++) { $generator = around(hold($link)); $generator->current(); $link = new Link($i, $generator); }
    unset($generator); Link::$count = 0; Link::$order = ''; unset($link);
    echo $length, ' ', Link::$count, ' ', Link::$order, "\n";
}
// A `finally` body and a destructor that release other generators.
class Box { public function __construct(public $name, public $held = null) {} public function __destruct() { echo "~$this->name "; $this->held = null; echo "/$this->name "; } }
function steps($name, ...$held) { $box = new Box("$name.box"); try { yield new Box("$name.value"); } finally { echo "[$name "; $held = null; echo "$name] "; } }
function over($name, $inner, ...$held) { $box = new Box("$name.box"); try { yield new Box("$name.first"); yield from $inner; } finally { echo "[$name "; $held = null; echo "$name] "; } }
function started($g, $times = 0) { $g->current(); while ($times--) $g->next(); return $g; }
function failing($name) { try { yield 1; } finally { echo "[$name] "; throw new Exception($name); } }
try { $a = started(over('a', failing('b')), 1); unset($a); } catch (Exception $e) { for (; $e; $e = $e->getPrevious()) echo $e->getMessage(), ' '; } echo "\n";
class Thrower { public function __construct(public $name) {} public function __destruct() { echo "~$this->name "; throw new Exception("from $this->name"); } }
function holding($name) { $own = new Thrower($name); try { yield 1; } finally { echo "[$name] "; } }
try { $a = started(over('a', holding('b')), 1); unset($a); } catch (Exception $e) { for (; $e; $e = $e->getPrevious()) echo $e->getMessage(), ' '; } echo "\n";
$fiber = new Fiber(function () { $a = started(over('a', (function () { try { yield 1; } finally { echo '[wait '; Fiber::suspend(); echo 'wait] '; } })()), 1); unset($a); echo 'end '; });
$fiber->start(); $other = started(over('x', steps('y')), 1); unset($other); $fiber->resume(); echo "\n";
--EXPECT--
10 30 
2000 6000 ~1999 ~1998 
[a a] [b] ~a.box /a.box ~a.first /a.first b 
[a a] [b] ~b ~a.box /a.box ~a.first /a.first from b 
[a a] [wait [x x] [y y] ~y.box /y.box ~y.value /y.value ~x.box /x.box ~x.first /x.first wait] ~a.box /a.box ~a.first /a.first end
