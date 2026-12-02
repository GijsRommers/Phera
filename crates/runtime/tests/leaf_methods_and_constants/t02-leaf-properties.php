<?php
// `return $this->prop;` getters: visibility in the declaring scope, a
// subclass's own property of the same name, uninitialized typed
// properties, hooks, magic and lazy objects.
class Model {
    protected $primaryKey = 'id';
    protected $keyType = 'int';
    public $incrementing = true;
    private $secret = 'model secret';
    protected int $count;
    public function getKeyName() { return $this->primaryKey; }
    public function getKeyType() { return $this->keyType; }
    public function getIncrementing() { return $this->incrementing; }
    public function getSecret() { return $this->secret; }
    public function getCount(): int { return $this->count; }
    public function getCountAsString(): string { return $this->primaryKey; }
    public function setCount(int $count) { $this->count = $count; }
}
class Post extends Model {
    protected $primaryKey = 'post_id';
    private $secret = 'post secret';
}
class Uuid extends Model {
    protected $keyType = 'string';
    public function getKeyType() { return 'uuid:' . $this->keyType; }
}
class Hooked {
    public string $name { get => strtoupper($this->name); set => $this->name = $value; }
    public function getName() { return $this->name; }
}
class Magic {
    public $declared = 'declared';
    public function __get($name) { return "magic $name"; }
    public function getDeclared() { return $this->declared; }
}

$models = [new Model, new Post, new Uuid];
$out = [];
for ($i = 0; $i < 3000; $i++) {
    $m = $models[$i % 3];
    $out[get_class($m)] = [$m->getKeyName(), $m->getKeyType(), $m->getIncrementing(), $m->getSecret()];
}
var_export($out); echo "\n";

$m = new Model;
foreach ([1, 2] as $attempt) {
    try {
        echo $m->getCount(), "\n";
    } catch (Error $e) {
        echo get_class($e), ': ', $e->getMessage(), ' line ', $e->getLine(), ' in ', $e->getTrace()[0]['function'], "\n";
    }
    $m->setCount(41 + $attempt);
}
echo $m->getCount(), "\n";

// Dynamic changes of the properties the getters read.
$p = new Post;
$p->incrementing = 'yes';
echo var_export($p->getIncrementing(), true), "\n";
unset($p->incrementing);
try { var_export($p->getIncrementing()); echo "\n"; } catch (Error $e) { echo $e->getMessage(), "\n"; }
$p2 = new Post;
$ref = &$p2->incrementing;
$ref = 'by reference';
echo $p2->getIncrementing(), "\n";

$h = new Hooked; $h->name = 'phera';
for ($i = 0; $i < 3; $i++) { echo $h->getName(), "\n"; }

$g = new Magic;
unset($g->declared);
for ($i = 0; $i < 3; $i++) { echo $g->getDeclared(), "\n"; }

// A lazy ghost is initialized by the getter's read, not by the call.
$reflector = new ReflectionClass(Model::class);
$ghost = $reflector->newLazyGhost(function (Model $model) {
    echo "initializing\n";
});
echo $reflector->isUninitializedLazyObject($ghost) ? "lazy\n" : "ready\n";
echo $ghost->getKeyName(), "\n";
echo $reflector->isUninitializedLazyObject($ghost) ? "lazy\n" : "ready\n";
echo $ghost->getKeyName(), "\n";

// The return type converts a property of another type.
class Converted {
    public $value = 12;
    public function asString(): string { return $this->value; }
    public function asFloat(): float { return $this->value; }
}
$c = new Converted;
var_dump($c->asString(), $c->asFloat());
$c->value = [];
try { $c->asString(); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
