--TEST--
DOMDocument XInclude with XML, text, fallback and missing resources
--FILE--
<?php
libxml_use_internal_errors(true);
$file = tempnam(sys_get_temp_dir(), 'xi');
try {
    file_put_contents($file, '<part>ok</part>');
    $doc = new DOMDocument();
    $doc->loadXML('<r/>');
    var_dump($doc->xinclude());
    $doc->loadXML('<r xmlns:x="http://www.w3.org/2001/XInclude">'
        . '<x:include href="'.$file.'"/>'
        . '<x:include href="'.$file.'" parse="text"/>'
        . '<x:include href="'.$file.'.missing"><x:fallback><f>fallback</f></x:fallback></x:include></r>');
    var_dump($doc->xinclude(LIBXML_NONET), $doc->documentElement->textContent, $doc->xinclude());
    $doc->loadXML('<r xmlns:x="http://www.w3.org/2001/XInclude"><x:include href="'.$file.'.missing"/></r>');
    var_dump($doc->xinclude(), libxml_get_last_error()->code);
} finally {
    unlink($file);
}
--EXPECT--
bool(false)
int(3)
string(25) "ok<part>ok</part>fallback"
bool(false)
int(-1)
int(1604)
