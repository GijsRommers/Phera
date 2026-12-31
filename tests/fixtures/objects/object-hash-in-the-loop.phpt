--TEST--
spl_object_hash() of plain, last, temporary and lazy objects, and its errors
--FILE--
<?php
namespace App;

class Item
{
    public function __construct(public string $name) {}

    public function __destruct()
    {
        echo "gone: $this->name\n";
    }
}

function same(object $object): void
{
    $hash = spl_object_hash($object);
    var_dump(strlen($hash), $hash === \spl_object_hash(object: $object));
    var_dump(hexdec(substr($hash, 0, 16)) === spl_object_id($object));
}

$item = new Item('kept');
for ($i = 0; $i < 3; $i++) {
    same($item);
}
var_dump(count(array_unique(array_map('spl_object_hash', [$item, $item, clone $item]))));

// The result replaces the last handle on the object.
$last = new Item('replaced');
$last = spl_object_hash($last);
var_dump(strlen($last));
var_dump(strlen(spl_object_hash(new Item('temporary'))));

// A lazy object stays as it is.
$class = new \ReflectionClass(Item::class);
$lazy = $class->newLazyGhost(function (Item $item) {
    echo "initialized\n";
    $item->__construct('lazy');
});
same($lazy);
var_dump($class->isUninitializedLazyObject($lazy));

foreach ([1, 'text', null, []] as $value) {
    try {
        spl_object_hash($value);
    } catch (\TypeError $error) {
        echo $error->getMessage(), "\n";
    }
}
try {
    spl_object_hash();
} catch (\ArgumentCountError $error) {
    echo $error->getMessage(), "\n";
}
try {
    spl_object_hash($item, 2);
} catch (\ArgumentCountError $error) {
    echo $error->getMessage(), "\n";
}
echo "end\n";
--EXPECT--
int(32)
bool(true)
bool(true)
int(32)
bool(true)
bool(true)
int(32)
bool(true)
bool(true)
gone: kept
int(2)
gone: replaced
int(32)
gone: temporary
int(32)
int(32)
bool(true)
bool(true)
bool(true)
spl_object_hash(): Argument #1 ($object) must be of type object, int given
spl_object_hash(): Argument #1 ($object) must be of type object, string given
spl_object_hash(): Argument #1 ($object) must be of type object, null given
spl_object_hash(): Argument #1 ($object) must be of type object, array given
spl_object_hash() expects exactly 1 argument, 0 given
spl_object_hash() expects exactly 1 argument, 2 given
end
gone: kept
