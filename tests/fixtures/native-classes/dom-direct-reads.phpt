--TEST--
DOM properties and methods read without the general path
--FILE--
<?php
set_error_handler(function ($level, $message) { echo "[$message]\n"; return true; });
function show(mixed $value): string {
    return match (true) {
        $value instanceof DOMNode, $value instanceof Dom\Node => get_class($value) . '(' . $value->nodeName . ')',
        $value instanceof DOMNameSpaceNode => 'namespace(' . $value->nodeName . ')',
        is_object($value) => get_class($value) . '[' . count($value) . ']',
        default => var_export($value, true),
    };
}
const NAMES = ['nodeName', 'nodeValue', 'nodeType', 'parentNode', 'parentElement', 'childNodes', 'firstChild', 'lastChild',
    'previousSibling', 'nextSibling', 'attributes', 'isConnected', 'ownerDocument', 'namespaceURI', 'prefix', 'localName',
    'textContent', 'doctype', 'documentElement', 'firstElementChild', 'lastElementChild', 'childElementCount',
    'previousElementSibling', 'nextElementSibling', 'tagName', 'className', 'id', 'name', 'value', 'specified', 'ownerElement',
    'data', 'length', 'wholeText', 'target', 'publicId', 'systemId', 'children', 'innerHTML', 'body', 'head', 'title', 'missing'];
function every(object $node, array $except = []): void {
    $row = [];
    foreach (NAMES as $name) {
        // Each name is its own place in the code, read more than once.
        static $readers = [];
        $readers[$name] ??= eval("return static fn(\$n) => \$n->$name;");
        if (in_array($name, $except) || !isset($node->$name) && !property_exists($node, $name)) {
            continue;
        }
        $first = $readers[$name]($node);
        $again = $readers[$name]($node);
        $row[] = $name . '=' . show($first) . ($first === $again || is_object($first) && count_like($first) ? '' : ' CHANGED');
    }
    echo get_class($node), ': ', implode(' ', $row), "\n";
}
function count_like(object $value): bool { return $value instanceof Countable; }

$xml = new DOMDocument;
$xml->loadXML('<!DOCTYPE r [<!ATTLIST e d CDATA "default">]><r xmlns="urn:d" xmlns:p="urn:p" id="x"><p:e class="a b" p:k="v">one<![CDATA[two]]></p:e><!--c--><?go now?><e/>tail</r>');
every($xml);
foreach ((new DOMXPath($xml))->query('//node() | //@* | //namespace::*') as $node) {
    if (!$node instanceof DOMNameSpaceNode) every($node, $node instanceof DOMAttr ? ['previousSibling', 'nextSibling'] : []);
}
$html = Dom\HTMLDocument::createFromString('<!DOCTYPE html><title>T</title><p id=i class=c>a<b>b</b></p>', LIBXML_NOERROR);
every($html->body->firstChild, ['nodeValue']);
echo $html->nodeName, ' ', show($html->documentElement), ' ', show($html->body), "\n";
$element = $html->body->firstChild;
var_dump($element->getAttribute('ID'), $element->getAttribute('nope'), $element->hasAttribute('Class'), $element->hasAttribute('x'));

echo "-- identity\n";
$root = $xml->documentElement;
$child = $root->firstChild;
var_dump($child === $root->firstChild, $child->parentNode === $root, $child->ownerDocument === $xml, $root->childNodes === $root->childNodes);
$weak = WeakReference::create($child);
$id = spl_object_id($child);
unset($child);
var_dump($weak->get());
$child = $root->firstChild;
var_dump(spl_object_id($child) === $id);
unset($child, $weak);
for ($node = $root->firstChild, $first = spl_object_id($node); $node; $node = $node->nextSibling) {
    $seen[spl_object_id($node)] = true;
}
var_dump(isset($seen[$first]), count($seen));   // only two are ever alive

echo "-- isset and empty\n";
$empty = $xml->createElement('empty');
var_dump(isset($empty->firstChild), isset($empty->nodeName), empty($empty->nodeName), empty($empty->textContent), isset($empty->nope),
    $empty->firstChild ?? 'none', $empty->firstChild?->nodeName, $empty->parentNode);
echo show($empty->nope), "\n";

