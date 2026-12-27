--TEST--
Repeated attributes are grouped by declaration before name and instanceof filtering
--FILE--
<?php
#[Attribute(Attribute::TARGET_ALL | Attribute::IS_REPEATABLE)]
class Tag {
    function __construct(public int $id) {}
}
#[Attribute]
class Label extends Tag {}

#[Tag(1), Label(2), tAG(3), Tag(4)]
class Record {
    #[Tag(5)]
    public int $id;
}
$r = new ReflectionClass(Record::class);
foreach ([$r->getAttributes(), $r->getAttributes('tag'),
          $r->getAttributes(Tag::class, ReflectionAttribute::IS_INSTANCEOF),
          $r->getProperty('id')->getAttributes()] as $attributes) {
    foreach ($attributes as $a) {
        echo $a->getName(), $a->newInstance()->id, $a->isRepeated() ? '*' : '-', ' ';
    }
    echo "|\n";
}
?>
--EXPECT--
Tag1* Label2- tAG3* Tag4* |
Tag1* tAG3* Tag4* |
Tag1* Label2- tAG3* Tag4* |
Tag5- |
