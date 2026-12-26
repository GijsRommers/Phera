--TEST--
An object used as a key goes when its variable is unset, also in global code
--FILE--
<?php
class Key {
    function __destruct() { echo "- "; }
}
class Offsets implements ArrayAccess {
    function offsetExists($offset): bool { return true; }
    function offsetGet($offset): mixed { return 3; }
    function offsetSet($offset, $value): void {}
    function offsetUnset($offset): void {}
}
$set = new SplObjectStorage;
$key = new Key;
$set[$key] = 1;
$weak = WeakReference::create($key);
unset($set[$key]);
unset($key);
var_dump($weak->get());

$holder = new stdClass;
$holder->map = new Offsets;
$map = $holder->map;
$codes = [
    'unset($map[$key]);', 'unset($map[$key], $map[$key]);', 'unset($holder->map[$key]);', 'isset($map[$key]);', '$x = empty($map[$key]);',
    '$map[$key];', '$x = $map[$key];', '$map[$key] = 1;', '$x = $map[$key] = 1;', '$map[$key] .= "x";',
    '$x = $map[$key] ?? 1;', '$map[$key] ??= 1;', 'if (isset($map[$key])) echo "set ";', 'foreach ([1, 2] as $x) unset($map[$key]);',
    'unset($map[new Key]);', 'isset($map[new Key]);', '$map[new Key] = 1;',
];
foreach ($codes as $code) {
    echo "== $code\n";
    $body = "\$key = new Key; $code echo '| '; unset(\$key); echo \"freed\\n\";";
    eval($body);
    $file = tempnam(sys_get_temp_dir(), 'key');
    file_put_contents($file, "<?php $body");
    include $file;
    unlink($file);
    (function () use ($body, $map, $holder) { eval($body); })();
}
echo "done\n";
--EXPECT--
- NULL
== unset($map[$key]);
| - freed
| - freed
| - freed
== unset($map[$key], $map[$key]);
| - freed
| - freed
| - freed
== unset($holder->map[$key]);
| - freed
| - freed
| - freed
== isset($map[$key]);
| - freed
| - freed
| - freed
== $x = empty($map[$key]);
| - freed
| - freed
| - freed
== $map[$key];
| - freed
| - freed
| - freed
== $x = $map[$key];
| - freed
| - freed
| - freed
== $map[$key] = 1;
| - freed
| - freed
| - freed
== $x = $map[$key] = 1;
| - freed
| - freed
| - freed
== $map[$key] .= "x";
| - freed
| - freed
| - freed
== $x = $map[$key] ?? 1;
| - freed
| - freed
| - freed
== $map[$key] ??= 1;
| - freed
| - freed
| - freed
== if (isset($map[$key])) echo "set ";
set | - freed
set | - freed
set | - freed
== foreach ([1, 2] as $x) unset($map[$key]);
| - freed
| - freed
| - freed
== unset($map[new Key]);
- | - freed
- | - freed
- | - freed
== isset($map[new Key]);
- | - freed
- | - freed
- | - freed
== $map[new Key] = 1;
- | - freed
- | - freed
- | - freed
done