echo "-- subclasses\n";
class Plain extends DOMElement {
    public $note = 'declared';
    public array $seen = [];
    private $secret = 's';
    function secret() { return $this->secret; }
    function walk() { $names = []; for ($c = $this->firstChild; $c; $c = $c->nextSibling) $names[] = $c->nodeName; return $names; }
}
class Magic extends DOMElement {
    public function __get($name) { echo "get $name\n"; return "magic $name"; }
    public function __isset($name) { echo "isset $name\n"; return $name === 'virtual'; }
}
class Loud extends DOMText {
    public function __destruct() { echo "destroy ", $this->nodeName, "\n"; }
}
class Covered extends DOMElement { public string $textContent = 'own'; public $own = 'mine'; }
foreach (['Plain', 'Magic', 'Covered'] as $class) {
    $document = new DOMDocument;
    $document->registerNodeClass('DOMElement', $class);
    $document->loadXML('<r a="1"><x>t</x><y/></r>');
    $root = $document->documentElement;
    for ($round = 0; $round < 3; $round++) {
        echo get_class($root), ' ', $root->nodeName, ' ', show($root->firstChild), ' ', show($root->childNodes), ' ', show($root->textContent), ' ';
        echo show($root->missing), ' ', var_export(isset($root->virtual), true), ' ', var_export(isset($root->firstChild), true), "\n";
    }
    if ($root instanceof Plain) {
        $root->note .= '!';
        $root->seen[] = 1;
        $root->dynamic = 'added';
        echo $root->note, count($root->seen), $root->dynamic, $root->secret(), implode(',', $root->walk()), "\n";
        echo $document->documentElement->note, "\n";
        try { echo $root->secret; } catch (Error $e) { echo $e->getMessage(), "\n"; }
    }
    if ($root instanceof Covered) echo $root->own, "\n";
}
$document = new DOMDocument;
$document->registerNodeClass('DOMText', 'Loud');
$document->loadXML('<r>a<x/>b</r>');
$root = $document->documentElement;
echo "read\n"; $root->firstChild; echo "after read\n";
$text = $root->firstChild; $text = $root->lastChild; echo "replaced\n"; unset($text); echo "end\n";

