--TEST--
Reflection preserves reference writes, hooks, live instances, enum metadata and destructor order
--FILE--
<?php
trait Doubles {
    protected int $n = 0;
    public int $result {
        set { echo "hook $value\n"; $this->n = 2 * $value; }
        get => $this->n;
    }
}
#[AllowDynamicProperties]
class Target {
    use Doubles;
    public int $plain;
}
enum State: string { case Ready = 'ready'; }
class ByReference {
    public function __construct(int &$id) { $id++; }
}
class Watch {
    public function __construct(public int $n) {}
    public function __destruct() { echo "drop $this->n\n"; }
}
function assignValue(ReflectionProperty $p, Target $o, int $i) {
    $p->setValue($o, $i + 1);
    echo $p->getValue($o), "\n";
}
function check(int $i) {
    $o = new Target();
    $o->extra = $i;
    $object = new ReflectionObject($o);
    $class = new ReflectionClass($o);
    echo $object->getName(), ' ', $object->getProperty('extra')->getValue($o), "\n";
    var_dump($class->hasProperty('extra'), $object->hasProperty('extra'));
    $plain = $class->getProperty('plain');
    assignValue($plain, $o, $i);
    $alias =& $o->plain;
    assignValue($plain, $o, $i + 1);
    echo $alias, "\n";
    assignValue($object->getProperty('result'), $o, $i);
    $ref = new ReflectionClass(ByReference::class);
    $ref->newInstanceArgs([&$i]);
    echo $i, "\n";
    $enum = new ReflectionEnum(State::class);
    echo $enum->getBackingType(), ' ', $enum->getCase('Ready')->getEnum()->getName(), "\n";
    $params = (new ReflectionFunction(fn() => $i))->getParameters();
    $params[] = 'mutated';
    var_dump((new ReflectionFunction(fn() => $i))->getParameters());
    $instance = (new ReflectionClass(Watch::class))->newInstanceArgs(['n' => $i]);
    echo "live\n";
    unset($instance);
    echo "done\n";
}
check(1);
check(2);
--EXPECT--
Target 1
bool(false)
bool(true)
2
3
3
hook 2
4
2
string State
array(0) {
}
live
drop 2
done
Target 2
bool(false)
bool(true)
3
4
4
hook 3
6
3
string State
array(0) {
}
live
drop 3
done
