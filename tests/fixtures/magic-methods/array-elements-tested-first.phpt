--TEST--
__get that tests an element and otherwise calls a method, throws or tests another array
--FILE--
<?php
class Falls { private $data = ["a" => 1, "n" => null, "7" => "seven"]; function __get($n) { if (isset($this->data[$n])) { return $this->data[$n]; } return $this->miss($n); } function miss(&$n) { $n .= "?"; return "miss $n"; } }
class Throws { private $data = ["a" => 1]; function __get($n) { if (isset($this->data[$n])) { return $this->data[$n]; } throw new Exception("no $n"); } }
class TwoArrays { private $seen = ["a" => 1, "c" => 1]; private $data = ["a" => "A", "b" => "B"]; function __get($n) { if (isset($this->seen[$n])) { return $this->data[$n]; } return "unseen $n"; } }
class Typed { private $data = ["a" => "5"]; function __get($n): int { if (isset($this->data[$n])) { return $this->data[$n]; } return 0; } }
set_error_handler(function ($n, $message) { echo "[$message]"; return true; });
function read($object) {
    foreach (["a", "b", "c", "n", "7"] as $name) {
        try { echo json_encode($object->$name), " "; } catch (Exception $e) { echo $e->getMessage(), count($e->getTrace()), " "; }
    }
    echo json_encode($object->a), "\n";
}
for ($i = 0; $i < 3; $i++) { foreach ([new Falls, new Throws, new TwoArrays, new Typed] as $object) read($object); }
--EXPECT--
1 "miss b?" "miss c?" "miss n?" "seven" 1
1 no b2 no c2 no n2 no 72 1
"A" "unseen b" [Undefined array key "c"]null "unseen n" "unseen 7" "A"
5 0 0 0 0 5
1 "miss b?" "miss c?" "miss n?" "seven" 1
1 no b2 no c2 no n2 no 72 1
"A" "unseen b" [Undefined array key "c"]null "unseen n" "unseen 7" "A"
5 0 0 0 0 5
1 "miss b?" "miss c?" "miss n?" "seven" 1
1 no b2 no c2 no n2 no 72 1
"A" "unseen b" [Undefined array key "c"]null "unseen n" "unseen 7" "A"
5 0 0 0 0 5