echo "-- changes\n";
$document = new DOMDocument;
$document->loadXML('<r><a><b><c/></b></a><d/></r>');
$root = $document->documentElement;
$b = $root->firstChild->firstChild; $c = $b->firstChild; $list = $root->childNodes; $all = $document->getElementsByTagName('*');
echo $list->length, $all->length, $list->count(), show($list->item(1)), show($list->item(5)), "\n";
$root->removeChild($root->firstChild);
echo show($b->parentNode), ' ', show($c->parentNode), ' ', show($b->isConnected), ' ', $list->length, $all->length, show($all->item(1)), "\n";
$root->appendChild($c); unset($b);
echo show($c->parentNode), show($c->previousSibling), $list->length, show($c->nextSibling), "\n";
foreach ($all as $i => $node) { echo $i, $node->nodeName; if ($i < 3) $root->appendChild($document->createElement("n$i")); } echo "\n";
foreach ([-1, PHP_INT_MAX, '1', 1.0, 1.5] as $index) try { echo show($list->item($index)), ' '; } catch (Throwable $e) { echo $e->getMessage(), ' '; } echo "\n";
foreach (["a\0b", "\xFF", 12] as $name) try { echo $document->getElementsByTagName($name)->length, ' ', show($root->getAttribute($name)), ' '; } catch (Throwable $e) { echo $e->getMessage(), ' '; } echo "\n";
$raw = (new ReflectionClass('DOMElement'))->newInstanceWithoutConstructor();
foreach ([fn() => $raw->nodeName, fn() => $raw->firstChild, fn() => (new DOMNodeList)->item(0)] as $f) {
    try { var_dump($f()); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
}
$copy = clone $root; echo show($copy->firstChild), show($copy->parentNode), "\n";
try { $root->firstChild = null; } catch (Error $e) { echo $e->getMessage(), "\n"; }
--EXPECT--
DOMDocument: nodeName='#document' nodeValue=NULL nodeType=9 parentNode=NULL parentElement=NULL childNodes=DOMNodeList[2] firstChild=DOMDocumentType(r) lastChild=DOMElement(r) previousSibling=NULL nextSibling=NULL attributes=NULL isConnected=true ownerDocument=NULL namespaceURI=NULL prefix='' localName=NULL textContent='onetwotail' doctype=DOMDocumentType(r) documentElement=DOMElement(r) firstElementChild=DOMElement(r) lastElementChild=DOMElement(r) childElementCount=1
DOMElement: nodeName='r' nodeValue='onetwotail' nodeType=1 parentNode=DOMDocument(#document) parentElement=NULL childNodes=DOMNodeList[5] firstChild=DOMElement(p:e) lastChild=DOMText(#text) previousSibling=DOMDocumentType(r) nextSibling=NULL attributes=DOMNamedNodeMap[1] isConnected=true ownerDocument=DOMDocument(#document) namespaceURI='urn:d' prefix='' localName='r' textContent='onetwotail' firstElementChild=DOMElement(p:e) lastElementChild=DOMElement(e) childElementCount=2 previousElementSibling=NULL nextElementSibling=NULL tagName='r' className='' id='x'
DOMAttr: nodeName='id' nodeValue='x' nodeType=2 parentNode=DOMElement(r) parentElement=DOMElement(r) childNodes=DOMNodeList[1] firstChild=DOMText(#text) lastChild=DOMText(#text) attributes=NULL isConnected=true ownerDocument=DOMDocument(#document) namespaceURI=NULL prefix='' localName='id' textContent='x' name='id' value='x' specified=true ownerElement=DOMElement(r)
DOMElement: nodeName='p:e' nodeValue='onetwo' nodeType=1 parentNode=DOMElement(r) parentElement=DOMElement(r) childNodes=DOMNodeList[2] firstChild=DOMText(#text) lastChild=DOMCdataSection(#cdata-section) previousSibling=NULL nextSibling=DOMComment(#comment) attributes=DOMNamedNodeMap[2] isConnected=true ownerDocument=DOMDocument(#document) namespaceURI='urn:p' prefix='p' localName='e' textContent='onetwo' firstElementChild=NULL lastElementChild=NULL childElementCount=0 previousElementSibling=NULL nextElementSibling=DOMElement(e) tagName='p:e' className='a b' id=''
DOMAttr: nodeName='class' nodeValue='a b' nodeType=2 parentNode=DOMElement(p:e) parentElement=DOMElement(p:e) childNodes=DOMNodeList[1] firstChild=DOMText(#text) lastChild=DOMText(#text) attributes=NULL isConnected=true ownerDocument=DOMDocument(#document) namespaceURI=NULL prefix='' localName='class' textContent='a b' name='class' value='a b' specified=true ownerElement=DOMElement(p:e)
DOMAttr: nodeName='p:k' nodeValue='v' nodeType=2 parentNode=DOMElement(p:e) parentElement=DOMElement(p:e) childNodes=DOMNodeList[1] firstChild=DOMText(#text) lastChild=DOMText(#text) attributes=NULL isConnected=true ownerDocument=DOMDocument(#document) namespaceURI='urn:p' prefix='p' localName='k' textContent='v' name='k' value='v' specified=true ownerElement=DOMElement(p:e)
DOMText: nodeName='#text' nodeValue='one' nodeType=3 parentNode=DOMElement(p:e) parentElement=DOMElement(p:e) childNodes=DOMNodeList[0] firstChild=NULL lastChild=NULL previousSibling=NULL nextSibling=DOMCdataSection(#cdata-section) attributes=NULL isConnected=true ownerDocument=DOMDocument(#document) namespaceURI=NULL prefix='' localName=NULL textContent='one' previousElementSibling=NULL nextElementSibling=NULL data='one' length=3 wholeText='onetwo'
DOMCdataSection: nodeName='#cdata-section' nodeValue='two' nodeType=4 parentNode=DOMElement(p:e) parentElement=DOMElement(p:e) childNodes=DOMNodeList[0] firstChild=NULL lastChild=NULL previousSibling=DOMText(#text) nextSibling=NULL attributes=NULL isConnected=true ownerDocument=DOMDocument(#document) namespaceURI=NULL prefix='' localName=NULL textContent='two' previousElementSibling=NULL nextElementSibling=NULL data='two' length=3 wholeText='onetwo'
DOMComment: nodeName='#comment' nodeValue='c' nodeType=8 parentNode=DOMElement(r) parentElement=DOMElement(r) childNodes=DOMNodeList[0] firstChild=NULL lastChild=NULL previousSibling=DOMElement(p:e) nextSibling=DOMProcessingInstruction(go) attributes=NULL isConnected=true ownerDocument=DOMDocument(#document) namespaceURI=NULL prefix='' localName=NULL textContent='c' previousElementSibling=DOMElement(p:e) nextElementSibling=DOMElement(e) data='c' length=1
DOMProcessingInstruction: nodeName='go' nodeValue='now' nodeType=7 parentNode=DOMElement(r) parentElement=DOMElement(r) childNodes=DOMNodeList[0] firstChild=NULL lastChild=NULL previousSibling=DOMComment(#comment) nextSibling=DOMElement(e) attributes=NULL isConnected=true ownerDocument=DOMDocument(#document) namespaceURI=NULL prefix='' localName=NULL textContent='now' data='now' target='go'
DOMElement: nodeName='e' nodeValue='' nodeType=1 parentNode=DOMElement(r) parentElement=DOMElement(r) childNodes=DOMNodeList[0] firstChild=NULL lastChild=NULL previousSibling=DOMProcessingInstruction(go) nextSibling=DOMText(#text) attributes=DOMNamedNodeMap[0] isConnected=true ownerDocument=DOMDocument(#document) namespaceURI='urn:d' prefix='' localName='e' textContent='' firstElementChild=NULL lastElementChild=NULL childElementCount=0 previousElementSibling=DOMElement(p:e) nextElementSibling=NULL tagName='e' className='' id=''
DOMText: nodeName='#text' nodeValue='tail' nodeType=3 parentNode=DOMElement(r) parentElement=DOMElement(r) childNodes=DOMNodeList[0] firstChild=NULL lastChild=NULL previousSibling=DOMElement(e) nextSibling=NULL attributes=NULL isConnected=true ownerDocument=DOMDocument(#document) namespaceURI=NULL prefix='' localName=NULL textContent='tail' previousElementSibling=DOMElement(e) nextElementSibling=NULL data='tail' length=4 wholeText='tail'
Dom\HTMLElement: nodeName='P' nodeType=1 parentNode=Dom\HTMLElement(BODY) parentElement=Dom\HTMLElement(BODY) childNodes=Dom\NodeList[2] firstChild=Dom\Text(#text) lastChild=Dom\HTMLElement(B) previousSibling=NULL nextSibling=NULL attributes=Dom\NamedNodeMap[2] isConnected=true ownerDocument=Dom\HTMLDocument(#document) namespaceURI='http://www.w3.org/1999/xhtml' prefix=NULL localName='p' textContent='ab' firstElementChild=Dom\HTMLElement(B) lastElementChild=Dom\HTMLElement(B) childElementCount=1 previousElementSibling=NULL nextElementSibling=NULL tagName='P' className='c' id='i' children=Dom\HTMLCollection[1] innerHTML='a<b>b</b>'
#document Dom\HTMLElement(HTML) Dom\HTMLElement(BODY)
string(1) "i"
NULL
bool(true)
bool(false)
-- identity
bool(true)
bool(true)
bool(true)
bool(false)
NULL
bool(true)
bool(true)
int(2)
-- isset and empty
bool(false)
bool(true)
bool(false)
bool(true)
bool(false)
string(4) "none"
NULL
NULL
[Undefined property: DOMElement::$nope]
NULL
-- subclasses
Plain r Plain(x) DOMNodeList[2] 't' [Undefined property: Plain::$missing]
NULL false true
Plain r Plain(x) DOMNodeList[2] 't' [Undefined property: Plain::$missing]
NULL false true
Plain r Plain(x) DOMNodeList[2] 't' [Undefined property: Plain::$missing]
NULL false true
[Creation of dynamic property Plain::$dynamic is deprecated]
declared!1addedsx,y
declared!
Cannot access private property Plain::$secret
Magic r Magic(x) DOMNodeList[2] 't' get missing
'magic missing' isset virtual
true true
Magic r Magic(x) DOMNodeList[2] 't' get missing
'magic missing' isset virtual
true true
Magic r Magic(x) DOMNodeList[2] 't' get missing
'magic missing' isset virtual
true true
Covered r Covered(x) DOMNodeList[2] 't' [Undefined property: Covered::$missing]
NULL false true
Covered r Covered(x) DOMNodeList[2] 't' [Undefined property: Covered::$missing]
NULL false true
Covered r Covered(x) DOMNodeList[2] 't' [Undefined property: Covered::$missing]
NULL false true
mine
read
destroy #text
after read
destroy #text
replaced
destroy #text
end
-- changes
252DOMElement(d)NULL
NULL DOMElement(b) false 12DOMElement(d)
DOMElement(r)DOMElement(d)2NULL
0r1d2c3n04n15n2
NULL NULL DOMElement(c) DOMElement(c) [Implicit conversion from float 1.5 to int loses precision]
DOMElement(c) 
DOMDocument::getElementsByTagName(): Argument #1 ($qualifiedName) must not contain any null bytes 0 '' 0 '' 
DOMException: Invalid State Error
DOMException: Invalid State Error
NULL
DOMElement(d)NULL
Cannot modify readonly property DOMElement::$firstChild
