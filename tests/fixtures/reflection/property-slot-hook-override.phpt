--TEST--
A parent ReflectionProperty honors a subclass override with hooks
--FILE--
<?php
class ParentProp { public int $n = 2; }
class HookOverride extends ParentProp {
    public int $n = 3 {
        get { echo "get"; return $this->n + 10; }
        set { echo "set"; $this->n = $value + 1; }
    }
}
function probe(): void {
    $rp = new ReflectionProperty(ParentProp::class, 'n');
    $child = new HookOverride();
    var_dump($rp->getValue($child));
    $rp->setValue($child, 8);
    var_dump($child->n, $rp->getRawValue($child));
}
probe();
--EXPECT--
getint(13)
setgetint(19)
int(9)
