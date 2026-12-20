--TEST--
posix_access(): empty filename throws a ValueError
--EXTENSIONS--
posix
--SKIPIF--
<?php if (PHP_VERSION_ID < 80514) die('skip PHP behaviour since 8.5.14'); ?>
--FILE--
<?php
try {
    posix_access("");
} catch (ValueError $e) {
    echo $e->getMessage(), "\n";
}
?>
--EXPECT--
posix_access(): Argument #1 ($filename) must not be empty
