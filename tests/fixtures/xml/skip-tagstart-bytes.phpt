--TEST--
XML_OPTION_SKIP_TAGSTART counts target-encoded bytes at each element event
--EXTENSIONS--
xml
--FILE--
<?php
foreach ([xml_parser_create(), xml_parser_create_ns()] as $p) {
    xml_set_element_handler($p, null, function ($p, $name) {
        echo $name, "\n";
    });
    xml_parser_set_option($p, XML_OPTION_SKIP_TAGSTART, 1);
    xml_parse($p, '<élem>text', false);
    xml_parser_set_option($p, XML_OPTION_SKIP_TAGSTART, 2);
    xml_parse($p, '</élem>', true);
}

foreach (['UTF-8', 'ISO-8859-1'] as $encoding) {
    $p = xml_parser_create_ns('UTF-8', '|');
    xml_parser_set_option($p, XML_OPTION_TARGET_ENCODING, $encoding);
    // Skip "URN:P|" and one byte of the local name. Leave attributes intact.
    xml_parser_set_option($p, XML_OPTION_SKIP_TAGSTART, 7);
    xml_set_element_handler($p, function ($p, $name, $attributes) {
        echo bin2hex($name), ' ', bin2hex(array_key_first($attributes)), "\n";
    }, function ($p, $name) {
        echo bin2hex($name), "\n";
    });
    xml_parse($p, '<p:élem xmlns:p="urn:p" état="ok"/>', true);
}

$p = xml_parser_create();
xml_parser_set_option($p, XML_OPTION_SKIP_TAGSTART, 1);
xml_parse_into_struct($p, '<élem><a/></élem>', $rows, $index);
foreach ($rows as $row) {
    echo $row['type'], '[', bin2hex($row['tag']), "]\n";
}
?>
--EXPECT--
LEM
LEM
a94c454d c3a9544154
a94c454d
4c454d e9544154
4c454d
open[a94c454d]
complete[]
close[a94c454d]
