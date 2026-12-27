--TEST--
Indexing reflection results preserves filters, overrides, inheritance and diagnostics
--FILE--
<?php
#[Attribute(Attribute::TARGET_ALL | Attribute::IS_REPEATABLE)]
class Flag {
    public function __construct(public string $value) {}
}
#[Attribute]
class Tag {}
#[Flag('first'), Tag, Flag('last')]
class BaseRecord {
    #[Flag('owner')]
    protected string $owner = 'Ada';
    #[Flag('call')]
    public function read(#[Tag] $arg) {}
}
#[Flag('child')]
class ChildRecord extends BaseRecord {
    public int $id;
}
#[Flag('a'), Flag('b'), Flag('c'), Flag('d'), Flag('e')]
class ManyFlags {}
class CustomReflection extends ReflectionClass {
    public function getAttributes(?string $name = null, int $flags = 0): array {
        echo "override\n";
        return ['custom'];
    }
}
function selectFlag(ReflectionClass $r, $name) {
    return $r->getAttributes($name)[0];
}
function inspect() {
    $base = new ReflectionClass(BaseRecord::class);
    $class = new ReflectionClass(ChildRecord::class);
    $first = $class->getAttributes()[0];
    $weak = WeakReference::create($first);
    $second = selectFlag($class, 'fLAg');
    var_dump($first !== $second);
    unset($first);
    var_dump($weak->get());
    echo $second->newInstance()->value, "\n";
    echo selectFlag($base, Flag::class)->newInstance()->value, "\n";
    echo $base->getAttributes(Flag::class)[1]->newInstance()->value, "\n";
    echo (new ReflectionClass(ManyFlags::class))->getAttributes()[4]->newInstance()->value, "\n";
    echo $base->getAttributes(Tag::class)[0]->getName(), "\n";
    echo $class->getProperties()[1]->getName(), "\n";
    echo $class->getProperties(ReflectionProperty::IS_PUBLIC)[0]->getName(), "\n";
    $p = new ReflectionProperty(ChildRecord::class, 'owner');
    echo $p->class, ' ', $p->getAttributes()[0]->newInstance()->value, "\n";
    $m = new ReflectionMethod(ChildRecord::class, 'READ');
    echo $m->name, ' ', $m->class, ' ', $m->getAttributes()[0]->newInstance()->value, "\n";
    echo $m->getParameters()[0]->getAttributes()[0]->getName(), "\n";
    echo selectFlag(new CustomReflection(ChildRecord::class), 'ignored'), "\n";
    var_dump($base->getAttributes('Unknown')[0] ?? null);
    set_error_handler(function ($severity, $message) {
        echo $message, "\n";
        return true;
    });
    var_dump(selectFlag($class, 'Missing'));
    restore_error_handler();
    try {
        $class->getAttributes(Tag::class, 17)[0];
    } catch (ValueError $e) {
        echo $e::class, "\n";
    }
}
inspect();
inspect();
--EXPECT--
bool(true)
NULL
child
first
last
e
Tag
owner
id
BaseRecord owner
read BaseRecord call
Tag
override
custom
NULL
Undefined array key 0
NULL
ValueError
bool(true)
NULL
child
first
last
e
Tag
owner
id
BaseRecord owner
read BaseRecord call
Tag
override
custom
NULL
Undefined array key 0
NULL
ValueError
