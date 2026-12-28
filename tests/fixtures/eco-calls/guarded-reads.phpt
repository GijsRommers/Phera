--TEST--
A strict key test may select a stored value or a getter with visible effects
--FILE--
<?php
class Fields {
    public function __construct(private array $values) {}
    public function __get(string $name): mixed {
        return $name === 'derived' ? $this->derive() : $this->values[$name];
    }
    private function derive() {
        echo "derive\n";
        return strtoupper($this->word);
    }
}
class TypedFields {
    public function __construct(private array $items) {}
    public function __get($name): int {
        if ('code' !== $name) {
            echo "other\n";
            return -1;
        }
        return $this->items[$name];
    }
}
class Guarded {
    public function __construct(private array $items) {}
    public function __get($name) {
        if ($name !== 'reserved') return $this->items[$name];
        throw new LogicException($name);
    }
}
$word = 'hi';
$data = new Fields(['word' => &$word, 'derived' => 42, 'nil' => null, 'raw' => ['ok'], 1 => 'one']);
$copy = $data->raw;
$copy[0] = 'changed';
echo $data->raw[0], "\n";
var_dump($data->nil);
echo $data->derived, "\n";
$word = 'later';
echo $data->word, ' ', $data->{'1'}, "\n";
set_error_handler(function ($severity, $message) { echo $message, "\n"; });
var_dump($data->missing);
restore_error_handler();
$typed = new TypedFields(['code' => '42']);
var_dump($typed->code, $typed->extra);
try { echo (new TypedFields(['code' => []]))->code; }
catch (TypeError $e) { echo "type error\n"; }
$guarded = new Guarded(['name' => 'a', 'reserved' => 'b']);
echo $guarded->name, "\n";
try { echo $guarded->reserved; }
catch (LogicException $e) { echo $e->getMessage(), "\n"; }
?>
--EXPECT--
ok
NULL
derive
HI
later one
Undefined array key "missing"
NULL
other
int(42)
int(-1)
type error
a
reserved
