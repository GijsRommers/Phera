--TEST--
Repeated require and include see in-place edits and atomic replacement
--FILE--
<?php
$file = tempnam(sys_get_temp_dir(), 'include-');
try {
    file_put_contents($file, '<?php return 1;');
    var_dump(require $file);
    file_put_contents($file, '<?php return 2;');
    var_dump(require $file);
    file_put_contents($file, '<?php return 333;');
    clearstatcache();
    var_dump(include $file);
    file_put_contents($file . '.new', '<?php return 444;');
    rename($file . '.new', $file);
    var_dump(include $file);
    var_dump(require_once $file);
} finally {
    unlink($file);
}
--EXPECT--
int(1)
int(2)
int(333)
int(444)
bool(true)
