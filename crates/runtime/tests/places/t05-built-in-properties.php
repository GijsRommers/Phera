<?php
// Declared properties of built-in objects, and of classes that extend them.
class Target { public function __construct(public int $x = 1, protected ?Target $next = null) {} public $p; const C = 1; }
class MyParameter extends ReflectionParameter { public $extra = [1]; public function own() { return $this->name . count($this->extra); } }
class MyDate extends DateTimeImmutable { private $note = 'n'; public function note() { return $this->note; } }
for ($i = 0; $i < 3; $i++) {
    $class = new ReflectionClass(Target::class);
    $method = $class->getConstructor();
    foreach ($method->getParameters() as $parameter) {
        echo $class->name, '::', $method->name, ' of ', $method->class, ' $', $parameter->name, "\n";
    }
    $property = $class->getProperty('p');
    echo $property->name, $property->class, isset($property->name), isset($property->nope), empty($property->class), "\n";
    $constant = new ReflectionClassConstant(Target::class, 'C');
    echo $constant->name, $constant->class, "\n";
    foreach (['name', 'nope'] as $name) {
        var_dump(@$property->$name, $property->$name ?? 'default');
        try {
            if ($name === 'nope') {
                $property->$name = 'changed';
            }
        } catch (Throwable $e) {
            echo get_class($e), ' ', $e->getMessage(), "\n";
        }
    }
    $mine = new MyParameter([Target::class, '__construct'], 1);
    $mine->extra[] = $i;
    echo $mine->own(), $mine->name, "\n";
    $date = new MyDate('2024-02-03');
    echo $date->note(), $date->format('Y'), "\n";
    $exception = new ErrorException('m', 3, 1, 'f', 9);
    echo (fn() => $this->message . $this->code . $this->file . $this->line . $this->severity)->call($exception), "\n";
    $interval = new DateInterval('P1Y2D');
    echo $interval->y, $interval->d, var_export($interval->days, true), "\n";
    $sub = new class([3, 1, 2]) extends SplObjectStorage { public $kept = []; public function __construct(array $k) { $this->kept = $k; } };
    sort($sub->kept);
    $sub->kept[] = $i;
    echo json_encode($sub->kept), "\n";
    $file = new SplFileInfo(__FILE__);
    var_dump(isset($file->pathName), @$file->pathName);
}
// A `set` hook does not change how the property is read.
class Base { public string $a = 'a' { set(string|int $v) { $this->a = "<$v>"; } } public ?array $late { set { $this->late = $value; } } }
class Reads extends Base { public string $a = 'child' { get => parent::$a::get() . '!'; } }
class Virtual { private $real = 1; public int $v { set { $this->real = $value; } } public function real() { return $this->real; } }
interface HasName { public string $name { get; } }
class Named implements HasName { public function __construct(public string $name { set { $this->name = strtoupper($value); } }) {} }
foreach ([new Base, new Reads] as $o) {
    for ($i = 0; $i < 3; $i++) {
        $o->a = $i;
        echo $o->a, strlen($o->a), $o->a[1], isset($o->a), "\n";
        var_dump(isset($o->late), $o->late ?? 'none');
        try {
            var_dump($o->late);
        } catch (Throwable $e) {
            echo $e->getMessage(), "\n";
        }
        $prop = 'a';
        echo $o->$prop, json_encode($o), "\n";
    }
    $o->late = [1];
    var_dump($o->late, $o->late[0]);
    $o->late = null;
    var_dump($o->late, isset($o->late));
}
$v = new Virtual;
for ($i = 0; $i < 3; $i++) {
    $v->v = $i;
    try {
        var_dump($v->v);
    } catch (Throwable $e) {
        echo $e->getMessage(), $v->real(), "\n";
    }
    $n = new Named("n$i");
    echo $n->name, "\n";
    try {
        $r = &$n->name;
    } catch (Throwable $e) {
        echo $e->getMessage(), "\n";
    }
}
