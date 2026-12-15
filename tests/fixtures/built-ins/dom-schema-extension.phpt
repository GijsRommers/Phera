--TEST--
XSD extensions inherit grouped attributes and validate nillable substitution members
--FILE--
<?php
libxml_use_internal_errors(true);
$schema = <<<'XSD'
<xs:schema xmlns:xs="http://www.w3.org/2001/XMLSchema">
  <xs:attributeGroup name="keys">
    <xs:attribute name="key" type="xs:string" use="required"/>
  </xs:attributeGroup>
  <xs:attributeGroup name="options"><xs:attributeGroup ref="keys"/></xs:attributeGroup>
  <xs:element name="item" abstract="true"/>
  <xs:element name="flag" substitutionGroup="item" type="xs:boolean" nillable="true"/>
  <xs:complexType name="base">
    <xs:sequence><xs:element ref="item"/></xs:sequence>
    <xs:attributeGroup ref="options"/>
  </xs:complexType>
  <xs:complexType name="derived">
    <xs:complexContent>
      <xs:extension base="base">
        <xs:sequence><xs:element name="tail" type="xs:int"/></xs:sequence>
        <xs:attribute name="extra" type="xs:boolean"/>
      </xs:extension>
    </xs:complexContent>
  </xs:complexType>
  <xs:element name="entry" type="derived" nillable="true"/>
</xs:schema>
XSD;
foreach ([
    '<entry key="k" extra="true"><flag xsi:nil="1"/><tail>2</tail></entry>',
    '<entry key="k"><flag xsi:nil="false">true</flag><tail>2</tail></entry>',
    '<entry key="k" xsi:nil="true"/>',
    '<entry xsi:nil="true"/>',
    '<entry key="k"><flag xsi:nil="true">false</flag><tail>2</tail></entry>',
    '<entry key="k"><flag xsi:nil="0"/><tail>2</tail></entry>',
    '<entry key="k"><flag>true</flag><tail xsi:nil="true">2</tail></entry>',
] as $xml) {
    $document = new DOMDocument();
    $document->loadXML(str_replace('<entry ', '<entry xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance" ', $xml));
    var_dump($document->schemaValidateSource($schema));
    foreach (libxml_get_errors() as $error) echo $error->code, ' ', $error->message;
    libxml_clear_errors();
}
--EXPECT--
bool(true)
bool(true)
bool(true)
bool(false)
1868 Element 'entry': The attribute 'key' is required but missing.
bool(false)
1848 Element 'flag': Neither character nor element content is allowed because the element is 'nilled'.
bool(false)
1824 Element 'flag': '' is not a valid value of the atomic type 'xs:boolean'.
bool(false)
1847 Element 'tail': The element is not 'nillable'.
