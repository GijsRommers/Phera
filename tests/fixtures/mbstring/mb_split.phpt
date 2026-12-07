--TEST--
mb_split() splits multibyte strings using raw regex patterns and mb_regex_encoding()
--FILE--
<?php
// Laravel Str::studly / Str::headline / Str::words whitespace patterns
var_dump(mb_split('\s+', 'foo  bar	baz
qux'));
var_dump(mb_split('\s+', "hello\u{00A0}world\u{3000}php"));

// Limit behavior: <0 unlimited, 0 and 1 return [$string], N>1 caps pieces
var_dump(mb_split('\s+', 'foo  bar baz', -1));
var_dump(mb_split('\s+', 'foo  bar baz', 0));
var_dump(mb_split('\s+', 'foo  bar baz', 1));
var_dump(mb_split('\s+', 'foo  bar baz', 2));
var_dump(mb_split('\s+', 'foo  bar baz', 3));

// Lookahead / Unicode property patterns (Laravel Str::ucsplit style)
var_dump(mb_split('(?=\p{Lu})', 'fooBarBaz'));
var_dump(mb_split('(?<!^)(?=[A-Z])', 'FooBarBaz'));

// Empty string, empty pattern, zero-length matches, multibyte literals
var_dump(mb_split(',', ''));
var_dump(mb_split('', 'aé日😀b'));
var_dump(mb_split('a*', 'abaa'));
var_dump(mb_split('é', 'aébéc'));

// Invalid UTF-8 returns false without warning
var_dump(mb_split(',', "a\xFF,b"));
var_dump(mb_split("\xFF", "a\xFFb"));

// Invalid regex returns false and emits a warning
var_dump(@mb_split('(', 'abc'));

// Honors mb_regex_encoding()
var_dump(mb_regex_encoding());
var_dump(mb_regex_encoding('ISO-8859-1'));
var_dump(mb_regex_encoding());
var_dump(mb_split("\xE9", "a\xE9b\xE9c"));
var_dump(mb_regex_encoding('UTF-8'));
?>
--EXPECT--
array(4) {
  [0]=>
  string(3) "foo"
  [1]=>
  string(3) "bar"
  [2]=>
  string(3) "baz"
  [3]=>
  string(3) "qux"
}
array(3) {
  [0]=>
  string(5) "hello"
  [1]=>
  string(5) "world"
  [2]=>
  string(3) "php"
}
array(3) {
  [0]=>
  string(3) "foo"
  [1]=>
  string(3) "bar"
  [2]=>
  string(3) "baz"
}
array(1) {
  [0]=>
  string(12) "foo  bar baz"
}
array(1) {
  [0]=>
  string(12) "foo  bar baz"
}
array(2) {
  [0]=>
  string(3) "foo"
  [1]=>
  string(7) "bar baz"
}
array(3) {
  [0]=>
  string(3) "foo"
  [1]=>
  string(3) "bar"
  [2]=>
  string(3) "baz"
}
array(3) {
  [0]=>
  string(3) "foo"
  [1]=>
  string(3) "Bar"
  [2]=>
  string(3) "Baz"
}
array(3) {
  [0]=>
  string(3) "Foo"
  [1]=>
  string(3) "Bar"
  [2]=>
  string(3) "Baz"
}
array(1) {
  [0]=>
  string(0) ""
}
array(1) {
  [0]=>
  string(11) "aé日😀b"
}
array(3) {
  [0]=>
  string(0) ""
  [1]=>
  string(1) "b"
  [2]=>
  string(0) ""
}
array(3) {
  [0]=>
  string(1) "a"
  [1]=>
  string(1) "b"
  [2]=>
  string(1) "c"
}
bool(false)
bool(false)
bool(false)
string(5) "UTF-8"
bool(true)
string(10) "ISO-8859-1"
array(3) {
  [0]=>
  string(1) "a"
  [1]=>
  string(1) "b"
  [2]=>
  string(1) "c"
}
bool(true)
