--TEST--
The names that ::class gives, and reflection of them
--FILE--
<?php
namespace App\Models;

use Some\Missing\Name as Alias;
use function strtoupper as up;

spl_autoload_register(function ($class) { echo "load $class\n"; });

#[\Attribute]
class Tag { public function __construct(public string $of = User::class, public mixed $more = null) {} }

interface Named { const NAME = self::class; }
trait Shared {
    public function own() { return [self::class, static::class, __CLASS__]; }
    public static function make() { return fn() => self::class; }
}
class Base { public function up() { return static::class; } }
#[Tag(Alias::class, [self::class, Base::class => 1])]
class User extends Base implements Named {
    use Shared;
    const KEYS = [self::class => 1, parent::class => 2, namespace\Tag::class => 3];
    public string $type = self::class;
    public function names() { return [self::class, parent::class, static::class, user::class, \STDCLASS::class]; }
    public function bound() { return function () { return [self::class, static::class]; }; }
    public function same(string $class = Base::class, $other = Alias::class . '!') { return $class . $other; }
}
class Admin extends User {}

echo Alias::class, ' ', User::class, ' ', namespace\user::class, ' ', \User::class, "\n";
var_dump(class_exists(Alias::class), User::class === 'App\Models\User');
print_r((new Admin)->names());
print_r((new Admin)->own());
print_r(User::KEYS);
echo Named::NAME, ' ', (new Admin)->type, ' ', (User::make())(), "\n";
print_r(((new User)->bound())());
print_r(\Closure::bind((new User)->bound(), new Admin, Base::class)());
echo (new User)->same(), "\n";
$anonymous = new class extends User { function me() { return [self::class === static::class, parent::class, str_contains(self::class, '@anonymous')]; } };
print_r($anonymous->me());
$name = 'x';
echo match ($name) { 'y' => 1, default => up(Tag::class) }, "\n";

$class = new \ReflectionClass(User::class);
foreach ($class->getAttributes(Tag::class) as $attribute) {
    print_r($attribute->getArguments());
    print_r($attribute->newInstance());
}
print_r(count($class->getAttributes(Base::class)));
echo "\n";
foreach ($class->getMethod('same')->getParameters() as $parameter) {
    var_dump($parameter->getDefaultValue(), $parameter->isDefaultValueConstant());

}
foreach (["App\\Models\\NoSuch", "\\App\\Models\\User", ''] as $name) {
    try { echo (new \ReflectionClass($name))->name, "\n"; } catch (\ReflectionException $e) { echo $e->getMessage(), "\n"; }
}
$again = new \ReflectionClass(User::class);
$again->__construct(Base::class);
echo $again->name, ' ', $again->getName(), "\n";
try { $undefined->getAttributes(Tag::class); } catch (\Error $e) { echo $e->getMessage(), "\n"; }
try { $class->nothing(Tag::class); } catch (\Error $e) { echo $e->getMessage(), "\n"; }
--EXPECTF--
Some\Missing\Name App\Models\User App\Models\user User
load Some\Missing\Name
bool(false)
bool(true)
Array
(
    [0] => App\Models\User
    [1] => App\Models\Base
    [2] => App\Models\Admin
    [3] => App\Models\user
    [4] => STDCLASS
)
Array
(
    [0] => App\Models\User
    [1] => App\Models\Admin
    [2] => App\Models\User
)
Array
(
    [App\Models\User] => 1
    [App\Models\Base] => 2
    [App\Models\Tag] => 3
)
App\Models\Named App\Models\User App\Models\User
Array
(
    [0] => App\Models\User
    [1] => App\Models\User
)
Array
(
    [0] => App\Models\Base
    [1] => App\Models\Admin
)
App\Models\BaseSome\Missing\Name!
Array
(
    [0] => 1
    [1] => App\Models\User
    [2] => 1
)
APP\MODELS\TAG
Array
(
    [0] => Some\Missing\Name
    [1] => Array
        (
            [0] => App\Models\User
            [App\Models\Base] => 1
        )

)
App\Models\Tag Object
(
    [of] => Some\Missing\Name
    [more] => Array
        (
            [0] => App\Models\User
            [App\Models\Base] => 1
        )

)
0
string(15) "App\Models\Base"
bool(false)
string(18) "Some\Missing\Name!"
bool(false)
load App\Models\NoSuch
Class "App\Models\NoSuch" does not exist
App\Models\User
Class "" does not exist
App\Models\Base App\Models\Base

Warning: Undefined variable $undefined in %s on line 60
Call to a member function getAttributes() on null
Call to undefined method ReflectionClass::nothing()
