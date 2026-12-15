--TEST--
Locale case transforms and Uzbek BGN transliteration
--FILE--
<?php
foreach ([
    'lt-Lower' => 'ÌÍĨ',
    'tr-Lower' => 'İI',
    'az-Upper' => 'iı',
    'el-Upper' => 'ά',
    'nl-Title' => 'ijssel ijMUIDEN',
    'tr-Title' => 'istanbul izmir',
    'Uzbek-Latin/BGN' => 'ғ Ғ ўзбек',
    'fr-Upper' => 'test',
    'nl-Lower' => 'IJ',
] as $id => $input) {
    var_dump(Transliterator::create($id)?->transliterate($input));
}
foreach (['Title', 'Any-Title', 'Any-Upper', 'Any-Lower', 'nl-Title'] as $id) {
    var_dump(Transliterator::create($id)->createInverse()?->id);
}
--EXPECT--
string(15) "i̇̀i̇́i̇̃"
string(3) "iı"
string(3) "İI"
string(2) "Α"
string(15) "IJssel IJmuiden"
string(16) "İstanbul İzmir"
string(14) "gh GH ū̆zbek"
NULL
NULL
string(5) "Lower"
string(9) "Any-Lower"
string(9) "Any-Lower"
string(9) "Any-Upper"
NULL
