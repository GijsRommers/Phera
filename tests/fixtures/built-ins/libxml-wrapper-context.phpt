--TEST--
XMLReader and XMLWriter open registered wrappers with the libxml stream context
--FILE--
<?php
class XmlTest {
    public $context;
    private $data = '<foo/>';

    function stream_open($path, $mode, $options, &$opened) {
        echo $mode, ' ', stream_context_get_options($this->context)['testxml']['key'], "\n";
        return true;
    }
    function stream_read($n) {
        $chunk = $this->data;
        $this->data = '';
        return $chunk;
    }
    function stream_eof() { return $this->data === ''; }
    function stream_write($data) { echo $data; return strlen($data); }
    function stream_stat() { return []; }
    function url_stat($path, $flags) { return []; }
}
stream_wrapper_register('testxml', XmlTest::class);
libxml_set_streams_context(stream_context_create(['testxml' => ['key' => 'ok']]));
$reader = new XMLReader;
var_dump($reader->open('testxml://file'), $reader->read(), $reader->name);
$writer = new XMLWriter;
var_dump($writer->openUri('testxml://file'));
$writer->startDocument();
$writer->writeElement('foo');
$writer->endDocument();
--EXPECT--
rb ok
bool(true)
bool(true)
string(3) "foo"
wb ok
bool(true)
<?xml version="1.0"?>
<foo/>
