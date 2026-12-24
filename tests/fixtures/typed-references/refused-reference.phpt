--TEST--
A refused reference leaves no trace in its source
--FILE--
<?php
// A reference that could not be assigned leaves no trace in its source.
function attempt(string $title, callable $code): void { echo "-- $title\n"; try { $code(); } catch (Throwable $error) { do { echo get_class($error), ": ", $error->getMessage(), "\n"; } while ($error = $error->getPrevious()); } }
class Typed { public static int $count = 5; public int $number = 1; public $free; public array $list = []; }
attempt('property', function () { $typed = new Typed; try { Typed::$count = &$typed->free; } finally { var_dump($typed); } });
attempt('missing element', function () { $list = []; try { Typed::$count = &$list['a']['b']; } finally { var_dump($list); } });
attempt('element', function () { $typed = new Typed; $list = ['k' => 'x']; try { $typed->number = &$list['k']; } finally { var_dump($list); } });
function caught() { $list = [null]; try { Typed::$count = &$list[0]; } catch (TypeError) {} var_dump($list); $copy = $list; $copy[0] = 5; var_dump($list); }
caught();
--EXPECT--
-- property
object(Typed)#2 (3) {
  ["number"]=>
  int(1)
  ["free"]=>
  NULL
  ["list"]=>
  array(0) {
  }
}
TypeError: Cannot assign null to property Typed::$count of type int
-- missing element
array(1) {
  ["a"]=>
  array(1) {
    ["b"]=>
    NULL
  }
}
TypeError: Cannot assign null to property Typed::$count of type int
-- element
array(1) {
  ["k"]=>
  string(1) "x"
}
TypeError: Cannot assign string to property Typed::$number of type int
array(1) {
  [0]=>
  NULL
}
array(1) {
  [0]=>
  NULL
}
