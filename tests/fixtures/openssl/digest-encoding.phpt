--TEST--
OpenSSL digest names, binary output and lowercase hex agree with hash
--FILE--
<?php
$data = "\x00\xff\x80Phera\x00";
foreach ([
    'md5', 'ripemd160', 'sha1', 'sha224', 'sha256', 'sha384', 'sha512',
    'sha512-224', 'sha512-256', 'sha3-224', 'sha3-256', 'sha3-384', 'sha3-512',
] as $algo) {
    $expected = hash(str_replace('sha512-', 'sha512/', $algo), $data);
    $hex = openssl_digest($data, strtoupper($algo));
    $raw = openssl_digest($data, $algo, true);
    echo $algo, " ", strlen($raw), " ", (int)($hex === $expected && bin2hex($raw) === $hex), "\n";
}
foreach (['sHa-256', 'RSA-SHA256', "Sha256\0other"] as $alias) {
    var_dump(openssl_digest('', $alias) === hash('sha256', ''));
}
foreach (['224', '256'] as $bits) {
    var_dump(openssl_digest('', "sha-512/$bits") === hash("sha512/$bits", ''));
    var_dump(@openssl_digest('', "sha512/$bits"));
}
--EXPECT--
md5 16 1
ripemd160 20 1
sha1 20 1
sha224 28 1
sha256 32 1
sha384 48 1
sha512 64 1
sha512-224 28 1
sha512-256 32 1
sha3-224 28 1
sha3-256 32 1
sha3-384 48 1
sha3-512 64 1
bool(true)
bool(true)
bool(true)
bool(true)
bool(false)
bool(true)
bool(false)
