--TEST--
PHP_BINARY identifies the executable
--FILE--
<?php
var_dump(is_string(PHP_BINARY), is_file(PHP_BINARY), realpath(PHP_BINARY) === PHP_BINARY);
--EXPECT--
bool(true)
bool(true)
bool(true)
