--TEST--
A live DOM list follows elements that lose their namespace during iteration
--FILE--
<?php
// Removing a declaration takes the namespace of the elements that used it.
function walk(string $label, DOMDocument $document, DOMNodeList $list, string $uri, string $prefix): void {
    echo $label, ":\n";
    foreach ($list as $index => $node) {
        echo '  ', $index, ' ', $node->nodeName, ' of ', $list->length, "\n";
        if ($index === 0) {
            $document->documentElement->removeAttributeNS($uri, $prefix);
        }
    }
    echo '  left ', $list->length, "\n";
}

function document(string $xml): DOMDocument {
    $document = new DOMDocument;
    $document->loadXML($xml);
    return $document;
}

$sources = [
    ['<r xmlns:p="urn:p"><p:a/><p:b/></r>', 'urn:p', 'p'],
    ['<r xmlns:p="urn:p"><a/><p:a/><p:a><p:b/></p:a></r>', 'urn:p', 'p'],
    ['<r xmlns="urn:d"><a/><b/><a xmlns="urn:e"/></r>', 'urn:d', ''],
];
foreach ($sources as [$xml, $uri, $prefix]) {
    foreach ([[$uri, '*'], [$uri, 'a'], [null, '*'], [null, 'a'], ['*', 'a']] as [$filter, $name]) {
        foreach ([false, true] as $element) {
            $document = document($xml);
            $scope = $element ? $document->documentElement : $document;
            $list = $scope->getElementsByTagNameNS($filter, $name);
            walk(var_export($filter, true) . " $name " . ($element ? 'element' : 'document'), $document, $list, $uri, $prefix);
        }
    }
    $document = document($xml);
    walk('by name', $document, $document->getElementsByTagName('a'), $uri, $prefix);
}

// A change of prefix or of an attribute leaves the list as it was.
$document = document('<r xmlns:p="urn:p"><p:a/><p:a/></r>');
$list = $document->getElementsByTagNameNS('urn:p', 'a');
foreach ($list as $index => $node) {
    $node->prefix = 'x';
    $node->setAttributeNS('urn:q', 'q:k', 'v');
    echo $index, ' ', $node->nodeName, "\n";
}
echo $document->saveXML($document->documentElement), "\n";
--EXPECT--
'urn:p' * document:
  0 p:a of 2
  left 0
'urn:p' * element:
  0 p:a of 2
  left 0
'urn:p' a document:
  0 p:a of 1
  left 0
'urn:p' a element:
  0 p:a of 1
  left 0
NULL * document:
  0 r of 1
  1 a of 3
  2 b of 3
  left 3
NULL * element:
  left 0
NULL a document:
  left 0
NULL a element:
  left 0
'*' a document:
  0 p:a of 1
  left 1
'*' a element:
  0 p:a of 1
  left 1
by name:
  0 p:a of 1
  left 1
'urn:p' * document:
  0 p:a of 3
  left 0
'urn:p' * element:
  0 p:a of 3
  left 0
'urn:p' a document:
  0 p:a of 2
  left 0
'urn:p' a element:
  0 p:a of 2
  left 0
NULL * document:
  0 r of 2
  1 a of 5
  2 a of 5
  3 a of 5
  4 b of 5
  left 5
NULL * element:
  0 a of 1
  1 a of 4
  2 a of 4
  3 b of 4
  left 4
NULL a document:
  0 a of 1
  1 a of 3
  2 a of 3
  left 3
NULL a element:
  0 a of 1
  1 a of 3
  2 a of 3
  left 3
'*' a document:
  0 a of 3
  1 a of 3
  2 a of 3
  left 3
'*' a element:
  0 a of 3
  1 a of 3
  2 a of 3
  left 3
by name:
  0 a of 3
  1 a of 3
  2 a of 3
  left 3
'urn:d' * document:
  0 r of 3
  left 0
'urn:d' * element:
  0 a of 2
  left 0
'urn:d' a document:
  0 a of 1
  left 0
'urn:d' a element:
  0 a of 1
  left 0
NULL * document:
  left 0
NULL * element:
  left 0
NULL a document:
  left 0
NULL a element:
  left 0
'*' a document:
  0 a of 2
  1 a of 2
  left 2
'*' a element:
  0 a of 2
  1 a of 2
  left 2
by name:
  0 a of 2
  1 a of 2
  left 2
0 x:a
1 x:a
<r xmlns:p="urn:p"><x:a xmlns:x="urn:p" xmlns:q="urn:q" q:k="v"/><x:a xmlns:x="urn:p" xmlns:q="urn:q" q:k="v"/></r>
