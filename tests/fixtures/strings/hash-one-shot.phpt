--TEST--
hash() one-shot digests, binary output, CRC tables, seeds, secrets and invalid algorithms
--FILE--
<?php
$inputs = ['', 'a', 'abc', "Illuminate\\Support\\Once@App\\Foo::bar:42 (a, b)", str_repeat("\x00\xff", 37), str_repeat('0123456789abcdef', 33) . 'xyz'];
$algos = ['xxh128', 'xxh3', 'xxh64', 'xxh32', 'md5', 'sha1', 'sha256', 'sha512', 'sha3-512', 'whirlpool', 'crc32', 'crc32b', 'crc32c', 'adler32', 'fnv1a64', 'joaat', 'murmur3a', 'murmur3c', 'murmur3f', 'tiger192,4', 'haval256,5', 'snefru', 'gost', 'ripemd320', 'XXH128', 'Md5', 'SHA256', 'CRC32B'];
foreach ($algos as $algo) {
    $line = [];
    foreach ($inputs as $input) {
        $hex = hash($algo, $input);
        $raw = hash($algo, $input, true);
        if (bin2hex($raw) !== $hex) { echo "binary mismatch $algo\n"; }
        $line[] = $hex;
    }
    echo $algo, ' ', strlen($line[0]), ' ', md5(implode(',', $line)), ' ', $line[2], "\n";
}
for ($n = 0; $n < 70; $n++) { $s = substr(str_repeat('The quick brown fox jumps over the lazy dog. ', 2), 0, $n); echo hash('crc32b', $s), hash('crc32c', $s), hash('crc32', $s), ' '; if ($n % 7 == 6) echo "\n"; }
echo "\n";
var_dump(crc32('The quick brown fox') === hexdec(hash('crc32b', 'The quick brown fox')));
var_dump(md5('abc'), md5('abc', true) === hex2bin(md5('abc')), sha1('abc'), bin2hex(sha1('abc', true)));
var_dump(hash('xxh128', 'abc', false, ['seed' => 42]), hash('xxh3', 'abc', false, ['seed' => 42]), hash('xxh64', 'abc', false, ['seed' => 7]), hash('murmur3f', 'abc', false, ['seed' => 7]));
var_dump(hash('xxh128', 'abc', false, ['secret' => str_repeat('s', 136)]), hash('xxh3', 'abc', true, ['secret' => str_repeat('k', 300)]) !== '');
var_dump(hash('sha256', 'abc', false, ['seed' => 42]) === hash('sha256', 'abc'));
foreach ([fn() => hash('nope', 'x'), fn() => hash('', 'x'), fn() => hash('xxh128 ', 'x'), fn() => hash('xxh3', 'x', false, ['seed' => 1, 'secret' => str_repeat('s', 136)]), fn() => hash('xxh128', 'x', false, ['secret' => 'short']), fn() => hash('xxh3', 'x', false, ['seed' => 'str'])] as $case) {
    try { var_dump($case()); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
}
$ctx = hash_init('xxh128'); hash_update($ctx, 'ab'); hash_update($ctx, 'c'); var_dump(hash_final($ctx) === hash('xxh128', 'abc'));
$ctx = hash_init('crc32b'); hash_update($ctx, str_repeat('z', 100)); var_dump(hash_final($ctx) === hash('crc32b', str_repeat('z', 100)));
var_dump(hash_hmac('sha256', 'data', 'key'), hash_hmac('md5', 'data', 'key', true) === hex2bin(hash_hmac('md5', 'data', 'key')));
--EXPECTF--
xxh128 32 9b92a5243985bdd8aef24f0d3248a3a1 06b05ab6733a618578af5f94892f3950
xxh3 16 ec3876934d38899f7855cd690eedc484 78af5f94892f3950
xxh64 16 9cceb48e73642fbf720cae75a2fdea87 44bc2cf5ad770999
xxh32 8 43cd9a0fb9743e2666dc15140403b987 32d153ff
md5 32 04013b886bf5204d9fec0481644c606b 900150983cd24fb0d6963f7d28e17f72
sha1 40 c0533b280e1d2c324f5c823344ca9aa1 a9993e364706816aba3e25717850c26c9cd0d89d
sha256 64 62042a4d4402de08115b6b72a9956dc7 ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad
sha512 128 584a105d04df62ebddad8d873e631d73 ddaf35a193617abacc417349ae20413112e6fa4e89a97ea20a9eeee64b55d39a2192992a274fc1a836ba3c23a3feebbd454d4423643ce80e2a9ac94fa54ca49f
sha3-512 128 bd8f604655e22ce8e4ff9380937a6ebb b751850b1a57168a5693cd924b6b096e08f621827444f70d884f5d0240d2712e10e116e9192af3c91a7ec57647e3934057340b4cf408d5a56592f8274eec53f0
whirlpool 128 95a371d99515b08ba158f96e6b926e5c 4e2448a4c6f486bb16b6562c73b4020bf3043e3a731bce721ae1b303d97e6d4c7181eebdb6c57e277d0e34957114cbd6c797fc9d95d8b582d225292076d4eef5
crc32 8 50167976f36b8d423350171c870519a8 73bb8c64
crc32b 8 11082aa5ba47b4b0aae0d7d5b80f3058 352441c2
crc32c 8 63c6c44b8ba4d3e93d3a6ff986955cd7 364b3fb7
adler32 8 2bd2cbff2039da48c57f1c07206a6353 024d0127
fnv1a64 16 66ff31ab3f00a5b4659e9a94155a3693 e71fa2190541574b
joaat 8 65e1caf397f49d558c2215562a0ce6ee ed131f5b
murmur3a 8 0d3a25814ad394a412155ae848fcc57c b3dd93fa
murmur3c 32 0ad1793728b471ca1e96fa1452e1fd42 75cdc6d1a2b006a5a2b006a5a2b006a5
murmur3f 32 3c16af602f9bc0e82c073eb9d739cea1 b4963f3f3fad78673ba2744126ca2d52
tiger192,4 48 4f4ba2dde7e192c33046c982737bf617 538883c8fc5f28250299018e66bdf4fdb5ef7b65f2e91753
haval256,5 64 c4965082c1edf3ef782623a369f3aae7 976cd6254c337969e5913b158392a2921af16fca51f5601d486e0a9de01156e7
snefru 64 037b32bf2b0ab4a72f4959486b47e02c 7d033205647a2af3dc8339f6cb25643c33ebc622d32979c4b612b02c4903031b
gost 64 bd82fd223679de32b4c036eaedb5e00b f3134348c44fb1b2a277729e2285ebb5cb5e0f29c975bc753b70497c06a4d51d
ripemd320 80 c6087820657415a85f7cc734c4a121e7 de4c01b3054f8930a79d09ae738e92301e5a17085beffdc1b8d116713e74f82fa942d64cdbc4682d
XXH128 32 9b92a5243985bdd8aef24f0d3248a3a1 06b05ab6733a618578af5f94892f3950
Md5 32 04013b886bf5204d9fec0481644c606b 900150983cd24fb0d6963f7d28e17f72
SHA256 64 62042a4d4402de08115b6b72a9956dc7 ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad
CRC32B 8 11082aa5ba47b4b0aae0d7d5b80f3058 352441c2
000000000000000000000000 be047a60c4c21e9d909d64da dc6763c59426ea265b66d661 04082b0600c29bf3976d9574 000b625b92fe8395900a094f 09b92d39764592d7d11d4150 ad615b1b117bd392c04c0c7f 
6ca49ec6388beccc89162ceb 74d21c74ae1d513f1dc4e5d2 5f7e3064c46c03cc3a20c4cb a3ec1434fcca58985397359b 50a9f758ca0dde444d1e112f 09e98fac44f5f0d69f20b3e9 d0669508989e0fa417725d71 
1268e5b59266df01f91a03f6 c3118c346d3a9ac86d6ff8b1 c81b2a7c3bf9991e620b4468 2fa80ddda907a60a418272c9 f742952006e3d389f71adc28 b74574de537e5cf44c1c7a15 88b075e246675bb9b00a1c08 
31e954ea92b82655b20dda08 b283880c725265a97f6983ba e8053dcb5618b0efa724423d 8e5980b49e908bd2ef1198f6 d78ce11e02c3f57fce242f57 13b47ec75d497653a9c32060 0a1c70292f809c46f6547ba9 
29dcbf9862b19a7c1f4077e3 1127bd933af3fe6817f23db5 051e1ade29fb4ff8d797c8cf 88022e8c0b5e117a8f0c8684 61ec978dfe0eb267423243be 020315ed0c9061c71004d8f9 3163e78a11010661b1f0e279 
e430c69ce17ccce843aa5909 6f5b2d5717f083fab7ae3d53 1dd72139594bf4feb5a1e951 3dca28861748b4c2ca883eeb ff3dca2879f6c217bb8ae0a3 dc265a75b62d88c97c3d3235 b86ee9254fa887acfb8a9cff 
44b329ea82ef2ee6d5806008 414fa3392262040461ee9d45 519025e9190097b3bd2cf7ab 30eb05bcd39c5c25c4d69c04 7ce36ec2d15d18034c2fb655 e47d4615aae3361008e727e2 82e3e3f716bef076a0f85be1 
ca374b1925efd09a656d44b3 91a131ac28e1bfa0bc8e92a1 2d9c24ccb47747597ec1e621 749324ce622a6da784a3b845 7a11a3fc5608c8e7193ff18b bc13f8c99d9eaf31327f6185 0b68a6a9b0d589922e4f6236 
debf9c13a1a3e9ad90b32bb8 e86901dfdf1c2d37049644e8 198b3500895ecd60a0f42a82 1c7a80279660ae1829767e05 dd1e6c3905d2801abd646f48 b6b459210979e05864d63e54 3a0c8fe7ceefdc27b5729152 
315be8109911f9fe081e7ac5 915a5d0ff6b39e38e6431a47 79428889c80c7f6fd9305619 eb781ec767444b3275a2300a f7864533c7ab6e4d1195ae59 5e26153b720776e1074a54d8 3352518032cc2b33fdfc9a32 

bool(true)
string(32) "900150983cd24fb0d6963f7d28e17f72"
bool(true)
string(40) "a9993e364706816aba3e25717850c26c9cd0d89d"
string(40) "a9993e364706816aba3e25717850c26c9cd0d89d"
string(32) "4bc24859f045e0b4d8438def21bbdcc3"
string(16) "d8438def21bbdcc3"
string(16) "9e755206156676d7"
string(32) "6660e03884dff827d55f9449c6d9969b"

Warning: hash(): xxh3: Secret content exceeding 256 bytes discarded in %s on line 19
string(32) "42d23058767a303ffd6e986c28fac4d3"
bool(true)
bool(true)
ValueError: hash(): Argument #1 ($algo) must be a valid hashing algorithm
ValueError: hash(): Argument #1 ($algo) must be a valid hashing algorithm
ValueError: hash(): Argument #1 ($algo) must be a valid hashing algorithm
Error: xxh3: Only one of seed or secret is to be passed for initialization
Error: xxh128: Secret length must be >= 136 bytes, 5 bytes passed

Deprecated: hash(): Passing a seed of a type other than int is deprecated because it is ignored in %s on line 21
string(16) "eaf06c6480b2cd11"
bool(true)
bool(true)
string(64) "5031fe3d989c6d1537a013fa6e739da23463fdaec3b70137d828e36ace221bd0"
bool(true)
