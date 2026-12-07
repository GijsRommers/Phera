<?php
require __DIR__ . '/../support.php';
$r->setOption(Redis::OPT_SERIALIZER, Redis::SERIALIZER_PHP);
check(fn() => $r->getOption(Redis::OPT_SERIALIZER));
$r->setOption(Redis::OPT_PREFIX, $p);

$obj = new stdClass();
$obj->name = 'phera';
$obj->count = 3;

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
    [1, 2, 3],
    ['nested' => [1, true, false, null, 'x' => "z\0y"]],
];

foreach ($values as $value) {
    check(fn() => $r->set('k', $value));
    check(fn() => $r->get('k'));
    check(fn() => $r->hSet('h', 'f', $value));
    check(fn() => $r->hGet('h', 'f'));
    check(fn() => $r->_serialize($value));
    check(fn() => $r->_unserialize($r->_serialize($value)));
    check(fn() => $r->_pack($value));
    check(fn() => $r->_unpack($r->_pack($value)));
}

$summarize = static fn($v) => $v instanceof stdClass
    ? [get_class($v), get_object_vars($v), $v == $obj, $v !== $obj]
    : $v;
check(fn() => $r->set('k', $obj));
check(fn() => $summarize($r->get('k')));
check(fn() => $r->hSet('h', 'f', $obj));
check(fn() => $summarize($r->hGet('h', 'f')));
check(fn() => $r->_serialize($obj));
check(fn() => $summarize($r->_unserialize($r->_serialize($obj))));
check(fn() => $r->_pack($obj));
check(fn() => $summarize($r->_unpack($r->_pack($obj))));

check(fn() => $r->mSet(['m1' => ['a' => 1], 'm2' => false, 'm3' => null]));
check(fn() => $r->mGet(['m1', 'm2', 'm3', 'missing']));

$r->del('h', 'l');
check(fn() => $r->hMSet('h', ['a' => [1, 2], 'b' => false, 'c' => null]));
check(fn() => $r->hGetAll('h'));
check(fn() => $r->rPush('l', ['first' => 1], false, "bin\0val"));
check(fn() => $r->lRange('l', 0, -1));
check(fn() => $r->lPop('l'));

// Raw non-serialized bytes stored with SERIALIZER_NONE fall back cleanly on read.
$r->setOption(Redis::OPT_SERIALIZER, Redis::SERIALIZER_NONE);
check(fn() => $r->set('raw', 'plain-text'));
check(fn() => $r->set('empty', ''));
$r->setOption(Redis::OPT_SERIALIZER, Redis::SERIALIZER_PHP);
check(fn() => $r->get('raw'));
check(fn() => $r->get('empty'));
check(fn() => $r->_unpack('plain-text'));
check(fn() => $r->_unserialize('plain-text'));

$r->del('k', 'h', 'l', 'm1', 'm2', 'm3', 'raw', 'empty');
$r->setOption(Redis::OPT_PREFIX, '');
$r->setOption(Redis::OPT_SERIALIZER, Redis::SERIALIZER_NONE);
finish();
