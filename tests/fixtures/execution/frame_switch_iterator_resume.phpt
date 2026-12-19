--TEST--
Call and iterator switches preserve late static binding and resume positions with and without destructors
--FILE--
<?php
class Reader {
    public static function label($row) {
        return static::class . ':' . strtoupper($row);
    }

    public function read($rows) {
        foreach ($rows as $row) {
            foreach ($row as $key => $value) {
                if ($key === 'skip') continue;
                $labels[] = static::label($value);
                break;
            }
        }
        return $labels;
    }
}
class ChildReader extends Reader {}
class Guard {
    public function __destruct() {
        echo ChildReader::label('done'), "\n";
    }
}
function collectRows($reader) {
    $rows = [['skip' => 'no', 'x' => 'a'], [], ['y' => 'b']];
    $run = fn($data) => $reader->read($data);
    echo implode(',', array_map(fn($v) => strtolower($v), $run($rows))), "\n";
}
collectRows(new ChildReader);
$guard = new Guard;
collectRows(new Reader);
collectRows(new ChildReader);
unset($guard);
--EXPECT--
childreader:a,childreader:b
reader:a,reader:b
childreader:a,childreader:b
ChildReader:DONE
