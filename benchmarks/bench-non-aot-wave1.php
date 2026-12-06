<?php
// Framework-style lookups with observable results and no timing in the output.
namespace WaveOne;

trait Label {}
trait Named { use Label; }

final class Record {
    use Named;

    private static array $groups = [['id' => 7]];
    private \WeakMap $values;

    public function __construct() {
        $this->values = new \WeakMap();
        $this->values[$this] = 3;
    }

    private function add(int $value): int {
        return $value + 1;
    }

    public function sample(string $method, string $key, string $needle): int {
        static $fields = ['id' => 11];
        static $allowed = [3, '03', 'id'];

        $total = $this->$method($fields[$key]);
        $total += $this->$method(self::$groups[0][$key]);
        $total += count(array_keys(self::$groups));
        $total += (int) \is_numeric($needle);
        $total += (int) \in_array($needle, $allowed);
        $total += (int) \in_array($needle, $allowed, true);
        $total += (int) method_exists($this, $method);
        $total += count(class_uses(self::class));
        $total += (int) $this->values->offsetExists($this);
        $total += $this->values->offsetGet($this);
        return $total;
    }
}

$record = new Record();
$total = 0;
for ($i = 0; $i < 200000; ++$i) {
    $total += $record->sample('ADD', 'id', $i % 2 === 0 ? '3' : 'id');
}
echo $total, "\n";
