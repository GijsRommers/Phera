--TEST--
Positional constructors preserve typed slots, reference reads, copy-on-write and fallback order
--FILE--
<?php
declare(strict_types=1);
final class Line {
    public function __construct(
        public readonly int $id,
        public private(set) float $price,
        public array $tags,
        public bool $active = true,
    ) {}
}
function makeLine($id, $price, &$tags) {
    return new Line($id, $price, $tags, true);
}
$tags = ['a'];
$line = makeLine(7, 3, $tags);
$tags[] = 'b';
var_dump($line->price, $line->tags, $line == new Line(tags: ['a'], price: 3, id: 7));
try { $line->price = 0; } catch (Error $e) { echo $e->getMessage(), "\n"; }
try { $line->id = 0; } catch (Error $e) { echo $e->getMessage(), "\n"; }
try { makeLine(8, 'bad', $tags); } catch (TypeError $e) {
    echo $e->getTrace()[0]['function'], ' ', $e->getTrace()[1]['function'], "\n";
}
class Reordered {
    public int $b;
    public int $a;
    function __construct($a, $b) { $this->a = $a; $this->b = $b; }
}
$a = 1;
$b = 2;
$r = new Reordered($a, $b);
echo $r->a, $r->b, "\n";
--EXPECT--
float(3)
array(1) {
  [0]=>
  string(1) "a"
}
bool(true)
Cannot modify private(set) property Line::$price from global scope
Cannot modify readonly property Line::$id
__construct makeLine
12
