--TEST--
Reflected constructors bind class-typed dependencies and keep default slots and array ownership
--FILE--
<?php
interface Service {}
class Implementation implements Service {}
class Connection extends Implementation {}
class Consumer {
    public function __construct(public readonly Service $service, public array $options) {}
}
class Partial {
    public string $untouched = 'default';
    public function __construct(public Service $service) {}
}
class Shared {
    public Service $service;
    public Service $same;
    public function __construct(Service $service) {
        $this->service = $service;
        $this->same = $service;
    }
}
$service = new Connection();
$class = new ReflectionClass(Consumer::class);
foreach ([1, 2] as $n) {
    $args = ['removed' => null, 'options' => [$n], 'service' => $service];
    unset($args['removed']);
    $consumer = $class->newInstanceArgs($args);
    $args['options'][0] = 9;
    var_dump($consumer->service === $service, $consumer->options[0]);
    $partial = (new ReflectionClass(Partial::class))->newInstanceArgs([$service]);
    echo $partial->untouched, "\n";
    $shared = (new ReflectionClass(Shared::class))->newInstanceArgs([$service]);
    var_dump($shared->service === $shared->same);
    try {
        $class->newInstanceArgs([new stdClass(), []]);
    } catch (TypeError $e) {
        echo $e::class, "\n";
    }
}
--EXPECT--
bool(true)
int(1)
default
bool(true)
TypeError
bool(true)
int(2)
default
bool(true)
TypeError
