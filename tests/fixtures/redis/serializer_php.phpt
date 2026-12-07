--TEST--
Redis::SERIALIZER_PHP serializes and unserializes PHP values, objects, binary bytes, and prefix
--FILE--
<?php
class RedisPayload {
    public int $id = 7;
    private string $secret = 'ok';
    protected array $tags = ['a', 'b'];
}

$r = new Redis();
var_dump($r->getOption(Redis::OPT_SERIALIZER));
var_dump($r->setOption(Redis::OPT_SERIALIZER, Redis::SERIALIZER_PHP));
var_dump($r->getOption(Redis::OPT_SERIALIZER));
var_dump($r->setOption(Redis::OPT_PREFIX, 'cache:'));
var_dump($r->_prefix('user:1'));

$values = [
    null,
    false,
    true,
    0,
    42,
    -17,
    1.5,
    '',
    'hello',
    "a\0b\xFFc",
    [],
    ['k' => [1, false, null, 'bin' => "x\0y"]],
    new stdClass(),
    new RedisPayload(),
];

foreach ($values as $i => $v) {
    $encoded = $r->_serialize($v);
    $decoded = $r->_unserialize($encoded);
    $packed = $r->_pack($v);
    $unpacked = $r->_unpack($packed);
    var_dump($i, $encoded === serialize($v), $packed === $encoded, $decoded == $v, gettype($decoded) === gettype($v), $unpacked == $v);
}

// Invalid serialized payloads: _unpack falls back to raw string; _unserialize throws RedisException
foreach (['', 'plain', '123', 's:99:"truncated";'] as $bad) {
    var_dump($r->_unpack($bad) === $bad);
    try {
        $r->_unserialize($bad);
        echo "UNEXPECTED\n";
    } catch (RedisException $e) {
        echo "THREW: ", $e->getMessage(), "\n";
    }
}
?>
--EXPECT--
int(0)
bool(true)
int(1)
bool(true)
string(12) "cache:user:1"
int(0)
bool(true)
bool(true)
bool(true)
bool(true)
bool(true)
int(1)
bool(true)
bool(true)
bool(true)
bool(true)
bool(true)
int(2)
bool(true)
bool(true)
bool(true)
bool(true)
bool(true)
int(3)
bool(true)
bool(true)
bool(true)
bool(true)
bool(true)
int(4)
bool(true)
bool(true)
bool(true)
bool(true)
bool(true)
int(5)
bool(true)
bool(true)
bool(true)
bool(true)
bool(true)
int(6)
bool(true)
bool(true)
bool(true)
bool(true)
bool(true)
int(7)
bool(true)
bool(true)
bool(true)
bool(true)
bool(true)
int(8)
bool(true)
bool(true)
bool(true)
bool(true)
bool(true)
int(9)
bool(true)
bool(true)
bool(true)
bool(true)
bool(true)
int(10)
bool(true)
bool(true)
bool(true)
bool(true)
bool(true)
int(11)
bool(true)
bool(true)
bool(true)
bool(true)
bool(true)
int(12)
bool(true)
bool(true)
bool(true)
bool(true)
bool(true)
int(13)
bool(true)
bool(true)
bool(true)
bool(true)
bool(true)
bool(true)
THREW: Invalid serialized data, or unserialization error
bool(true)
THREW: Invalid serialized data, or unserialization error
bool(true)
THREW: Invalid serialized data, or unserialization error
bool(true)
THREW: Invalid serialized data, or unserialization error
