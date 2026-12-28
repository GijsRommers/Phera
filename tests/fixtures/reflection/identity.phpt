--TEST--
Reflector results retain independent native state, array ownership and object id order
--FILE--
<?php
#[Attribute]
class Mark {}
#[Mark]
class Sample {
    public string $one;
    public string $two;
    public string $three;
    public function run() {}
}
function run($name) {
    $r = new ReflectionClass($name);
    $r2 = new ReflectionClass($name);
    $p = new ReflectionProperty($name, 'one');
    $p2 = new ReflectionProperty($name, 'one');
    $m = new ReflectionMethod($name, 'run');
    $m2 = new ReflectionMethod($name, 'RUN');
    var_dump($r !== $r2, $m !== $m2, $p !== $p2);
    $p->__construct($name, 'two');
    echo $p->getName(), ' ', $p2->getName(), "\n";
    $attrs = $r->getAttributes();
    $copy = $attrs;
    $copy[] = $r2->getAttributes()[0];
    var_dump(count($attrs), $attrs[0] === $copy[0], $copy[1] !== $copy[0]);
    $props = $r->getProperties();
    $first = spl_object_id($props[0]);
    $middle = spl_object_id($props[1]);
    $id = spl_object_id($props[2]);
    unset($props);
    $attr = $r->getAttributes()[0];
    var_dump(spl_object_id($attr) === $id);
    unset($attr);
    // The three IDs are now free in reverse declaration order.
    $selected = $r->getProperties()[1];
    $next = new stdClass();
    var_dump(spl_object_id($selected) === $middle, spl_object_id($next) === $first);
    try {
        new ReflectionMethod($name, 'missing');
    } catch (ReflectionException $e) {
        echo $e->getMessage(), "\n";
    }
}
run(Sample::class);
run(new Sample());
--EXPECT--
bool(true)
bool(true)
bool(true)
two one
int(1)
bool(true)
bool(true)
bool(true)
bool(true)
bool(true)
Method Sample::missing() does not exist
bool(true)
bool(true)
bool(true)
two one
int(1)
bool(true)
bool(true)
bool(true)
bool(true)
bool(true)
Method Sample::missing() does not exist
