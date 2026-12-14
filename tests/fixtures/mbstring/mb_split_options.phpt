--TEST--
mb_split() reuses literal patterns only with the same request options
--FILE--
<?php
function splitLines() {
    var_dump(mb_split('^', "a\nb"));
}
splitLines();
var_dump(mb_regex_set_options('m'));
splitLines();
var_dump(mb_regex_set_options('pr'));
splitLines();
var_dump(mb_regex_set_options(null));
--EXPECT--
array(1) {
  [0]=>
  string(3) "a
b"
}
string(2) "pr"
array(2) {
  [0]=>
  string(2) "a
"
  [1]=>
  string(1) "b"
}
string(2) "mr"
array(1) {
  [0]=>
  string(3) "a
b"
}
string(2) "pr"
