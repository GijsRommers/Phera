<?php

// `__get()` called by compiled code.

class Attributes
{
    public array $log = [];

    protected string $guarded = 'protected';

    private string $own = 'private';

    public function __construct(private array $values = []) {}

    public function __get(string $name): mixed
    {
        $this->log[] = $name;
        if ($name === 'loop') {
            // Inside __get('loop') this is an ordinary read of nothing.
            return $this->loop ?? 'guarded';
        }
        if ($name === 'warns') {
            return $this->warns;
        }
        if ($name === 'chain') {
            return $this->a . $this->b;
        }
        if ($name === 'trace') {
            $functions = [];
            foreach (debug_backtrace() as $frame) {
                $functions[] = $frame['function'] . ':' . $frame['line'];
            }

            return implode(' ', $functions);
        }
        if ($name === 'throws') {
            throw new LogicException("no $name");
        }

        return $this->values[$name] ?? null;
    }

    public function inside(string $name): mixed
    {
        return $this->$name;
    }

    public function fixed(): string
    {
        return $this->a . '|' . $this->own . '|' . $this->guarded;
    }
}

#[AllowDynamicProperties]
class Child extends Attributes
{
    public function child(string $name): mixed
    {
        return $this->$name;
    }
}

function outside(Attributes $object, string $name): mixed
{
    return $object->$name;
}

function twice(Attributes $object): string
{
    return $object->a . $object->b . $object->a;
}

function last(): mixed
{
    $object = new Attributes(['only' => 'kept']);
    $object = $object->only;

    return $object;
}

function caught(Attributes $object): string
{
    try {
        return $object->throws;
    } catch (LogicException $e) {
        return $e->getMessage() . ' ' . $e->getLine() . ' ' . str_replace("\n", ' / ', $e->getTraceAsString());
    }
}

class Strict
{
    public function __get(string $name): int
    {
        return $name;
    }
}

class Reference
{
    private array $data = ['list' => [1, 2]];

    public function &__get(string $name): mixed
    {
        return $this->data[$name];
    }
}

function wrong(object $object): string
{
    try {
        return (string) $object->text;
    } catch (TypeError $e) {
        return $e->getMessage();
    }
}

function through(Reference $object): int
{
    $object->list[] = 3;

    return count($object->list);
}

class Later extends Attributes
{
    public function __get(string $name): mixed
    {
        return 'later ' . parent::__get($name);
    }
}

set_error_handler(function (int $level, string $message): bool {
    echo "[$level $message]\n";

    return true;
});

$object = new Child(['a' => 'A', 'b' => 'B', 'list' => [1]]);
for ($i = 0; $i < 3; $i++) {
    echo $object->fixed(), ' ', twice($object), ' ', $object->inside('own'), ' ', $object->inside('guarded'), "\n";
    echo json_encode([outside($object, 'guarded'), outside($object, 'own'), $object->child('own'), $object->child('guarded')]), "\n";
    echo outside($object, 'loop'), ' ', json_encode(outside($object, 'warns')), ' ', outside($object, 'chain'), "\n";
    echo outside($object, 'trace'), "\n", caught($object), "\n";
    $object->dynamic = $i;
    echo outside($object, 'dynamic'), json_encode(outside($object, 'list')), "\n";
}
echo implode(',', $object->log), "\n", last(), "\n";
echo wrong(new Strict()), "\n", through(new Reference()), "\n";
echo json_encode(outside(new Later(['a' => 1]), 'a')), "\n";
