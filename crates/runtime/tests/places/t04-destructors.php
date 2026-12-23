<?php
// When objects leave a place.
class D
{
    public function __construct(public string $n) {}
    public function __destruct() { echo "~{$this->n} "; }
}
class S
{
    public $stack = [];
    public array $typed = [];
    public static $all = [];
    public function run($i): void
    {
        $this->stack[] = new D("a$i");
        $this->stack[] = new D("b$i");
        array_pop($this->stack);
        echo "popped\n";
        $this->stack[0] = new D("c$i");
        echo "replaced\n";
        $this->stack['k'][] = new D("d$i");
        $this->stack['k'][0] = null;
        echo "nulled\n";
        unset($this->stack[0]);
        echo "unset\n";
        $this->typed['x']['y'] = new D("e$i");
        end($this->typed['x']);
        unset($this->typed['x']['y']);
        echo "unset deep\n";
        self::$all[] = new D("f$i");
        self::$all[] = new D("g$i");
        array_shift(self::$all);
        echo "shifted\n";
        self::$all = [];
        echo "emptied\n";
        self::$all = new D("h$i");
        self::$all = [];
        echo "assigned\n";
        $this->swap($this->typed, [new D("i$i")]);
        $this->swap($this->typed, []);
        echo "swapped\n";
    }
    private function swap(&$place, $with) { $place = $with; }
}
$s = new S;
for ($i = 0; $i < 3; $i++) {
    $s->run($i);
}
// A destructor that changes the array it left.
class R { public $s; public function __destruct() { $this->s->stack[] = 'from destructor'; echo "R "; } }
for ($i = 0; $i < 3; $i++) {
    $s->stack = [];
    $r = new R;
    $r->s = $s;
    $s->stack[] = $r;
    $s->stack[] = 1;
    unset($r);
    unset($s->stack[0]);
    echo json_encode($s->stack), "\n";
    $r = new R;
    $r->s = $s;
    $s->stack['r'] = $r;
    $r = null;
    $s->stack['r'] = 2;
    echo json_encode($s->stack), "\n";
}
echo "end\n";
