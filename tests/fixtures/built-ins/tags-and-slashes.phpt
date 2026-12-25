--TEST--
strip_tags(), addslashes() and quotemeta() copy the text between special bytes
--FILE--
<?php
$texts = [
    'plain text', '', "a\0b", 'a < b and c > d', '<b>bold</b> and <i title="a > b">more</i>',
    "<a href='x\"y'>quoted</a> 'text' > \"here\"", 'open <b', '<!-- <b>comment</b> --> after',
    '<!doctype html>x', '<?php echo ">"; ?>code', '<?xml version="1.0" ?>xml', '<b<i>>nested</i>',
    '<br/><br />lines', "1+1=2? \\ [x] (\$y) ^*.",
];
foreach ($texts as $text) {
    foreach ([null, '<b><br>', ['a', 'i']] as $allowed) {
        echo json_encode(strip_tags($text, $allowed)), "\n";
    }
    echo json_encode([addslashes($text), quotemeta($text), stripslashes(addslashes($text)) === $text]), "\n";
}
--EXPECT--
"plain text"
"plain text"
"plain text"
["plain text","plain text",true]
""
""
""
["","",true]
"ab"
"ab"
"ab"
["a\\0b","a\u0000b",true]
"a < b and c > d"
"a < b and c > d"
"a < b and c > d"
["a < b and c > d","a < b and c > d",true]
"bold and more"
"<b>bold<\/b> and more"
"bold and <i title=\"a  b\">more<\/i>"
["<b>bold<\/b> and <i title=\\\"a > b\\\">more<\/i>","<b>bold<\/b> and <i title=\"a > b\">more<\/i>",true]
"quoted 'text' > \"here\""
"quoted 'text' > \"here\""
"<a href='x\"y'>quoted<\/a> 'text' > \"here\""
["<a href=\\'x\\\"y\\'>quoted<\/a> \\'text\\' > \\\"here\\\"","<a href='x\"y'>quoted<\/a> 'text' > \"here\"",true]
"open "
"open "
"open "
["open <b","open <b",true]
" after"
" after"
" after"
["<!-- <b>comment<\/b> --> after","<!-- <b>comment<\/b> --> after",true]
"x"
"x"
"x"
["<!doctype html>x","<!doctype html>x",true]
"code"
"code"
"code"
["<?php echo \\\">\\\"; ?>code","<\\?php echo \">\"; \\?>code",true]
"xml"
"xml"
"xml"
["<?xml version=\\\"1.0\\\" ?>xml","<\\?xml version=\"1\\.0\" \\?>xml",true]
"nested"
"nested"
"nested<\/i>"
["<b<i>>nested<\/i>","<b<i>>nested<\/i>",true]
"lines"
"<br\/><br \/>lines"
"lines"
["<br\/><br \/>lines","<br\/><br \/>lines",true]
"1+1=2? \\ [x] ($y) ^*."
"1+1=2? \\ [x] ($y) ^*."
"1+1=2? \\ [x] ($y) ^*."
["1+1=2? \\\\ [x] ($y) ^*.","1\\+1=2\\? \\\\ \\[x\\] \\(\\$y\\) \\^\\*\\.",true]
