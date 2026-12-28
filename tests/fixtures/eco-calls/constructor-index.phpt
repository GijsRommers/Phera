--TEST--
Native constructor indexed reads respect references, missing indices and magic conversion
--FILE--
<?php
class Field {
    function __toString(): string { echo "convert\n"; return '@456'; }
}
class Row {
    function __construct(private array $values) {}
    function __get($key) { return new DateTimeImmutable($this->values[$key]); }
}
$value = '@123';
$row = new Row(['a' => &$value, 'b' => new Field, 'c' => '!!']);
echo $row->a->format('U'), "\n";
$value = '@321';
echo $row->a->format('U'), "\n";
echo $row->b->format('U'), "\n";
try { $row->c; } catch (DateMalformedStringException $e) { echo "malformed\n"; }
set_error_handler(function ($level, $msg) { throw new Exception($msg); });
try { $row->missing; } catch (Exception $e) { echo $e->getMessage(), "\n"; }
restore_error_handler();
class Source {
    public function __get($name) { echo "read $name\n"; return ['a' => '@789']; }
}
function readField($source, $key) {
    return new DateTimeImmutable($source->values[$key]);
}
echo readField(new Source, 'a')->format('U'), "\n";
?>
--EXPECT--
123
321
convert
456
malformed
Undefined array key "missing"
read values
789
