--TEST--
Native static methods preserve called class and named instance calls require a compatible receiver
--FILE--
<?php
class ScopedDate extends DateTimeImmutable {
    public static function factory(): Closure {
        return static fn() => parent::createFromFormat('!Y-m-d', '2025-01-02');
    }
}
class ChildDate extends ScopedDate {}
echo get_class((ChildDate::factory())()), "\n";
echo get_class(ChildDate::createFromFormat(datetime: '2025-01-02', format: '!Y-m-d')), "\n";
try {
    DateTimeImmutable::createFromFormat([], '2025-01-02');
} catch (TypeError $error) {
    echo $error->getMessage(), "\n";
}

class Base {
    public function invoke(): string {
        return Leaf::describe('named');
    }
    protected function describe(string $suffix): string {
        return static::class . '/' . get_called_class() . '/' . $suffix;
    }
}
trait DescribeParent {
    public function forward(): Closure {
        return fn() => parent::describe('parent');
    }
}
class Leaf extends Base {
    use DescribeParent;
}
$leaf = new Leaf();
echo $leaf->invoke(), "\n";
echo ($leaf->forward())(), "\n";
try {
    (new Base())->invoke();
} catch (Error $error) {
    echo $error->getMessage(), "\n";
}

trait DirectTrait {
    public static function label(): string { return 'trait'; }
}
set_error_handler(static function (int $severity, string $message): bool {
    echo $message, "\n";
    return true;
}, E_DEPRECATED);
echo DirectTrait::label(), "\n";
restore_error_handler();
?>
--EXPECT--
ChildDate
ChildDate
DateTimeImmutable::createFromFormat(): Argument #1 ($format) must be of type string, array given
Leaf/Leaf/named
Leaf/Leaf/parent
Non-static method Base::describe() cannot be called statically
Calling static trait method DirectTrait::label is deprecated, it should only be called on a class using the trait
trait
