--TEST--
htmlspecialchars(), number_format(), base64_decode() and round() at their edges
--FILE--
<?php
foreach (['a & b', '&amp; &lt; &unknown; &#39; &#x27; &#xZ; &', "'\"<>", "caf\u{e9} <b>", "bad \xff byte", '&' . str_repeat('a', 40) . ';'] as $text) {
    var_dump(htmlspecialchars($text), htmlspecialchars($text, ENT_NOQUOTES, 'UTF-8', false), htmlspecialchars($text, ENT_COMPAT | ENT_SUBSTITUTE));
}
echo number_format(1234567.891, 2), number_format(-0.4), number_format(1234.5678, 3, ',', '.'), number_format(999.999, 2, '', ''), number_format(12345, -2), "\n";
foreach (['YQ==', 'YWI=', 'YWJj', 'YQ', 'Y Q = =', 'Y*Q', '=YQ', 'YQ==YQ==', ''] as $text) {
    var_dump(base64_decode($text), base64_decode($text, true));
}
foreach ([[1.955, 2], [5.055, 2], [-0.5, 0], [1234567, -3], [0.285, 2], [1e20, 2], [NAN, 1]] as [$number, $places]) {
    var_dump(round($number, $places));
}
var_dump(bin2hex("\0\x7f\xff"), addslashes("a'b\"c\\d\0e"), quotemeta('1+1=2?'), is_numeric(' 1'), is_numeric('1 '), is_numeric('1e5x'), is_numeric('.'), is_numeric('-.5'));
var_dump(preg_quote('Hello.World?[1]#', '#'), preg_quote('plain'), preg_quote("\0"));
var_dump(get_debug_type(new class {}), get_debug_type(new class extends ArrayObject {}), get_debug_type(1.5), get_debug_type(STDIN));
--EXPECT--
string(9) "a &amp; b"
string(9) "a &amp; b"
string(9) "a &amp; b"
string(69) "&amp;amp; &amp;lt; &amp;unknown; &amp;#39; &amp;#x27; &amp;#xZ; &amp;"
string(53) "&amp; &lt; &amp;unknown; &#39; &#x27; &amp;#xZ; &amp;"
string(69) "&amp;amp; &amp;lt; &amp;unknown; &amp;#39; &amp;#x27; &amp;#xZ; &amp;"
string(20) "&#039;&quot;&lt;&gt;"
string(10) "'"&lt;&gt;"
string(15) "'&quot;&lt;&gt;"
string(15) "café &lt;b&gt;"
string(15) "café &lt;b&gt;"
string(15) "café &lt;b&gt;"
string(12) "bad � byte"
string(0) ""
string(12) "bad � byte"
string(46) "&amp;aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa;"
string(46) "&amp;aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa;"
string(46) "&amp;aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa;"
1,234,567.8901.234,56810000012,300
string(1) "a"
string(1) "a"
string(2) "ab"
string(2) "ab"
string(3) "abc"
string(3) "abc"
string(1) "a"
string(1) "a"
string(1) "a"
string(1) "a"
string(1) "a"
bool(false)
string(1) "a"
bool(false)
string(3) "a"
bool(false)
string(0) ""
string(0) ""
float(1.96)
float(5.06)
float(-1)
float(1235000)
float(0.29)
float(1.0E+20)
float(NAN)
string(6) "007fff"
string(13) "a\'b\"c\\d\0e"
string(8) "1\+1=2\?"
bool(true)
bool(true)
bool(false)
bool(false)
bool(true)
string(21) "Hello\.World\?\[1\]\#"
string(5) "plain"
string(4) "\000"
string(15) "class@anonymous"
string(21) "ArrayObject@anonymous"
string(5) "float"
string(17) "resource (stream)"
