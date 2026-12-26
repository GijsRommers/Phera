--TEST--
PCRE byte runs preserve limits, keys, counts, errors and replacement syntax
--FILE--
<?php
$input = ['a' => "a--b123cd", 12 => '45', 20 => 'xy'];
var_dump(preg_filter('/[0-9]+/', '#', $input, 1, $count), $count);
echo preg_replace(['/[a-z]+/', '/[^A-Z]+/'], ['Q', ':'], $input['a'], -1, $count), " $count\n";
echo preg_replace('/\s+/', '_', "one \t\v\r\ntwo   three", 1, $count), " $count\n";
echo preg_replace('/[0-9]+/', '[$0]', 'a123b45', -1, $count), " $count\n";
echo preg_replace('/[0-9]+/U', 'x', 'abc123', -1, $count), " $count\n";
var_dump(preg_replace('/\w+/u', '_', "\xff"), preg_last_error());
echo bin2hex(preg_replace('/\W+/', "\0", "é\xff:abc_7\x80", -1, $count)), " $count ", preg_last_error(), "\n";
ini_set('pcre.backtrack_limit', '0');
var_dump(preg_replace('/[0-9]+/', '#', '123'), preg_last_error());
ini_restore('pcre.backtrack_limit');
var_dump(preg_replace('/[0-9]+/', '#', '123'), preg_last_error());
--EXPECT--
array(2) {
  ["a"]=>
  string(7) "a--b#cd"
  [12]=>
  string(1) "#"
}
int(2)
Q:Q:Q 5
one_two   three 1
a[123]b[45] 2
abcxxx 3
NULL
int(4)
006162635f3700 2 0
NULL
int(2)
string(1) "#"
int(0)
