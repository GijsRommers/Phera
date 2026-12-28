--TEST--
Constructor property assignments preserve values, class checks and setters
--FILE--
<?php
class Item {}
class Record {
    public function __construct(
        public ?Item $item,
        public int $id,
        public array $data,
        public false|null $flag = false,
        public $stream = null
    ) {}
}
$item = new Item;
$id = "12";
$alias =& $id;
$data = [7];
$file = fopen("php://memory", "w+");
$r = new Record($item, $alias, $data, stream: $file);
$data[0] = 8;
var_dump($id, $r->id, $r->data[0], $r->item === $item, $r->flag, $r->stream === $file);
fclose($file);
try { new Record(new stdClass, 1, []); } catch (TypeError $e) { echo "wrong class\n"; }
try { new Record(null, 1, [], true); } catch (TypeError $e) { echo "wrong flag\n"; }
var_dump((new Record(null, 1, [], null))->flag);
class Hooked {
    public function __construct(public int $x {
        set { echo "set ", $value, "\n"; $this->x = $value + 1; }
    }) {}
}
var_dump((new Hooked(3))->x);
class Referenced {
    public function __construct(public int &$x) {}
}
$n = 1;
$ref = new Referenced($n);
$n = 2;
var_dump($ref->x);
--EXPECT--
string(2) "12"
int(12)
int(7)
bool(true)
bool(false)
bool(true)
wrong class
wrong flag
NULL
set 3
int(4)
int(2)
