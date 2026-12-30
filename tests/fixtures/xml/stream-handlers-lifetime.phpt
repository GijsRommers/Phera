--TEST--
XML parsers release callback objects in handler order regardless of registration order
--EXTENSIONS--
xml
--FILE--
<?php
class Handler {
    function __construct(private string $label) {}
    function __invoke(...$args) {}
    function __destruct() { echo $this->label, " "; }
}

function registerHandlers() {
    $p = xml_parser_create_ns();
    xml_set_end_namespace_decl_handler($p, new Handler('end-ns'));
    xml_set_processing_instruction_handler($p, new Handler('pi'));
    xml_set_element_handler($p, new Handler('start'), new Handler('end'));
    xml_set_character_data_handler($p, new Handler('text'));
    xml_set_default_handler($p, new Handler('default'));
    xml_set_start_namespace_decl_handler($p, new Handler('start-ns'));
    xml_set_notation_decl_handler($p, new Handler('notation'));
    xml_set_external_entity_ref_handler($p, new Handler('external'));
    xml_set_unparsed_entity_decl_handler($p, new Handler('unparsed'));
}

registerHandlers();
echo "done\n";
?>
--EXPECT--
start end text pi default unparsed notation external start-ns end-ns done
