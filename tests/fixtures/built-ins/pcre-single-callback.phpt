--TEST--
Single-pattern callbacks preserve aliases, nested captures, conversion failures and error order
--FILE--
<?php
$pattern = '~\[(?<name>\w+)(?:=(\d+))?\]~u';
$callback = static function ($m) use ($pattern) {
    preg_match($pattern, '[inner]', $nested);
    echo $m['name'][0], '@', $m['name'][1], '/', $nested['name'], ' ';
    var_dump($m[2]);
    return new class {
        public function __toString(): string {
            return "OK\0";
        }
    };
};
$text = "pre\0[one] [two=2] [three]";
$copy = $text;
$out = preg_replace_callback($pattern, $callback, $text, 2, $text,
    PREG_OFFSET_CAPTURE | PREG_UNMATCHED_AS_NULL);
echo bin2hex($out), ' ', $text, ' ', bin2hex($copy), "\n";

$count = 9;
$alias =& $count;
var_dump(preg_replace_callback($pattern, $callback, "\xff", -1, $count), $alias, preg_last_error());
var_dump(bin2hex(preg_replace_callback($pattern, $callback, "\xff", 0, $count)), $alias, preg_last_error());

$miss = "no\0tags";
$out = preg_replace_callback($pattern, $callback, $miss, -1, $miss);
$out[0] = 'N';
echo bin2hex($out), ' ', $miss, ' ', preg_last_error(), "\n";

set_error_handler(static function ($level, $message) {
    echo $message, "\n";
    return true;
});
$count = 17;
try {
    preg_replace_callback('/(/', 'missing_filter', 'clean', -1, $count);
} catch (TypeError $e) {
    echo $e->getMessage(), ' ', $alias, ' ', preg_last_error(), "\n";
}
var_dump(preg_replace_callback('/(/', $callback, 'clean', -1, $count), $alias, preg_last_error());
restore_error_handler();

try {
    preg_replace_callback('/./', static function ($m) {
        if ($m[0] === 'a') return 'A';
        return new class {
            public function __toString(): string {
                throw new Exception('conversion failed');
            }
        };
    }, 'abc', -1, $count);
} catch (Exception $e) {
    echo $e->getMessage(), ' ', $alias, ' ', preg_last_error(), "\n";
}
?>
--EXPECT--
one@5/inner array(2) {
  [0]=>
  NULL
  [1]=>
  int(-1)
}
two@11/inner array(2) {
  [0]=>
  string(1) "2"
  [1]=>
  int(15)
}
707265004f4b00204f4b00205b74687265655d 2 707265005b6f6e655d205b74776f3d325d205b74687265655d
NULL
int(0)
int(4)
string(2) "ff"
int(0)
int(0)
4e6f0074616773 0 0
preg_replace_callback(): Argument #2 ($callback) must be a valid callback, function "missing_filter" not found or invalid function name 17 0
preg_replace_callback(): Compilation failed: missing closing parenthesis at offset 1
NULL
int(0)
int(1)
conversion failed 2 1
