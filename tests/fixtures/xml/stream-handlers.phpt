--TEST--
XML dispatch respects changing handlers between chunks and keeps callback arguments alive
--EXTENSIONS--
xml
--INI--
memory_limit=16M
--FILE--
<?php
$p = xml_parser_create_ns('UTF-8', '|');
xml_parser_set_option($p, XML_OPTION_CASE_FOLDING, false);
xml_parse($p, '<root xmlns:p="urn:shop"><unused/>');
$items = [];
$text = '';
xml_set_element_handler($p, function ($parser, $name, $attributes) use (&$items) {
    $items[] = [$name, $attributes];
    try {
        xml_set_character_data_handler($parser, null);
    } catch (Error $e) {
        echo $e->getMessage(), "\n";
    }
}, null);
xml_set_character_data_handler($p, function ($parser, $part) use (&$text) {
    $text .= $part;
});
xml_parse($p, '<p:item id="a&amp;b">caf' . "\xc3");
xml_parse($p, "\xa9 &amp; tea</p:item><p:item id=\"2\"/>");
xml_set_element_handler($p, null, function ($parser, $name) {
    echo "end $name\n";
});
xml_set_character_data_handler($p, null);
xml_parser_set_option($p, XML_OPTION_CASE_FOLDING, true);
var_dump(xml_parse($p, '<other>ignored</other></root>', true));
echo json_encode($items), "\n", $text, "\n";

$p = xml_parser_create();
xml_set_default_handler($p, function ($parser, $part) { echo $part; });
xml_parse($p, '<r><x/>hello</r>', true);
echo "\n";
$p = xml_parser_create();
xml_parse_into_struct($p, '<r><x n="1">ok</x><x/></r>', $values, $index);
echo json_encode([$values[1], $index['X']]), "\n";
?>
--EXPECT--
Cannot change handlers while parsing
Cannot change handlers while parsing
end OTHER
end ROOT
int(1)
[["urn:shop|item",{"id":"a&b"}],["urn:shop|item",{"id":"2"}]]
café & tea
<r><x></x>hello</r>
[{"tag":"X","type":"complete","level":2,"attributes":{"N":"1"},"value":"ok"},[1,2]]
