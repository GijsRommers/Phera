--TEST--
A callback miss shares a binary subject that would exceed memory_limit if copied
--INI--
memory_limit=11M
--FILE--
<?php
$subject = str_repeat("a\0", 3 * 1024 * 1024);
$callback = static function ($match) {
    throw new Exception('unexpected match');
};
$result = preg_replace_callback('/[0-9]+/', $callback, $subject, -1, $count);
var_dump($result === $subject, strlen($result), $count, preg_last_error());
?>
--EXPECT--
bool(true)
int(6291456)
int(0)
int(0)
