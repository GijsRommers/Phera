--TEST--
htmlspecialchars handles UTF-8 edits, block boundaries and expanding quotes
--FILE--
<?php
$s = str_repeat('a', 31) . "é<&\"'";
$copy = $s;
echo htmlspecialchars($s, ENT_QUOTES), "\n";
$s[31] = "\xff";
echo bin2hex(htmlspecialchars($s, ENT_QUOTES)), "\n";
echo htmlspecialchars($s, ENT_QUOTES | ENT_SUBSTITUTE), "\n";
$s[31] = "\xc3";
echo htmlspecialchars($s, ENT_QUOTES | ENT_HTML5), "\n";
echo htmlspecialchars($copy, ENT_NOQUOTES), "\n";
echo htmlspecialchars(str_repeat('b', 64) . "&amp;<>", ENT_QUOTES, 'UTF-8', false), "\n";
echo strlen(htmlspecialchars(str_repeat("'", 64), ENT_QUOTES)), "\n";
echo strlen(htmlspecialchars(str_repeat("'", 65), ENT_QUOTES)), "\n";
--EXPECT--
aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaé&lt;&amp;&quot;&#039;

aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa��&lt;&amp;&quot;&#039;
aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaé&lt;&amp;&quot;&apos;
aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaé&lt;&amp;"'
bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb&amp;&lt;&gt;
384
390
