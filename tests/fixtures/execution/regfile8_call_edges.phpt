--TEST--
regfile8_call_edges: cached polymorphic method calls, typed by-value returns from referenced values, inherited method scope, destructor reentry during assignment and by-ref argument sends with nontrivial arguments
--FILE--
<?php
class Trace {
    public function __construct(private string $tag) {}
    public function __destruct() { echo "destruct:$this->tag\n"; }
}

// Cached polymorphic method calls through one call site.
class A { public function name(): string { return 'A'; } }
class B extends A { public function name(): string { return 'B>' . parent::name(); } }
class C extends B { public function name(): string { return 'C>' . parent::name(); } }

function shout(object $o): string { return $o->name() . '!'; }
foreach ([new A(), new B(), new C(), new B()] as $o) {
    echo shout($o), "\n";
}

// Typed by-value returns from referenced values.
function asInt(int &$r): int { return $r; }
function asObj(object &$r): object { return $r; }
$n = 40;
$nr = &$n;
echo asInt($nr), "\n";
$nr = 2;
echo asInt($nr), "\n";
$t = new Trace('tref');
$tr = &$t;
$o = asObj($tr);
echo $o === $t ? "same\n" : "copy\n";
unset($o, $t, $tr);

// Inherited method scope: child calls inherited methods that read parent-private state.
class ScopeBase {
    private string $secret = 'base-secret';
    protected function reveal(): string { return $this->secret; }
    public function baseOnly(): string { return 'base(' . $this->reveal() . ')'; }
}
class ScopeChild extends ScopeBase {
    public function childCall(): string { return 'child(' . $this->reveal() . '+' . $this->baseOnly() . ')'; }
}
echo (new ScopeChild())->childCall(), "\n";

// Destructor reentry during assignment.
$GLOBALS['chain'] = null;
class Chain {
    public function __construct(private string $tag) {}
    public function __destruct() {
        echo "destruct:$this->tag\n";
        if ($this->tag === 'first') {
            $GLOBALS['chain'] = new Chain('second');
            $GLOBALS['chain'] = null;
        }
    }
}
$slot = new Chain('first');
$slot = new Chain('outer');
echo "after-assign\n";
unset($slot);

// By-ref argument sends with nontrivial arguments.
function bump(&$x): int { $x += 1; return $x; }
$arr = [3 => 30, 7 => 70];
$i = 3;
echo bump($arr[$i]), "\n";
echo bump($arr[$i + 4]), "\n";
class Box { public int $v = 5; public array $nest = ['k' => 50]; }
$box = new Box();
echo bump($box->v), "\n";
echo bump($box->nest['k']), "\n";
function pick(object $o): int { return 3; }
echo bump($arr[pick(new Trace('tmp'))]), "\n";
echo 'arr=', json_encode($arr), ' boxv=', $box->v, ' nest=', json_encode($box->nest), "\n";
echo "i=$i\n";
--EXPECT--
A!
B>A!
C>B>A!
B>A!
40
2
same
destruct:tref
child(base-secret+base(base-secret))
destruct:first
destruct:second
after-assign
destruct:outer
31
71
6
51
destruct:tmp
32
arr={"3":32,"7":71} boxv=6 nest={"k":51}
i=3
